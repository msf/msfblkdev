//! The determinism gate of TODO-1 step 1. The inline cleaner takes the cleaner thread out of
//! the image: two runs of one overwrite-heavy script, on copies of the same formatted image and
//! a clock that never moves, must give byte-identical backings and equal statistics, and the
//! script must reach victim cleaning, discards and barrier publications so the gate is not
//! vacuous.
use super::*;
use crate::{CleanerMode, LogWrites, MaintenanceStep, ManualClock, ReclaimStats, SelectionMode};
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

/// One run of the script on the formatted image at `path`. Four phases: unique data seals the
/// first segments, overwriting half leaves them partly dead, idle cleaning scans and copies
/// those victims, then seeded overwrites fill the log until the active cleaner runs to the stop
/// threshold. Returns the backing bytes after close and the two statistics at close time.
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
    // Waiting; the inline cleaner reports every event inside `send`.
    let clock = ManualClock::new(Instant::now());
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps <= MAXIMUM_STEPS, "idle cleaning never stopped");
        match volume.maintain_for(SelectionMode::Idle, Duration::from_secs(3600), &clock)? {
            MaintenanceStep::Idle | MaintenanceStep::Waiting => break,
            _ => {}
        }
    }
    // Phase 4: seeded overwrites fill the log until the active cleaner turns on, then clean to
    // the stop threshold. Throttle stays on, so writes may run active steps and waits inline.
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
    let stats = volume.reclaim_stats();
    let log_writes = volume.log_writes();
    volume.close()?;
    let bytes = std::fs::read(path)?;
    Ok((bytes, stats, log_writes))
}

/// The volume ID is fixed by the shared format (the startup seed arrives with TODO-1 step 4),
/// so the only image inputs left are the write sequence and the cleaner's event order — both
/// fixed here.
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
    Ok(())
}
