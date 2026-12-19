//! The determinism gate of TODO-1 step 1. The inline cleaner takes the cleaner thread out of
//! the image: two runs of one overwrite-heavy script, on copies of the same formatted image and
//! a clock that never moves, must give byte-identical backings and equal statistics, and the
//! script must reach victim cleaning, discards and barrier publications so the gate is not
//! vacuous. The pinned golden statistics catch the drift the two-run comparison inside one
//! process cannot: deterministic changes across runs and builds. The backing bytes get no byte
//! pin yet — the volume ID comes from /dev/urandom at format time — until TODO-1 step 4 seeds it.
use super::*;
use crate::{
    CleanerMode, LogWrites, MaintenanceStep, ManualClock, ReclaimStats, SelectionMode, Volume,
};
use std::time::{Duration, Instant};

/// The log wraps inside the script: 40 segments of 64 blocks, 1024 logical blocks.
const SEGMENTS: u64 = 40;
const SEGMENT_BLOCKS: u32 = 64;
const VOLUME_BLOCKS: u32 = 1024;
/// Bounded: every write appends one block, so the whole log exhausts well before this.
const MAXIMUM_WRITES: u32 = 2 * SEGMENTS as u32 * SEGMENT_BLOCKS;
/// Bounded: each victim takes a selection, a window or two and two publications.
const MAXIMUM_STEPS: usize = 4000;
const CLEANER_WAIT: Duration = Duration::from_secs(20);

fn value(index: u32) -> [u8; BLOCK_SIZE] {
    let mut block = [0; BLOCK_SIZE];
    for chunk in block.as_chunks_mut::<4>().0 {
        chunk.copy_from_slice(&index.to_le_bytes());
    }
    block
}

/// The script's write sequence: seeded xorshift, the same in both runs.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

/// One run of the script on the formatted image at `path`, with the inline cleaner and a
/// clock that never moves. Four phases: unique data seals the first segments, overwriting
/// half leaves them partly dead, idle cleaning scans and copies those victims, then seeded
/// overwrites fill the log until the active cleaner turns on and the active phase ends — at
/// the stop watermark or stalled on a no-gain window. Returns the backing bytes after close
/// and the two statistics at close time.
fn run_script(path: &std::path::Path) -> io::Result<(Vec<u8>, ReclaimStats, LogWrites)> {
    let mut volume = open_live_with_options(
        path,
        VolumeOpenOptions {
            cleaner: CleanerMode::Inline,
            write_buffer_bytes: 8 * BLOCK_SIZE as u64,
            ..VolumeOpenOptions::default()
        },
    )?;
    // Phase 1: unique data across the first sixteen segments; every block is live.
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    volume.flush()?;
    // Phase 2: overwrite every second block, so the sealed segments end up about half dead
    // and the new copies append at the heads.
    for lba in (0..VOLUME_BLOCKS).step_by(2) {
        volume.write_block(lba, &value(10_000 + lba))?;
    }
    volume.flush()?;
    // Phase 3: idle cleaning takes the old, mostly dead segments: selection, window scans,
    // copies, releases and discards. A clock that never moves ends a slice only on Idle or
    // Waiting; on Waiting the run waits for the cleaner's reported events instead of moving
    // on, so the phase ends with cleaning applied, not merely scheduled.
    let clock = ManualClock::new(Instant::now());
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps <= MAXIMUM_STEPS, "idle cleaning never stopped");
        match volume.maintain_for(SelectionMode::Idle, Duration::from_secs(3600), &clock)? {
            MaintenanceStep::Waiting => {
                if !volume.wait_for_cleaner(CLEANER_WAIT)? {
                    break;
                }
            }
            MaintenanceStep::Idle => break,
            _ => {}
        }
    }
    // Phase 4: seeded overwrites fill the log until the active cleaner turns on; the active
    // phase then ends when the cleaner stops at its watermark or a window closes stalled —
    // freeing no more than it appended. Throttle stays on, so writes may run active steps
    // and waits inline.
    let mut random = Random(0x9e37_79b9);
    let mut writes = 0u32;
    while !volume.active_cleaner() {
        writes += 1;
        assert!(
            writes <= MAXIMUM_WRITES,
            "free space never fell to the start threshold"
        );
        volume.write_block(random.next() % VOLUME_BLOCKS, &value(writes))?;
        if writes.is_multiple_of(7) {
            volume.flush()?;
        }
    }
    volume.flush()?;
    steps = 0;
    while volume.active_cleaner() {
        steps += 1;
        assert!(steps <= MAXIMUM_STEPS, "active cleaning never stopped");
        match volume.maintain_for(SelectionMode::Active, Duration::from_secs(3600), &clock)? {
            MaintenanceStep::Waiting => {
                if !volume.wait_for_cleaner(CLEANER_WAIT)? {
                    break;
                }
            }
            MaintenanceStep::Idle => break,
            _ => {}
        }
    }
    // The active phase ends with the cleaner inactive: it stopped at the watermark or a
    // no-gain window stalled it. The loop's early breaks would leave it active and fail
    // here, so the gate pins the end state instead of assuming the stop threshold.
    assert!(
        !volume.active_cleaner(),
        "phase 4 ended with the active cleaner still running"
    );
    let stats = volume.reclaim_stats();
    let log_writes = volume.log_writes();
    volume.close()?;
    let bytes = std::fs::read(path)?;
    Ok((bytes, stats, log_writes))
}

