//! The writer's side of reclamation: hand windows to the cleaner thread, apply what it
//! proposes, run the freeing barrier and hand freed segments over for discard.
use super::*;
use crate::MAXIMUM_PAYLOAD_BLOCKS;
use crate::accounted_io::{WriteKind, WriteRequests};
use crate::format_v5::{
    RecordHeader, RecordKind,
    data_record::DataRecord,
    mapping_page::{MappingPageRecord, PageExpectation},
    reclaim::{
        Entry, MetadataKind, ProposalBuffer, ReclaimStats,
        active::ActiveProgress,
        cleaner::{CleanerPort, Command, DISCARD_SLOTS, Event, InlineCleaner, ThreadedCleaner},
        debt::{CleaningDebt, Ramp},
        scanner::ScanCursor,
        scheduler::ActiveWatermarks,
        select::{Selection, SelectionMode, copy_overhead_blocks, select},
    },
    reservation::ensure_user_space,
};
use io_uring::types;
use std::collections::VecDeque;
use std::os::fd::{AsRawFd, RawFd};
use std::time::Duration;

/// How long a write under pressure, or held back by the active cleaner's debt, waits for one
/// cleaner window before it fails.
const PRESSURE_WAIT: Duration = Duration::from_secs(60);

/// Payloads one maintenance step copies. A whole window took about 1 ms of writer time at 80%
/// fill, and every request waited for it; a chunk of 64 takes about a quarter of that and costs
/// one record footer per 64 copies.
const APPLY_CHUNK_PAYLOADS: usize = 64;

/// Copy debt, in windows, past which a write waits for the cleaner (the stop zone). Between one
/// window and this, each write runs one step without waiting (the slowdown zone), as RocksDB's
/// write controller slows writes before it stops them. At the throttle floor every write that
/// owes more than one window waits.
const THROTTLE_HARD_WINDOWS: u64 = 4;

/// Extra steps a held-back write may run beyond two per window of one victim: a selection, the
/// publications that free the previous victims and a few waits for the cleaner.
const THROTTLE_EXTRA_STEPS: u32 = 8;

/// What one maintenance step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaintenanceStep {
    /// A scanned window was applied.
    Applied,
    /// A victim window was handed to the cleaner for reading.
    Scanning,
    /// A checkpoint advanced the freeing barrier; `freed` segments became allocatable.
    Published { freed: u32 },
    /// The cleaner holds the only work there is; nothing changes until its event arrives.
    Waiting,
    /// Nothing to do: no pending release, no proposals and no eligible victim.
    Idle,
}

// Only this preflight refusal is recoverable. A backing operation can return the
// same errno after a partial publication, when the writer must not continue.
#[derive(Debug)]
enum MaintenanceError {
    NoPublicationRoom,
    Failed(io::Error),
}

impl From<io::Error> for MaintenanceError {
    fn from(error: io::Error) -> Self {
        Self::Failed(error)
    }
}

/// Where the current victim's scan stands on the writer's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScanState {
    None,
    /// The next window can be requested with this cursor.
    Ready(ScanCursor),
    /// The cleaner holds the cursor and one window buffer.
    InFlight,
}

/// How free segments are returned to the backing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackingDiscard {
    Off,
    /// After durable release: `fallocate(PUNCH_HOLE | KEEP_SIZE)` on a regular file,
    /// `BLKDISCARD` on a block device.
    #[default]
    HolePunch,
}

pub(crate) struct Reclaim {
    /// The cleaner behind one dynamic object: the dynamic call happens once per window and
    /// `Volume` stays non-generic (TODO-1 step 1).
    cleaner: Box<dyn CleanerPort + Send>,
    pool: Vec<ProposalBuffer>,
    queue: VecDeque<ProposalBuffer>,
    scan: ScanState,
    accepted: Box<[u32]>,
    pub(crate) stats: ReclaimStats,
    discard: BackingDiscard,
    discard_disabled: bool,
    pub(super) discards_in_flight: usize,
    active: ActiveProgress,
    debt: CleaningDebt,
    /// Payloads of the queue's front window already applied, in LBA order.
    applied_payloads: usize,
    /// Whether writes wait for the active cleaner's debt. Tests that build a full log with
    /// writes turn it off, so that the writes leave the log as they wrote it.
    throttle: bool,
    /// Whether victims are freed in batches. Tests of the one-victim cost turn it off.
    batched: bool,
}

impl Reclaim {
    pub(crate) fn new(
        backing: &File,
        backing_kind: crate::BackingKind,
        geometry: Geometry,
        volume_id: u64,
        cleaner_mode: crate::CleanerMode,
        shape: CleanerShape,
        discard: BackingDiscard,
    ) -> io::Result<Self> {
        let mut pool = Vec::new();
        pool.try_reserve_exact(shape.proposal_buffers as usize)
            .map_err(|_| io::Error::other("proposal pool allocation failed"))?;
        for _ in 0..shape.proposal_buffers {
            pool.push(ProposalBuffer::new(shape)?);
        }
        let mut queue = VecDeque::new();
        queue
            .try_reserve_exact(shape.proposal_buffers as usize)
            .map_err(|_| io::Error::other("proposal queue allocation failed"))?;
        let cleaner: Box<dyn CleanerPort + Send> = match cleaner_mode {
            crate::CleanerMode::Thread => Box::new(ThreadedCleaner::spawn(
                backing,
                backing_kind,
                geometry,
                volume_id,
            )?),
            crate::CleanerMode::Inline => Box::new(InlineCleaner::new(
                backing,
                backing_kind,
                geometry,
                volume_id,
            )?),
        };
        Ok(Self {
            cleaner,
            pool,
            queue,
            scan: ScanState::None,
            accepted: crate::format_v5::segments::filled(shape.window_blocks as usize, 0)?,
            stats: ReclaimStats::default(),
            discard,
            discard_disabled: false,
            discards_in_flight: 0,
            active: ActiveProgress::default(),
            debt: CleaningDebt::default(),
            applied_payloads: 0,
            throttle: true,
            batched: true,
        })
    }

