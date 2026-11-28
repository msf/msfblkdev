//! Paces the active cleaner's copies to the user writes. Each user block written earns the
//! copies that keep free space level, so cleaning runs alongside the writes instead of in bursts
//! that hold requests behind it.

/// Fixed-point scale of the credit: rates like one copy per three user blocks must accumulate
/// across many small writes without rounding to zero.
const CREDIT_SCALE: i64 = 1024;

/// How much faster than level the cleaner copies: `numerator / denominator`, at least 1. At the
/// start threshold the rate is level; as free segments fall toward the victim floor it rises in
/// inverse proportion to the free segments left above the floor, so a cleaner that fell behind
/// catches up instead of letting free space reach the reserve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ramp {
    numerator: u64,
    denominator: u64,
}

impl Ramp {
    /// The ramp at `free` allocatable segments, for an active cleaner that starts below `start`
    /// and needs `floor` free segments to start a victim.
    pub(crate) fn new(start: u32, floor: u32, free: u32) -> Self {
        let span = u64::from(start.saturating_sub(floor)).max(1);
        let above_floor = u64::from(free.saturating_sub(floor)).clamp(1, span);
        Self {
            numerator: span,
            denominator: above_floor,
        }
    }
}

/// The copy credit of the active cleaner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ActivePace {
    /// Copy blocks the cleaner may still write, scaled by `CREDIT_SCALE`. User writes add to it,
    /// copies subtract. It may go below zero by the copies of one window.
    credit: i64,
    /// User payload blocks at the last accrual.
    user_blocks: u64,
    /// The current victim's live blocks when it was selected.
    victim_live: u64,
    /// The blocks the current victim frees net of its copies; zero before the first victim.
    victim_gain: u64,
}

impl ActivePace {
    /// Starts over at `user_blocks`: credit earned before the active cleaner turned on does not
    /// fund a burst after it.
    pub(crate) fn reset(&mut self, user_blocks: u64) {
        self.credit = 0;
        self.user_blocks = user_blocks;
    }

    /// Sets the copy rate for a new victim: `live` copies free `segment_blocks - live` blocks.
    pub(crate) fn start_victim(&mut self, live: u32, segment_blocks: u32) {
        self.victim_live = u64::from(live);
        self.victim_gain = u64::from(segment_blocks.saturating_sub(live)).max(1);
    }

    /// Earns credit for the user payload blocks written since the last accrual: `live / gain`
    /// copies per user block, times `ramp`, never above `cap_blocks` blocks of credit.
    pub(crate) fn accrue(&mut self, user_blocks: u64, ramp: Ramp, cap_blocks: u64) {
        let written = user_blocks.saturating_sub(self.user_blocks);
        self.user_blocks = user_blocks;
        if self.victim_gain == 0 {
            return;
        }
        let earned = u128::from(written)
            * u128::from(self.victim_live)
            * u128::from(ramp.numerator)
            * CREDIT_SCALE as u128
            / (u128::from(self.victim_gain) * u128::from(ramp.denominator));
        let cap = i64::try_from(cap_blocks)
            .unwrap_or(i64::MAX / CREDIT_SCALE)
            .saturating_mul(CREDIT_SCALE);
        let earned = i64::try_from(earned).unwrap_or(i64::MAX);
        self.credit = self.credit.saturating_add(earned).min(cap);
    }

    /// Whether the cleaner may apply copies now.
    pub(crate) fn may_copy(&self) -> bool {
        self.credit > 0
    }

    /// Spends credit on `copies` blocks the cleaner appended.
    pub(crate) fn debit(&mut self, copies: u64) {
        let spent = i64::try_from(copies)
            .unwrap_or(i64::MAX / CREDIT_SCALE)
            .saturating_mul(CREDIT_SCALE);
        self.credit = self.credit.saturating_sub(spent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: Ramp = Ramp {
        numerator: 1,
        denominator: 1,
    };

    #[test]
    fn a_quarter_live_victim_earns_one_copy_per_three_user_blocks() {
        let mut pace = ActivePace::default();
        pace.start_victim(2048, 8192);
        // One block at a time: the fraction must accumulate, not round away.
        for user in 1..=3 {
            pace.accrue(user, LEVEL, 1000);
        }
        assert!(pace.may_copy());
        pace.debit(1);
        assert!(
            !pace.may_copy(),
            "three user blocks earned exactly one copy"
        );
        // 900 user blocks earn 300 copies; one is spent, 298 more leave less than one.
        pace.accrue(900, LEVEL, 1000);
        pace.debit(298);
        assert!(pace.may_copy() && pace.credit < CREDIT_SCALE);
    }

    #[test]
    fn no_credit_before_the_first_victim_or_without_writes() {
        let mut pace = ActivePace::default();
        pace.accrue(1000, LEVEL, 1000);
        assert!(!pace.may_copy(), "no victim, no rate");
        pace.start_victim(100, 8192);
        pace.accrue(1000, LEVEL, 1000);
        assert!(
            !pace.may_copy(),
            "the blocks before the victim earn nothing"
        );
    }

    #[test]
    fn credit_is_capped_and_reset() {
        let mut pace = ActivePace::default();
        pace.start_victim(4096, 8192);
        pace.accrue(1_000_000, LEVEL, 339);
        assert_eq!(pace.credit, 339 * CREDIT_SCALE);
        pace.reset(1_000_000);
        assert!(!pace.may_copy());
        pace.accrue(1_000_001, LEVEL, 339);
        assert!(pace.may_copy(), "earning resumes from the reset point");
    }

    #[test]
    fn the_ramp_rises_as_free_segments_fall_toward_the_floor() {
        // Start below 15 free segments, victim floor 8: a span of 7.
        assert_eq!(
            Ramp::new(15, 8, 20),
            Ramp {
                numerator: 7,
                denominator: 7
            }
        );
        assert_eq!(
            Ramp::new(15, 8, 15),
            Ramp {
                numerator: 7,
                denominator: 7
            }
        );
        assert_eq!(
            Ramp::new(15, 8, 9),
            Ramp {
                numerator: 7,
                denominator: 1
            }
        );
        assert_eq!(
            Ramp::new(15, 8, 4),
            Ramp {
                numerator: 7,
                denominator: 1
            }
        );
        let mut pace = ActivePace::default();
        pace.start_victim(4096, 8192);
        pace.accrue(10, Ramp::new(15, 8, 9), 1000);
        assert_eq!(
            pace.credit,
            70 * CREDIT_SCALE,
            "seven times level near the floor"
        );
    }
}