/// The golden pin of the inline run: every counter of the two statistics at close, measured on
/// the pinned toolchain and stable across processes. What it catches: the gate's two runs share
/// one process and one build, so their comparison only fails on nondeterminism inside that
/// process; a change that is deterministic but different — an engine edit, a different compiler
/// or codegen — still passes A == B, but it moves these counters and the pin fails.
///
/// The backing bytes deliberately get no byte pin yet: the volume ID comes from /dev/urandom at
/// format time and seeds every payload checksum (ADR-12), so two processes format different IDs
/// and their images differ by design. Both runs of the gate share the one master's ID, so the
/// in-process comparison is unaffected; a cross-process byte hash would fail on every fresh
/// run. TODO-1 step 4 (a seed for format; the volume ID becomes the generator's first u64) is
/// what makes the byte pin pinnable. See the 2026-12-13 review reply in the wiki's determinism
/// TODO.
const GOLDEN_RECLAIM_STATS: ReclaimStats = ReclaimStats {
    victims_selected: 81,
    windows_scanned: 81,
    scan_blocks_read: 5184,
    payloads_proposed: 3073,
    payloads_copied: 3073,
    payloads_stale: 0,
    proposals_rejected_source: 0,
    snapshots_copied: 0,
    snapshots_dirtied: 6,
    index_pages_dirtied: 1,
    table_pages_dirtied: 0,
    victims_pending: 0,
    segments_released_without_scan: 81,
    segments_freed: 81,
    segments_freed_total: 81,
    barrier_publications: 160,
    discards_issued: 81,
    discards_failed: 0,
    payloads_corrupt: 0,
    pressure_steps: 0,
    pressure_waits: 0,
    enospc_all_live: 0,
    select_calls: 83,
    active_stalls: 1,
    active_pauses: 0,
    throttle_steps: 0,
    throttle_waits: 0,
};

const GOLDEN_LOG_WRITES: LogWrites = LogWrites {
    user_payload_blocks: 2317,
    user_footer_blocks: 322,
    relocation_payload_blocks: 3073,
    relocation_footer_blocks: 125,
    metadata_blocks: 376,
    link_blocks: 97,
    link_fsyncs: 97,
};