    /// Heap held by the writer's side and lent to the cleaner: every window buffer and the
    /// acceptance scratch.
    pub(crate) fn allocated_bytes(&self) -> usize {
        self.pool
            .iter()
            .chain(self.queue.iter())
            .map(|buffer| buffer.allocated_bytes())
            .sum::<usize>()
            + std::mem::size_of_val(self.accepted.as_ref())
    }
}

impl Volume {
    /// Reclamation statistics since open.
    pub fn reclaim_stats(&self) -> ReclaimStats {
        ReclaimStats {
            segments_released_without_scan: self.log.segments.emptied_count(),
            segments_freed_total: self.log.segments.freed_count(),
            ..self.reclaim.stats
        }
    }

    /// Bytes appended per head and record class since open.
    pub fn log_writes(&self) -> crate::LogWrites {
        self.log.writes
    }

    /// Runs one bounded maintenance step without blocking. Under `Pressure` the writer
    /// prefers the emptiest victim; `Idle` prefers old, mostly dead segments and keeps the
    /// reserve; `Active` prefers the emptiest victim and checks its progress (see
    /// `active_cleaner`). Pressure and active victims may spend the reserve: it holds one
    /// victim's copies and publications, and only one victim is cleaned at a time. Every copy,
    /// in any mode, pays back the active cleaner's debt (see `throttle_write`). A publication
    /// that won't fit returns `ENOSPC` before writing. A backing `ENOSPC` fails the volume.
    pub fn maintain(&mut self, mode: SelectionMode) -> io::Result<MaintenanceStep> {
        self.check_operational()?;
        let copies = self.copy_blocks();
        let step = if mode == SelectionMode::Active {
            self.maintain_active()
        } else {
            let result = self.maintain_step(mode);
            self.finish_maintenance(result)
        };
        let window = u64::from(CleanerShape::window_blocks(self.log.geometry));
        self.reclaim.debt.repay(self.copy_blocks() - copies, window);
        step
    }

    /// One active step inside the progress check. Between victims, a full window gets its
    /// verdict before the next selection, so a stall never starts another victim. A step that
    /// finds nothing to start pauses the cleaner. No user write runs inside a maintenance step,
    /// so every block the step appends is the cleaner's cost.
    fn maintain_active(&mut self) -> io::Result<MaintenanceStep> {
        // Take the cleaner's reports first: one may end the current victim, and the window's
        // verdict must come before the next selection.
        let polled = self.poll_cleaner();
        self.latch(polled)?;
        let segment_blocks = u64::from(self.log.geometry.blocks_per_segment);
        let user_blocks = self.log.writes.user_payload_blocks;
        let freed = self.log.segments.freed_count();
        if self
            .reclaim
            .active
            .follow_latch(self.log.segments.active_starts())
        {
            self.reclaim.debt.reset();
        }
        if self.reclaim.active.window_full()
            && self.between_victims()
            && self
                .reclaim
                .active
                .close_window(freed, segment_blocks, user_blocks)
        {
            self.reclaim.stats.active_stalls += 1;
            crate::log_info!(
                "event=active_cleaner_stalled free_segments={}",
                self.log.segments.allocatable_count()
            );
            return Ok(MaintenanceStep::Idle);
        }
        self.reclaim.active.begin_step(freed);
        let appended = self.log.writes.appended_blocks();
        let victims = self.reclaim.stats.victims_selected;
        let result = self.maintain_step(SelectionMode::Active);
        self.reclaim.active.record_step(
            self.log.writes.appended_blocks() - appended,
            self.reclaim.stats.victims_selected > victims,
        );
        // No victim can start, or a due publication does not fit: either way the next tick
        // would repeat the same full selection for nothing.
        let nothing_to_start = matches!(
            result,
            Ok(MaintenanceStep::Idle) | Err(MaintenanceError::NoPublicationRoom)
        );
        if nothing_to_start && self.between_victims() {
            self.reclaim.stats.active_pauses += 1;
            self.reclaim.active.pause(user_blocks, segment_blocks);
        }
        self.finish_maintenance(result)
    }

    /// Holds a write that is about to take a new block while the active cleaner owes more than
    /// one window of copies. The write first adds its own debt: the copies that keep free space
    /// level for one user block, raised by the ramp as free space falls toward the victim floor.
    /// While the debt exceeds one window, the writer runs active steps and waits for the
    /// cleaner's reads, so user writes slow down to the rate the cleaner sustains.
    ///
    /// The hold ends when the debt is within one window, when the active cleaner turns off or
    /// pauses, when a step finds nothing to do, or when a publication does not fit. The write
    /// then goes on, and admission decides whether it fits. Without the active cleaner nothing
    /// is held.
    pub(super) fn throttle_write(&mut self) -> io::Result<()> {
        if !self.reclaim.throttle || !self.active_cleaner() {
            return Ok(());
        }
        let geometry = self.log.geometry;
        let watermarks = self.active_watermarks();
        let ramp = Ramp::new(
            watermarks.start(),
            watermarks.floor(),
            self.log.segments.allocatable_count(),
        );
        self.reclaim.debt.admit(1, ramp);
        let window = u64::from(CleanerShape::window_blocks(geometry));
        if !self.reclaim.debt.exceeds(window) {
            return Ok(());
        }
        let at_floor = self.log.segments.allocatable_count() <= watermarks.floor();
        let hard = window * THROTTLE_HARD_WINDOWS;
        if at_floor {
            self.hold_write(window)
        } else if self.reclaim.debt.exceeds(hard) {
            self.hold_write(hard)
        } else {
            self.soft_throttle_step()
        }
    }

