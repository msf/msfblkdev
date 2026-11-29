//! The active cleaner's debt to the user writes. Each user block admitted while the active
//! cleaner runs adds the copies that keep free space level; each copy pays one back. When the
//! debt grows past an allowance, the next write waits while the writer cleans: user writes slow
//! down to the rate the cleaner sustains, instead of running at full speed until a write finds
//! no room and cleans a whole victim for itself.

/// Fixed-point scale of the debt: rates like one copy per three user blocks must accumulate
/// across many single-block writes without rounding to zero.
const DEBT_SCALE: i64 = 1024;

/// How much faster than level the cleaner must copy: `numerator / denominator`, at least 1. At
/// the start threshold the rate is level; as free segments fall toward the victim floor it rises
/// in inverse proportion to the free segments left above the floor. The writes therefore slow
/// down gradually as free space falls, and free space settles where the rate covers the real
/// cost of cleaning, publications included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ramp {
    numerator: u64,
    denominator: u64,
}

impl Ramp {
    /// The ramp at `free` allocatable segments, for an active cleaner that starts below `start`
    /// and keeps free space above `floor`.
    pub(crate) fn new(start: u32, floor: u32, free: u32) -> Self {
        let span = u64::from(start.saturating_sub(floor)).max(1);
        let above_floor = u64::from(free.saturating_sub(floor)).clamp(1, span);
        Self {
            numerator: span,
            denominator: above_floor,
        }
    }
}

/// Copies the active cleaner owes the admitted user writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CleaningDebt {
    /// Copy blocks owed, scaled by `DEBT_SCALE`. Admitted user blocks add to it, copies subtract.
    /// Below zero the cleaner is ahead of the writes.
    owed: i64,
    /// The current victim's live blocks when it was selected.
    victim_live: u64,
    /// The blocks the current victim frees net of its copies, at least one.
    victim_gain: u64,
}

impl Default for CleaningDebt {
    /// Before the first victim the rate is one copy per user block: a half-live victim. Writes
    /// must owe something from the start, or nothing would hold them until a victim starts.
    fn default() -> Self {
        Self {
            owed: 0,
            victim_live: 1,
            victim_gain: 1,
        }
    }
}

impl CleaningDebt {
    /// Forgets the debt: writes admitted before the active cleaner turned on owe nothing.
    pub(crate) fn reset(&mut self) {
        self.owed = 0;
    }

    /// Sets the copy rate for a new victim: `live` copies free `segment_blocks - live` blocks.
    pub(crate) fn start_victim(&mut self, live: u32, segment_blocks: u32) {
        self.victim_live = u64::from(live);
        self.victim_gain = u64::from(segment_blocks.saturating_sub(live)).max(1);
    }

    /// Adds the copies that `blocks` admitted user blocks owe: `live / gain` per block, times
    /// `ramp`.
    pub(crate) fn admit(&mut self, blocks: u64, ramp: Ramp) {
        let owed = u128::from(blocks)
            * u128::from(self.victim_live)
            * u128::from(ramp.numerator)
            * DEBT_SCALE as u128
            / (u128::from(self.victim_gain) * u128::from(ramp.denominator));
        self.owed = self
            .owed
            .saturating_add(i64::try_from(owed).unwrap_or(i64::MAX));
    }

    /// Pays back `copies` blocks the cleaner appended. The cleaner may get ahead of the writes by
    /// at most `ahead_blocks`, so that cleaning done while the writes were slow does not let a
    /// later burst run unthrottled.
    pub(crate) fn repay(&mut self, copies: u64, ahead_blocks: u64) {
        let floor = scaled(ahead_blocks).saturating_neg();
        self.owed = self.owed.saturating_sub(scaled(copies)).max(floor);
    }

    /// Whether the cleaner owes more than `allowance_blocks` copies.
    pub(crate) fn exceeds(&self, allowance_blocks: u64) -> bool {
        self.owed > scaled(allowance_blocks)
    }
}

fn scaled(blocks: u64) -> i64 {
    i64::try_from(blocks)
        .unwrap_or(i64::MAX / DEBT_SCALE)
        .saturating_mul(DEBT_SCALE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: Ramp = Ramp {
        numerator: 1,
        denominator: 1,
    };

    #[test]
    fn a_quarter_live_victim_owes_one_copy_per_three_user_blocks() {
        let mut debt = CleaningDebt::default();
        debt.start_victim(2048, 8192);
        // One block at a time: the fraction must accumulate, not round away.
        for _ in 0..3 {
            debt.admit(1, LEVEL);
        }
        assert!(debt.exceeds(0));
        debt.repay(1, 0);
        assert!(!debt.exceeds(0), "three user blocks owed exactly one copy");
        // 900 user blocks owe 300 copies; 299 repaid leave one.
        debt.admit(900, LEVEL);
        debt.repay(299, 0);
        assert!(debt.exceeds(0) && !debt.exceeds(1));
    }

    #[test]
    fn before_the_first_victim_each_user_block_owes_one_copy() {
        let mut debt = CleaningDebt::default();
        debt.admit(1000, LEVEL);
        assert!(debt.exceeds(999) && !debt.exceeds(1000));
    }

    #[test]
    fn the_cleaner_gets_ahead_by_at_most_the_cap() {
        let mut debt = CleaningDebt::default();
        debt.start_victim(4096, 8192);
        debt.repay(1_000_000, 339);
        assert_eq!(debt.owed, -339 * DEBT_SCALE);
        debt.admit(339, LEVEL);
        assert!(!debt.exceeds(0), "the banked window covers 339 user blocks");
        debt.admit(1, LEVEL);
        assert!(debt.exceeds(0));
        debt.reset();
        assert!(!debt.exceeds(0));
    }

    #[test]
    fn the_ramp_rises_as_free_segments_fall_toward_the_floor() {
        // Start below 15 free segments, victim floor 8: a span of 7.
        let cases = [(20, 7, 7), (15, 7, 7), (9, 7, 1), (4, 7, 1)];
        for (free, numerator, denominator) in cases {
            assert_eq!(
                Ramp::new(15, 8, free),
                Ramp {
                    numerator,
                    denominator
                },
                "{free} free"
            );
        }
        let mut debt = CleaningDebt::default();
        debt.start_victim(4096, 8192);
        debt.admit(10, Ramp::new(15, 8, 9));
        assert_eq!(
            debt.owed,
            70 * DEBT_SCALE,
            "seven times level near the floor"
        );
    }
}