/// The volume ID is random per format (the startup seed arrives with TODO-1 step 4), and both
/// runs share the one master's ID, so the inputs the two runs fix are the write sequence and
/// the cleaner's event order — plus the golden statistics below.
#[test]
fn inline_cleaner_runs_of_one_script_give_byte_identical_backings() -> io::Result<()> {
    let master = TemporaryBacking::new()?;
    format_segments(&master, VOLUME_BLOCKS, SEGMENTS, SEGMENT_BLOCKS)?;
    let first = TemporaryBacking::new()?;
    std::fs::copy(&master.0, &first.0)?;
    let second = TemporaryBacking::new()?;
    std::fs::copy(&master.0, &second.0)?;

    let (bytes_a, stats_a, log_a) = run_script(&first.0)?;
    let (bytes_b, stats_b, log_b) = run_script(&second.0)?;

    assert_eq!(bytes_a.len(), bytes_b.len(), "backing lengths differ");
    if bytes_a != bytes_b {
        let offset = bytes_a
            .iter()
            .zip(&bytes_b)
            .position(|(a, b)| a != b)
            .expect("equal lengths, differing contents");
        panic!("backings differ at byte {offset}");
    }
    // The script reached victim cleaning, discards and barrier publications.
    assert!(
        stats_a.victims_selected > 0,
        "cleaning never selected a victim"
    );
    assert!(
        stats_a.payloads_copied > 0,
        "cleaning never copied a payload"
    );
    assert!(stats_a.segments_freed > 0, "no segment was freed");
    assert!(
        stats_a.barrier_publications > 0,
        "no barrier publication ran"
    );
    assert!(stats_a.discards_issued > 0, "no discard was issued");
    assert_eq!(stats_a, stats_b, "reclaim statistics differ");
    assert_eq!(log_a, log_b, "log writes differ");
    assert_eq!(
        stats_a, GOLDEN_RECLAIM_STATS,
        "reclaim statistics drifted from the golden run"
    );
    assert_eq!(
        log_a, GOLDEN_LOG_WRITES,
        "log writes drifted from the golden run"
    );
    Ok(())
}

/// What this proves: an injected cleaner error surfaces from `maintain`. On the threaded
/// cleaner, a scan failure injected into the next scan makes the cleaning loop return Err —
/// the writer latches the volume and the waits surface the error instead of a clean finish.
/// What it does not prove: that the gate's byte comparison can fail — it never calls
/// `run_script` or compares backings; the golden hash is the control for the drift the
/// comparison cannot see. Measured alongside: `Command::Delay` (2ms, 100ms over both phases;
/// 50ms over phase 4 alone) never changes the image, because the script waits for the cleaner
/// at every phase-4 wait, so the outcome is cleaner-speed independent.
#[test]
fn threaded_cleaner_with_injected_scan_failure_surfaces_from_maintain() -> io::Result<()> {
    let master = TemporaryBacking::new()?;
    format_segments(&master, VOLUME_BLOCKS, SEGMENTS, SEGMENT_BLOCKS)?;
    let first = TemporaryBacking::new()?;
    std::fs::copy(&master.0, &first.0)?;

    let mut volume = open_live_with_options(
        &first.0,
        VolumeOpenOptions {
            cleaner: CleanerMode::Thread,
            write_buffer_bytes: 8 * BLOCK_SIZE as u64,
            ..VolumeOpenOptions::default()
        },
    )?;
    // Seal segments and make them partly dead, so idle cleaning has victims to scan.
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    for lba in (0..VOLUME_BLOCKS).step_by(2) {
        volume.write_block(lba, &value(10_000 + lba))?;
    }
    volume.flush()?;
    volume.fail_next_cleaner_scan()?;

    let clock = ManualClock::new(Instant::now());
    let cleaning = (|volume: &mut Volume, clock: &ManualClock| -> io::Result<()> {
        let mut steps = 0;
        loop {
            steps += 1;
            assert!(steps <= MAXIMUM_STEPS, "idle cleaning never stopped");
            match volume.maintain_for(SelectionMode::Idle, Duration::from_secs(3600), clock)? {
                MaintenanceStep::Waiting => {
                    if !volume.wait_for_cleaner(CLEANER_WAIT)? {
                        break;
                    }
                }
                MaintenanceStep::Idle => break,
                _ => {}
            }
        }
        Ok(())
    })(&mut volume, &clock);

    assert!(
        cleaning.is_err(),
        "the injected scan failure did not surface from maintain: {cleaning:?}"
    );
    Ok(())
}