    /// The slowdown zone: the write runs one active step, a chunk of copies at most, and never
    /// waits for the cleaner's reads. Spread over many writes, this pays the debt in small steps.
    fn soft_throttle_step(&mut self) -> io::Result<()> {
        self.reclaim.stats.throttle_steps += 1;
        match self.maintain(SelectionMode::Active) {
            Ok(_) => Ok(()),
            // A publication that does not fit; admission decides whether the write fits.
            Err(error) if !self.is_failed() && error.raw_os_error() == Some(libc::ENOSPC) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// The stop zone: the write runs active steps, and waits for the cleaner's reads, until the
    /// debt is back at `hard_blocks`.
    fn hold_write(&mut self, hard_blocks: u64) -> io::Result<()> {
        let geometry = self.log.geometry;
        let window = CleanerShape::window_blocks(geometry);
        let step_limit = 2 * geometry.blocks_per_segment.div_ceil(window) + THROTTLE_EXTRA_STEPS;
        // Bounded by `step_limit`: past it the write goes on and the next write continues.
        for _ in 0..step_limit {
            if !self.reclaim.debt.exceeds(hard_blocks) || !self.active_cleaner() {
                return Ok(());
            }
            self.reclaim.stats.throttle_steps += 1;
            match self.maintain(SelectionMode::Active) {
                Ok(MaintenanceStep::Idle) => return Ok(()),
                Ok(MaintenanceStep::Waiting) => {
                    self.reclaim.stats.throttle_waits += 1;
                    if !self.wait_for_cleaner(PRESSURE_WAIT)? {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "cleaner did not report while a write waited for it",
                        ));
                    }
                }
                Ok(_) => {}
                // A publication that does not fit; admission decides whether the write fits.
                Err(error) if !self.is_failed() && error.raw_os_error() == Some(libc::ENOSPC) => {
                    return Ok(());
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Lets writes go on whatever the active cleaner owes.
    #[cfg(test)]
    pub(crate) fn unthrottle_writes(&mut self) {
        self.reclaim.throttle = false;
    }

    /// Frees each victim before the next one starts, as before batching.
    #[cfg(test)]
    pub(crate) fn unbatch_victims(&mut self) {
        self.reclaim.batched = false;
    }

    /// Blocks the relocation head has appended: copied payloads and their footers.
    fn copy_blocks(&self) -> u64 {
        self.log.writes.relocation_payload_blocks + self.log.writes.relocation_footer_blocks
    }

    /// No victim is being scanned or applied, and no release waits for a publication.
    fn between_victims(&self) -> bool {
        self.reclaim.scan == ScanState::None
            && self.reclaim.queue.is_empty()
            && self.log.segments.pending_free_count() == 0
    }

    fn finish_maintenance<T>(&mut self, result: Result<T, MaintenanceError>) -> io::Result<T> {
        match result {
            Ok(value) => Ok(value),
            Err(MaintenanceError::NoPublicationRoom) => {
                Err(io::Error::from_raw_os_error(libc::ENOSPC))
            }
            Err(MaintenanceError::Failed(error)) => self.latch(Err(error)),
        }
    }

    /// Waits up to `timeout` for the cleaner to report on outstanding work and applies the
    /// report to the writer's state. `Ok(false)` when nothing is outstanding or the wait timed
    /// out; the next `maintain` acts on what arrived.
    pub fn wait_for_cleaner(&mut self, timeout: Duration) -> io::Result<bool> {
        self.check_operational()?;
        if self.reclaim.cleaner.outstanding() == 0 {
            return Ok(false);
        }
        let waited = self.reclaim.cleaner.recv_timeout(timeout);
        match waited {
            Ok(Some(event)) => {
                let handled = self.handle_cleaner_event(event);
                self.latch(handled)?;
                let polled = self.poll_cleaner();
                self.latch(polled)?;
                Ok(true)
            }
            Ok(None) => Ok(false),
            Err(error) => self.latch::<bool>(Err(error)),
        }
    }

    /// Commands the cleaner has not reported on yet: scans, view swaps and discards.
    pub fn cleaner_outstanding(&self) -> usize {
        self.reclaim.cleaner.outstanding()
    }

    /// A descriptor that becomes readable when the cleaner has reported; a request loop polls
    /// it and then calls `maintain`. The threaded mode always has one; the inline mode does its
    /// work inside `send` and has nothing to poll, and the daemon selects the threaded mode.
    pub fn cleaner_wakeup_fd(&self) -> RawFd {
        self.reclaim
            .cleaner
            .wakeup_fd()
            .expect("the inline cleaner has no wakeup descriptor")
    }

    /// Applies every event the cleaner has reported and clears its wake-up, without running
    /// a maintenance step. A request loop calls this when the wake-up descriptor fires but the
    /// scheduler says not to maintain yet; otherwise the descriptor stays readable and a
    /// re-armed poll completes at once.
    pub fn poll_cleaner_events(&mut self) -> io::Result<()> {
        self.check_operational()?;
        let polled = self.poll_cleaner();
        self.latch(polled)
    }

    /// Tells the cleaner the geometry it must scan and discard against after backing growth.
    pub(crate) fn update_cleaner_geometry(&mut self) -> io::Result<()> {
        self.reclaim
            .cleaner
            .send(Command::Geometry(self.log.geometry))
    }

    /// Whether the active cleaner runs: free segments fell below the start threshold of
    /// `ActiveWatermarks` and have not yet climbed back to its stop threshold, and no pause
    /// holds it. A window of victims without net gain, or a step with no victim to start,
    /// pauses it for a number of user payload blocks. While it runs, request loops call
    /// `maintain(SelectionMode::Active)` between requests instead of waiting for an idle gap.
    pub fn active_cleaner(&self) -> bool {
        self.log.segments.active_cleaner()
            && !self
                .reclaim
                .active
                .paused(self.log.writes.user_payload_blocks)
    }

    /// Sets the active cleaner's thresholds for the current geometry and reserve. Called at
    /// open and after backing growth.
    pub(crate) fn set_active_watermarks(&mut self) {
        let watermarks = self.active_watermarks();
        self.log.segments.set_active_watermarks(watermarks);
    }

    /// Whether `maintain` has work that does not depend on the cleaner reporting first.
    pub fn maintenance_ready(&self) -> bool {
        !self.reclaim.queue.is_empty()
            || matches!(self.reclaim.scan, ScanState::Ready(_)) && !self.reclaim.pool.is_empty()
            || self.log.segments.pending_free_count() > 0
    }

    /// Runs maintenance steps until the volume is idle, waits on the cleaner, or `slice`
    /// elapses on `clock`, and returns the last step. Request loops call this at safe boundaries
    /// so that maintenance never holds the writer longer than one step past the slice.
    pub fn maintain_for(
        &mut self,
        mode: SelectionMode,
        slice: Duration,
        clock: &dyn crate::Clock,
    ) -> io::Result<MaintenanceStep> {
        let deadline = clock.now() + slice;
        // Bounded by the slice and by the work: every step that continues the loop did
        // bounded work, and a clock that never moves still ends at Idle or Waiting.
        loop {
            let step = self.maintain(mode)?;
            match step {
                MaintenanceStep::Idle | MaintenanceStep::Waiting => {
                    return Ok(step);
                }
                _ if clock.now() >= deadline => return Ok(step),
                _ => {}
            }
        }
    }

    /// Makes the cleaner sleep before every window read (tests of delayed cleaner I/O).
    #[cfg(test)]
    pub(crate) fn delay_cleaner(&mut self, delay: Duration) -> io::Result<()> {
        self.reclaim.cleaner.send(Command::Delay(delay))
    }

    /// Makes the cleaner report its next window read as failed (tests of cleaner failure).
    #[cfg(test)]
    pub(crate) fn fail_next_cleaner_scan(&mut self) -> io::Result<()> {
        self.reclaim.cleaner.send(Command::FailNextScan)
    }

    /// Whether `copy_blocks` on the Relocation head and `publications` worst-case checkpoints
    /// fit the Relocation head's room plus the allocatable segments. Publications are counted at
    /// their reserve size because the copies themselves dirty mapping pages and enlarge the
    /// publications that must follow them.
    fn maintenance_fits(&self, copy_blocks: u64, publications: u64) -> bool {
        let geometry = self.log.geometry;
        let writable = u64::from(geometry.blocks_per_segment - 1);
        let room_relocation = u64::from(self.log.head(HeadId::Relocation).room(geometry));
        let copy_segments = copy_blocks
            .saturating_sub(room_relocation)
            .div_ceil(writable);
        let publication_segments = publications * u64::from(self.reserve.publication_segments);
        copy_segments + publication_segments <= u64::from(self.log.segments.allocatable_count())
    }

    /// Whether one publication of the current dirty set fits the User head's room plus the
    /// allocatable segments.
    fn publication_fits(&self) -> bool {
        let geometry = self.log.geometry;
        let writable = u64::from(geometry.blocks_per_segment - 1);
        let room_user = u64::from(self.log.head(HeadId::User).room(geometry));
        let segments = self
            .publication_blocks()
            .saturating_sub(room_user)
            .div_ceil(writable);
        segments <= u64::from(self.log.segments.allocatable_count())
    }

    /// Free segments above which idle cleaning rests: half the log, and always more than the
    /// reserve so pressure cleaning keeps its room.
    fn idle_watermark(&self) -> u32 {
        (self.log.geometry.segment_count / 2).max(self.reserve.segments + 1)
    }

    /// Blocks user admission must leave alone while a victim waits for its second publication.
    pub(crate) fn maintenance_debt(&self) -> u64 {
        if self.log.segments.pending_free_count() > 0 {
            self.publication_blocks()
        } else {
            0
        }
    }

    /// Blocks one publication appends now: dirty snapshots, dirty index and table pages, and
    /// the links a crossing on each head could need.
    fn publication_blocks(&self) -> u64 {
        self.mapping.cache.dirty_count() as u64
            + self.log.index.dirty_page_count()
            + u64::from(self.log.segments.dirty_table_page_count())
            + 2
    }

    /// Free segments that let any victim start without spending the reserve: a worst-case
    /// relocation and two publications on top of it.
    #[cfg(test)]
    pub(crate) fn victim_floor(&self) -> u32 {
        self.reserve.segments
            + self.reserve.relocation_segments
            + 2 * self.reserve.publication_segments
    }

    /// Whether relocating `victim` and then publishing twice fits the space left, so that a
    /// started victim can always be released (the progress contract).
    ///
    /// Every mode may spend the reserve. That keeps the contract: user admission never takes
    /// the reserve, the reserve holds the copies and two publications of one worst-case victim,
    /// and one victim is cleaned at a time. So writes admitted while a victim is cleaned take at
    /// most the free space above the reserve, and the victim still fits. Idle and active
    /// cleaning used to keep the reserve: below the victim floor they could start no victim, so
    /// only pressure cleaning ran under load (BUG-PERF-2), and an idle log stayed at the floor.
    pub(crate) fn can_start_victim(&self, victim: u32) -> bool {
        let live = self.log.segments.live_blocks(victim);
        let copies = u64::from(live) + copy_overhead_blocks(live, self.reserve.relocation_batch);
        self.maintenance_fits(copies, 2)
    }

    fn maintain_step(&mut self, mode: SelectionMode) -> Result<MaintenanceStep, MaintenanceError> {
        self.poll_cleaner()?;
        // Ask for the next window before applying the last one, so the cleaner reads while
        // the writer copies.
        let dispatched = self.dispatch_scan()?;
        if let Some(buffer) = self.reclaim.queue.pop_front() {
            // Background steps copy one chunk, so the request loop runs between chunks instead
            // of waiting for a whole window. A write under pressure waits for the space anyway.
            let chunk = if mode == SelectionMode::Pressure {
                usize::MAX
            } else {
                APPLY_CHUNK_PAYLOADS
            };
            let result = self.apply_chunk(&buffer, chunk);
            if matches!(result, Ok(false)) {
                self.reclaim.queue.push_front(buffer);
            } else {
                self.reclaim.pool.push(buffer);
            }
            result?;
            return Ok(MaintenanceStep::Applied);
        }
        if dispatched {
            return Ok(MaintenanceStep::Scanning);
        }
        match self.reclaim.scan {
            ScanState::InFlight => return Ok(MaintenanceStep::Waiting),
            // Every window buffer is held elsewhere; nothing can be read until one returns.
            ScanState::Ready(_) => return Ok(MaintenanceStep::Idle),
            ScanState::None => {}
        }
        self.offer_discards()?;
        let pending = self.log.segments.pending_free_count();
        let watermarks = self.active_watermarks();
        // At the throttle floor a batch would hold space the writes are waiting for.
        let low = self.log.segments.allocatable_count() <= watermarks.floor();
        let batch = if self.reclaim.batched {
            watermarks.batch_victims()
        } else {
            1
        };
        if pending > 0 && (mode == SelectionMode::Pressure || low || pending >= batch) {
            // A write waits for space, or the batch is full: free the pending victims.
            return self.barrier_publication();
        }
        if mode == SelectionMode::Idle
            && self.log.segments.allocatable_count() >= self.idle_watermark()
        {
            // Plenty of free space: idle cleaning would only churn. Every barrier publication
            // leaves stale table pages behind, so without a floor on free space idle cleaning
            // feeds itself forever, one segment of stale metadata per cycle.
            return self.rest();
        }
        self.reclaim.stats.select_calls += 1;
        match select(&self.log, mode, None, self.reserve.relocation_batch) {
            Selection::Victim(_) | Selection::Nothing if self.reclaim.discards_in_flight > 0 => {
                // A freed segment is still being punched; it becomes allocatable when the
                // cleaner reports, so this is not the all-live case yet.
                Ok(MaintenanceStep::Waiting)
            }
            Selection::Victim(victim) if !self.can_start_victim(victim) => {
                // Copies would eat into the space the freeing publications need.
                self.rest()
            }
            Selection::Victim(victim) => {
                self.reclaim.debt.start_victim(
                    self.log.segments.live_blocks(victim),
                    self.log.geometry.blocks_per_segment,
                );
                let cursor = ScanCursor::start(
                    self.log.geometry,
                    victim,
                    self.log.segments.seal_lsn(victim),
                )?;
                self.reclaim.scan = ScanState::Ready(cursor);
                self.reclaim.stats.victims_selected += 1;
                Ok(if self.dispatch_scan()? {
                    MaintenanceStep::Scanning
                } else {
                    MaintenanceStep::Waiting
                })
            }
            // A recently sealed segment becomes eligible once both roots pass its seal LSN.
            Selection::AwaitPublication => self.barrier_publication(),
            Selection::Nothing => self.rest(),
        }
    }

    /// No victim starts now. Victims pending in a batch are freed instead of waiting, so a
    /// batch never holds space while the cleaner has nothing else to do.
    fn rest(&mut self) -> Result<MaintenanceStep, MaintenanceError> {
        if self.log.segments.pending_free_count() > 0 {
            return self.barrier_publication();
        }
        Ok(MaintenanceStep::Idle)
    }

    /// The active cleaner's thresholds for the current geometry and reserve.
    pub(crate) fn active_watermarks(&self) -> ActiveWatermarks {
        ActiveWatermarks::new(self.log.geometry, self.throttle_floor())
    }

    /// Free segments the write throttle defends: the reserve plus two publications, so that the
    /// checkpoints that free a batch of victims fit without touching the reserve.
    pub(crate) fn throttle_floor(&self) -> u32 {
        self.reserve.segments + 2 * self.reserve.publication_segments
    }

    /// Applies every event the cleaner has reported so far.
    fn poll_cleaner(&mut self) -> io::Result<()> {
        self.reclaim.cleaner.drain_wakeup();
        while let Some(event) = self.reclaim.cleaner.try_recv()? {
            self.handle_cleaner_event(event)?;
        }
        Ok(())
    }

    fn handle_cleaner_event(&mut self, event: Event) -> io::Result<()> {
        match event {
            Event::Scanned {
                cursor,
                buffer,
                report,
            } => {
                assert_eq!(self.reclaim.scan, ScanState::InFlight, "one scan at a time");
                self.reclaim.stats.windows_scanned += 1;
                self.reclaim.stats.scan_blocks_read += report.blocks_read;
                self.reclaim.stats.payloads_proposed += report.payloads_live;
                self.reclaim.stats.payloads_corrupt += report.payloads_corrupt;
                let sealed = self.log.segments.state(buffer.victim)
                    == crate::format_v5::segment_table::SegmentState::Sealed;
                if sealed {
                    self.reclaim.queue.push_back(buffer);
                } else {
                    // Overwrites emptied the victim during its scan: nothing left to apply.
                    self.reclaim.stats.proposals_rejected_source += 1;
                    self.reclaim.pool.push(buffer);
                }
                self.reclaim.scan = if cursor.done || !sealed {
                    ScanState::None
                } else {
                    ScanState::Ready(cursor)
                };
            }
            Event::Discarded { segment, result } => {
                self.reclaim.discards_in_flight -= 1;
                self.log.segments.finish_discard(segment);
                match result {
                    Ok(()) => self.reclaim.stats.discards_issued += 1,
                    Err(error) => {
                        // A free segment holds no live data, so a failed discard costs only
                        // space. Every reason is logged: a device without discard support
                        // fails with EOPNOTSUPP and would otherwise lose discard silently.
                        self.reclaim.stats.discards_failed += 1;
                        self.reclaim.discard_disabled = true;
                        crate::log_info!(
                            "event=backing_discard_disabled segment={segment} error={error}"
                        );
                    }
                }
            }
            Event::ScanFailed(error) => return Err(error),
        }
        Ok(())
    }

    /// Hands the next window of the current victim to the cleaner when a buffer is free.
    fn dispatch_scan(&mut self) -> io::Result<bool> {
        let ScanState::Ready(cursor) = self.reclaim.scan else {
            return Ok(false);
        };
        let Some(mut buffer) = self.reclaim.pool.pop() else {
            return Ok(false);
        };
        let (start, end) = cursor.window(self.log.geometry, buffer.arena.len())?;
        let segments = &self.log.segments;
        buffer.fill_live(start, (end - u64::from(start)) as usize, |block| {
            segments.is_live_block(block)
        });
        self.reclaim.scan = ScanState::InFlight;
        self.reclaim
            .cleaner
            .send(Command::Scan { cursor, buffer })?;
        Ok(true)
    }

    /// Takes the next scanned window out of the queue without applying it (tests only).
    #[cfg(test)]
    pub(crate) fn take_queued(&mut self) -> Option<ProposalBuffer> {
        self.reclaim.queue.pop_front()
    }

    /// Publishes so that pending victims move one barrier step and refreshes the view.
    fn barrier_publication(&mut self) -> Result<MaintenanceStep, MaintenanceError> {
        if !self.publication_fits() {
            return Err(MaintenanceError::NoPublicationRoom);
        }
        // Segments pending in the active root become free when this descriptor is durable.
        let freed = self.log.segments.published_free_transitions();
        let published = self
            .mapping
            .publish(&mut self.backing_io, &self.backing, &mut self.log)?;
        if !published {
            // Nothing was dirty: append a fresh table page so the publication advances the log.
            self.log.segments.mark_table_dirty(0);
            self.mapping
                .publish(&mut self.backing_io, &self.backing, &mut self.log)?;
        }
        self.reclaim.stats.barrier_publications += 1;
        self.reclaim.stats.segments_freed += u64::from(freed);
        self.offer_discards()?;
        Ok(MaintenanceStep::Published { freed })
    }

    /// Validates one scanned window against live state and appends the accepted copies.
    #[cfg(test)]
    pub(crate) fn apply_buffer(&mut self, buffer: &ProposalBuffer) -> io::Result<()> {
        self.apply_chunk(buffer, usize::MAX).map(|done| {
            assert!(done, "an unlimited chunk applies the whole window");
        })
    }

    /// Applies the next `chunk` payloads of a scanned window, and its metadata entries with the
    /// last chunk. Returns whether the window is done.
    fn apply_chunk(&mut self, buffer: &ProposalBuffer, chunk: usize) -> io::Result<bool> {
        let victim = buffer.victim;
        let segments = &self.log.segments;
        if segments.state(victim) != crate::format_v5::segment_table::SegmentState::Sealed
            || segments.seal_lsn(victim) != buffer.seal_lsn
        {
            self.reclaim.stats.proposals_rejected_source += 1;
            self.reclaim.applied_payloads = 0;
            return Ok(true);
        }
        let start = self.reclaim.applied_payloads;
        let end = start.saturating_add(chunk).min(buffer.payload_count());
        self.copy_payloads(buffer, start..end)?;
        if end < buffer.payload_count() {
            self.reclaim.applied_payloads = end;
            return Ok(false);
        }
        self.reclaim.applied_payloads = 0;
        for entry in buffer.entries() {
            match entry {
                Entry::Payload { .. } => {}
                Entry::Snapshot {
                    page_id,
                    source_block,
                } => {
                    self.relocate_snapshot(buffer, page_id, source_block)?;
                }
                Entry::Metadata {
                    kind,
                    id,
                    source_block,
                } => self.dirty_metadata(kind, id, source_block),
            }
        }
        if buffer.last_window {
            self.finish_victim(victim);
        }
        Ok(true)
    }

    fn finish_victim(&mut self, victim: u32) {
        let segments = &mut self.log.segments;
        if segments.state(victim) != crate::format_v5::segment_table::SegmentState::Sealed {
            // The last payload died while the windows were applied; the remap released it.
            return;
        }
        if segments.live_blocks(victim) == 0 && segments.metadata_blocks(victim) == 0 {
            segments
                .mark_pending_free(victim)
                .expect("sealed victim without references");
            self.reclaim.stats.victims_pending += 1;
        } else {
            // Something the scan could not move stays live: a payload whose bytes fail their
            // checksum, or a payload a buffered overwrite will replace. The next mapping change
            // that touches the segment clears the mark, and an emptied segment is released by
            // the remap itself.
            segments.mark_stuck(victim);
        }
    }

    /// Filters `range` of the window's payloads, in LBA order, against current mappings and
    /// buffered writes, then packs the survivors into records on the Relocation head without
    /// copying their bytes.
    fn copy_payloads(
        &mut self,
        buffer: &ProposalBuffer,
        range: std::ops::Range<usize>,
    ) -> io::Result<()> {
        let mut accepted = 0;
        let chunk = buffer
            .sorted_payloads()
            .enumerate()
            .skip(range.start)
            .take(range.len());
        for (index, entry) in chunk {
            let Entry::Payload {
                lba, source_block, ..
            } = entry
            else {
                unreachable!("sorted payloads are payload entries");
            };
            if self.write_buffer.get(lba).is_some() || self.current_physical(lba)? != source_block {
                self.reclaim.stats.payloads_stale += 1;
                continue;
            }
            self.reclaim.accepted[accepted] = index as u32;
            accepted += 1;
        }
        let mut start = 0;
        // Bounded by the accepted payloads: each iteration writes some or opens a segment.
        while start < accepted {
            let room = self
                .log
                .head(HeadId::Relocation)
                .payload_room(self.log.geometry);
            if room == 0 {
                self.log
                    .advance_head(&mut self.backing_io, &self.backing, HeadId::Relocation)?;
                continue;
            }
            let limit = (start + room).min(accepted);
            let end = self.preflight_relocation(buffer, start..limit)?;
            self.write_relocation_record(buffer, start..end)?;
            start = end;
        }
        Ok(())
    }

    fn current_physical(&mut self, lba: u32) -> io::Result<u32> {
        let page_id = lba / ENTRIES_PER_PAGE as u32;
        let entry = (lba % ENTRIES_PER_PAGE as u32) as usize;
        self.mapping.with_page(
            &mut self.backing_io,
            &self.backing,
            &mut self.log,
            page_id,
            CheckpointPolicy::Allow,
            |page| Ok(page.entries().physical_addr[entry]),
        )
    }

    fn accepted_payload(&self, buffer: &ProposalBuffer, index: usize) -> Entry {
        buffer.sorted_payload(self.reclaim.accepted[index] as usize)
    }

    /// Select the longest prefix whose mapping pages can all be dirtied atomically. Publish
    /// *before* appending the record if its pages plus the current dirty set cannot fit.
    fn preflight_relocation(
        &mut self,
        buffer: &ProposalBuffer,
        range: std::ops::Range<usize>,
    ) -> io::Result<usize> {
        let cache = &self.mapping.cache;
        let snapshot = cache.snapshot();
        let capacity = snapshot.sizing.capacity;
        let mut needed_slots = snapshot.dirty_slots;
        let mut pages = 0;
        let mut last_page = None;
        let mut end = range.start;
        for index in range.clone() {
            let Entry::Payload { lba, .. } = self.accepted_payload(buffer, index) else {
                unreachable!("accepted entries are payloads");
            };
            let page = lba / ENTRIES_PER_PAGE as u32;
            if last_page != Some(page) {
                if pages == capacity {
                    break;
                }
                pages += 1;
                last_page = Some(page);
                // Clean residents are evictable. Dirty pages outside this *exact* set,
                // including gaps between two accepted LBAs, must keep their slots.
                needed_slots += usize::from(cache.residency(page) != Some(true));
            }
            end = index + 1;
        }
        assert!(end > range.start, "nonempty prefix fits a nonempty cache");
        let record_bytes = (end - range.start + 1) as u64 * BLOCK_SIZE as u64;
        if needed_slots > capacity || self.checkpoint_due(record_bytes) {
            self.mapping
                .publish(&mut self.backing_io, &self.backing, &mut self.log)?;
            self.mapping.pressure_checkpoints += 1;
        }
        Ok(end)
    }

    fn write_relocation_record(
        &mut self,
        buffer: &ProposalBuffer,
        range: std::ops::Range<usize>,
    ) -> io::Result<()> {
        let count = range.len();
        let header = self.log.data_header(HeadId::Relocation, count);
        let start = header.start(self.log.geometry)?;
        let mut record = DataRecord::empty(header);
        let volume_id = self.log.volume_id;
        self.release_iovecs.0.clear();
        for (offset, index) in range.clone().enumerate() {
            let Entry::Payload { lba, source_block } = self.accepted_payload(buffer, index) else {
                unreachable!("accepted entries are payloads");
            };
            let bytes = buffer.block(source_block);
            record.lba_ids[offset] = lba;
            record.checksums[offset] =
                payload_checksum(volume_id, lba, start + offset as u32, bytes);
            self.release_iovecs.0.push(libc::iovec {
                iov_base: bytes.as_ptr() as *mut libc::c_void,
                iov_len: BLOCK_SIZE,
            });
        }
        record.encode(self.log.geometry, &mut self.footer_scratch.0)?;
        let iovecs = &mut self.release_iovecs.0;
        iovecs.push(libc::iovec {
            iov_base: self.footer_scratch.0.as_ptr() as *mut libc::c_void,
            iov_len: BLOCK_SIZE,
        });
        let mut requests = WriteRequests::new();
        let fd = types::Fd(self.backing.as_raw_fd());
        requests.push_vectored(fd, iovecs, start, self.backing_io.write_limits);
        self.backing_io.write(&requests, WriteKind::Other)?;
        #[cfg(any(test, feature = "test-failpoints"))]
        crate::pause_at_test_failpoint("relocation-record-write-complete")?;
        self.log.data_committed(HeadId::Relocation, header)?;
        self.install_record_mappings(&record, count)?;
        #[cfg(any(test, feature = "test-failpoints"))]
        crate::pause_at_test_failpoint("relocation-mapping-installed")?;
        self.reclaim.stats.payloads_copied += count as u64;
        Ok(())
    }

    /// A current snapshot in the victim: dirty it when resident, else copy it as a record.
    fn relocate_snapshot(
        &mut self,
        buffer: &ProposalBuffer,
        page_id: u32,
        source_block: u32,
    ) -> io::Result<()> {
        if self.log.index.snapshot_block(page_id) != source_block {
            return Ok(());
        }
        match self.mapping.cache.residency(page_id) {
            Some(true) => Ok(()),
            Some(false) => {
                self.mapping.with_page(
                    &mut self.backing_io,
                    &self.backing,
                    &mut self.log,
                    page_id,
                    CheckpointPolicy::Allow,
                    |mut page| {
                        page.mark_dirty();
                        Ok(())
                    },
                )?;
                self.reclaim.stats.snapshots_dirtied += 1;
                Ok(())
            }
            None => {
                let decoded = MappingPageRecord::decode(
                    buffer.block(source_block),
                    &PageExpectation {
                        geometry: self.log.geometry,
                        volume_id: self.log.volume_id,
                        page_id,
                        boundary: source_block,
                        maximum_lsn: buffer.seal_lsn,
                    },
                )?;
                let entries = decoded.entries;
                let header = self.log.append_metadata(
                    &mut self.backing_io,
                    &self.backing,
                    HeadId::Relocation,
                    RecordKind::MappingPage,
                    |log, header: RecordHeader, bytes| {
                        MappingPageRecord {
                            header,
                            page_id,
                            entries: entries.clone(),
                        }
                        .encode(log.geometry, bytes)
                    },
                )?;
                self.log.snapshot_written(page_id, header.boundary)?;
                self.reclaim.stats.snapshots_copied += 1;
                Ok(())
            }
        }
    }

    fn dirty_metadata(&mut self, kind: MetadataKind, id: u32, source_block: u32) {
        match kind {
            MetadataKind::Direct if self.log.index.direct_block(id) == source_block => {
                self.log.index.mark_direct_dirty(id);
                self.reclaim.stats.index_pages_dirtied += 1;
            }
            MetadataKind::Indirect if self.log.index.indirect_block(id) == source_block => {
                self.log.index.mark_indirect_dirty(id);
                self.reclaim.stats.index_pages_dirtied += 1;
            }
            MetadataKind::Table if self.log.segments.table_block(id) == source_block => {
                self.log.segments.mark_table_dirty(id);
                self.reclaim.stats.table_pages_dirtied += 1;
            }
            _ => {}
        }
    }

    /// Hands segments freed by the last barrier to the cleaner for hole punching, at most
    /// `DISCARD_SLOTS` at a time, excluding each from allocation until its punch completes.
    /// A backing without hole punching disables further discards.
    fn offer_discards(&mut self) -> io::Result<()> {
        // Bounded by the segments marked due and the discard slots.
        loop {
            if self.reclaim.discard == BackingDiscard::Off || self.reclaim.discard_disabled {
                while self.log.segments.take_discard_due().is_some() {}
                return Ok(());
            }
            if self.reclaim.discards_in_flight >= DISCARD_SLOTS {
                return Ok(());
            }
            let Some(segment) = self.log.segments.take_discard_due() else {
                return Ok(());
            };
            if self.log.segments.state(segment)
                != crate::format_v5::segment_table::SegmentState::Free
            {
                // Reallocated while it waited for a discard slot.
                continue;
            }
            self.log.segments.begin_discard(segment)?;
            self.reclaim.discards_in_flight += 1;
            // The punch runs on the cleaner ring, outside the foreground write recorder.
            self.backing_io.records_only = false;
            self.reclaim.cleaner.send(Command::Discard { segment })?;
        }
    }

    /// Runs maintenance under pressure until `demanded_blocks` fit or cleaning cannot make
    /// space. A step that only waits for the cleaner blocks on its report instead of spinning.
    /// When nothing is left to clean while writes are buffered, the buffer is released once: a
    /// buffered overwrite keeps the victim's old payload live until it lands, so victims that
    /// ended their scan with such payloads are stuck exactly until then. When the live data,
    /// its footers, the current metadata and the demanded blocks cannot fit the segments that
    /// cleaning could ever free, the loop ends with `ENOSPC` at once: otherwise every freed
    /// segment would be consumed again by copies and the barrier's own table pages and the
    /// writer would compact forever. A stall bound of one cycle per segment backs that check.
    pub(crate) fn reclaim_for_space(&mut self, demanded_blocks: u64) -> io::Result<()> {
        let mut released = false;
        let mut best_available = self.user_available();
        let mut stalled_cycles = 0;
        let stall_bound = self.log.geometry.segment_count;
        // Bounded: every non-idle step scans, applies, publishes or waits for one report; the
        // buffer is released at most once; Idle, infeasible space or stalled cycles end the loop.
        loop {
            if ensure_user_space(&self.log, self.reserve, demanded_blocks).is_ok() {
                return Ok(());
            }
            if !self.space_feasible(demanded_blocks) {
                self.reclaim.stats.enospc_all_live += 1;
                return Err(io::Error::from_raw_os_error(libc::ENOSPC));
            }
            self.reclaim.stats.pressure_steps += 1;
            let mut step = self.maintain(SelectionMode::Pressure)?;
            if step == MaintenanceStep::Idle && self.write_buffer.len() == 0 {
                let published = self.release_pinned_metadata();
                if self.finish_maintenance(published)? {
                    step = MaintenanceStep::Published { freed: 1 };
                }
            }
            match step {
                MaintenanceStep::Idle if !released && self.write_buffer.len() > 0 => {
                    released = true;
                    self.release_records(crate::ReleaseTrigger::Pressure)?;
                }
                MaintenanceStep::Idle => {
                    self.reclaim.stats.enospc_all_live += 1;
                    return Err(io::Error::from_raw_os_error(libc::ENOSPC));
                }
                MaintenanceStep::Waiting => {
                    self.reclaim.stats.pressure_waits += 1;
                    if !self.wait_for_cleaner(PRESSURE_WAIT)? {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "cleaner did not report within the pressure wait",
                        ));
                    }
                }
                MaintenanceStep::Published { freed } if freed > 0 => {
                    let available = self.user_available();
                    if available > best_available {
                        best_available = available;
                        stalled_cycles = 0;
                    } else {
                        stalled_cycles += 1;
                        if stalled_cycles >= stall_bound {
                            self.reclaim.stats.enospc_all_live += 1;
                            return Err(io::Error::from_raw_os_error(libc::ENOSPC));
                        }
                    }
                }
                _ => continue,
            }
        }
    }

    /// A scan may have copied the last live payload and dirtied the victim's last current
    /// snapshot, index or table page. Another scan cannot help. Publish the dirty metadata,
    /// then record PendingFree and Free. No foreground I/O interleaves with these checkpoints.
    fn release_pinned_metadata(&mut self) -> Result<bool, MaintenanceError> {
        use crate::format_v5::segment_table::SegmentState;
        if self.reclaim.scan != ScanState::None || !self.reclaim.queue.is_empty() {
            return Ok(false);
        }
        let g = self.log.geometry;
        let seg = &self.log.segments;
        let Some(victim) = (0..g.segment_count).find(|&s| {
            seg.state(s) == SegmentState::Sealed
                && seg.is_stuck(s)
                && seg.live_blocks(s) == 0
                && seg.metadata_blocks(s) != 0
        }) else {
            return Ok(false);
        };
        let writable = u64::from(g.blocks_per_segment - 1);
        // Dirty snapshots and indexes need writing once. The table group must fit one
        // segment in each of the three publications, wasting at most table_pages-1 blocks
        // per publication. Keep the two link slots charged by publication_fits, too.
        let required = self.mapping.cache.dirty_count() as u64
            + u64::from(g.direct_pages + g.indirect_pages)
            + 3 * u64::from(2 * g.table_pages - 1)
            + 2;
        let room = u64::from(self.log.head(HeadId::User).room(g));
        if required.saturating_sub(room).div_ceil(writable) > u64::from(seg.allocatable_count()) {
            return Ok(false);
        }
        for _ in 0..3 {
            self.barrier_publication()?;
            match self.log.segments.state(victim) {
                SegmentState::Free => return Ok(true),
                SegmentState::PendingFree => (),
                _ => return Ok(false), // A missed/corrupt reference must not be freed.
            }
        }
        Ok(false)
    }

    /// Whether the live payloads, their footers when packed, the current metadata and the
    /// demanded blocks fit the segments cleaning could ever free: every segment except the two
    /// open heads and the reserve.
    fn space_feasible(&self, demanded_blocks: u64) -> bool {
        let geometry = self.log.geometry;
        let writable = u64::from(geometry.blocks_per_segment - 1);
        let usable_segments =
            u64::from(geometry.segment_count).saturating_sub(2 + u64::from(self.reserve.segments));
        let metadata: u64 = (0..geometry.segment_count)
            .map(|segment| u64::from(self.log.segments.metadata_blocks(segment)))
            .sum();
        let live = self.live_blocks;
        live + live.div_ceil(MAXIMUM_PAYLOAD_BLOCKS as u64) + metadata + demanded_blocks
            <= usable_segments * writable
    }

    /// Blocks foreground writes may claim now: the User head's room plus the segments above
    /// the reserve.
    fn user_available(&self) -> u64 {
        crate::format_v5::heads::user_available_blocks(
            self.log.geometry,
            self.log.head(HeadId::User).room(self.log.geometry),
            self.log.segments.allocatable_count(),
            self.reserve,
        )
    }
}
