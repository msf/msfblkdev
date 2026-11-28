//! Raw reclamation through the cleaner thread: wraparound, release, stale sources, discard
//! and growth.
use super::*;
use crate::format_v4::segment_table::SegmentState;
use crate::{BackingDiscard, MaintenanceStep, SelectionMode};
use std::time::Duration;

mod descriptor_survival;

/// Longest a test waits for one cleaner report before it fails.
const CLEANER_WAIT: Duration = Duration::from_secs(20);

const SEGMENTS: u64 = 12;
/// Wraparound fixtures use 64-block segments so that packed records fill them.
const WRAP_SEGMENT_BLOCKS: u32 = 64;

fn fixture(volume_blocks: u32, segments: u64) -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, volume_blocks, segments, TINY_SEGMENT_BLOCKS)?;
    Ok(backing)
}

fn wrap_fixture(volume_blocks: u32) -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, volume_blocks, SEGMENTS, WRAP_SEGMENT_BLOCKS)?;
    Ok(backing)
}

fn options(write_buffer_blocks: u64) -> VolumeOpenOptions {
    VolumeOpenOptions {
        write_buffer_bytes: write_buffer_blocks * BLOCK_SIZE as u64,
        ..VolumeOpenOptions::default()
    }
}

/// A deterministic xorshift generator for LBAs and payload bytes.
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

fn value(index: u32) -> [u8; BLOCK_SIZE] {
    let mut block = [0; BLOCK_SIZE];
    for chunk in block.as_chunks_mut::<4>().0 {
        chunk.copy_from_slice(&index.to_le_bytes());
    }
    block
}

/// Runs maintenance until it reports Idle, returning the steps taken. Bounded by `limit`.
/// A step that waits on the cleaner blocks for its report instead of spinning.
fn drain(
    volume: &mut Volume,
    mode: SelectionMode,
    limit: usize,
) -> io::Result<Vec<MaintenanceStep>> {
    let mut steps = Vec::new();
    for _ in 0..limit {
        let step = volume.maintain(mode)?;
        steps.push(step);
        match step {
            MaintenanceStep::Idle => return Ok(steps),
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
            }
            _ => {}
        }
    }
    Err(io::Error::other(format!(
        "maintenance did not become idle within {limit} steps: {steps:?}"
    )))
}

/// Waits until the cleaner has reported on everything it was handed.
fn settle(volume: &mut Volume) -> io::Result<()> {
    while volume.cleaner_outstanding() > 0 {
        assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
    }
    Ok(())
}

/// Runs maintenance until one window has been handed over and reported back, so the next
/// step applies it.
fn scan_one_window(volume: &mut Volume) -> io::Result<()> {
    for _ in 0..8 {
        if volume.maintain(SelectionMode::Pressure)? == MaintenanceStep::Scanning {
            settle(volume)?;
            return Ok(());
        }
    }
    Err(io::Error::other("no window was scanned"))
}

fn verify(volume: &mut Volume, oracle: &[Option<u32>]) -> io::Result<()> {
    let mut bytes = [0; BLOCK_SIZE];
    for (lba, expected) in oracle.iter().enumerate() {
        volume.read_block(lba as u32, &mut bytes)?;
        let expected = expected.map_or([0; BLOCK_SIZE], value);
        assert_eq!(bytes, expected, "LBA {lba}");
    }
    Ok(())
}

#[test]
fn overwrites_beyond_capacity_reuse_segments_and_keep_latest_values() -> io::Result<()> {
    let backing = wrap_fixture(128)?;
    let mut volume = open_live_with_options(&backing.0, options(8))?;
    let capacity_blocks = volume.space_usage()?.log_capacity_bytes / BLOCK_SIZE as u64;
    let mut oracle = [None; 128];
    let mut random = Random(0x9e37_79b9);
    // Cold payloads written once, spread through the churn, must survive every relocation.
    let writes = 3 * capacity_blocks as u32;
    let mut cold = 48;
    for index in 1..=writes {
        let lba = if index % 40 == 0 && cold < 80 {
            cold += 1;
            cold - 1
        } else {
            random.next() % 48
        };
        volume.write_block(lba, &value(index))?;
        oracle[lba as usize] = Some(index);
        if index % 7 == 0 {
            volume.flush()?;
        }
        if index % 50 == 0 {
            verify(&mut volume, &oracle)?;
        }
    }
    volume.flush()?;
    verify(&mut volume, &oracle)?;
    let stats = volume.reclaim_stats();
    let writes_done = volume.log_writes();
    let appended = writes_done.user_payload_blocks
        + writes_done.user_footer_blocks
        + writes_done.relocation_payload_blocks
        + writes_done.relocation_footer_blocks
        + writes_done.metadata_blocks
        + writes_done.link_blocks;
    assert!(
        appended > 2 * capacity_blocks,
        "the log must have wrapped: {appended} blocks"
    );
    assert!(stats.segments_freed >= 3, "{stats:?}");
    assert!(stats.payloads_copied > 0, "{stats:?}");
    assert!(stats.victims_selected >= 3, "{stats:?}");
    assert_eq!(stats.enospc_all_live, 0);
    assert!(writes_done.relocation_payload_blocks > 0);
    volume.log.segments.check_conservation()?;
    let usage = volume.space_usage()?;
    assert!(usage.free_segments >= 1, "{usage:?}");
    assert_eq!(usage.live_bytes, 80 * BLOCK_SIZE as u64);
    volume.close()?;
    let mut reopened = open_live_with_options(&backing.0, options(8))?;
    verify(&mut reopened, &oracle)?;
    reopened.log.segments.check_conservation()?;
    assert_eq!(reopened.space_usage()?.live_bytes, 80 * BLOCK_SIZE as u64);
    reopened.close()
}

#[test]
fn entirely_dead_victim_is_freed_without_copies_and_its_space_is_punched() -> io::Result<()> {
    let backing = fixture(8, SEGMENTS)?;
    let mut volume = open_live_with_options(&backing.0, options(1))?;
    for lba in 0..3 {
        volume.write_block(lba, &value(lba + 1))?;
    }
    assert_eq!(volume.log.head(HeadId::User).segment, 0);
    // The fourth record does not fit: segment 0 seals with three dead-to-be payloads.
    for lba in 0..3 {
        volume.write_block(lba, &value(lba + 10))?;
    }
    assert_eq!(volume.log.segments.state(0), SegmentState::Sealed);
    assert_eq!(volume.log.segments.live_blocks(0), 0);
    volume.flush()?;
    let allocated_before = volume.space_usage()?.allocated_bytes;

    let mut steps = Vec::new();
    // Bounded: the first publication re-emits the table page that segment 0 still held, which
    // empties it; the barrier's two publications then free it. Pressure mode: idle cleaning
    // rests while most of the log is free.
    for _ in 0..16 {
        let step = volume.maintain(SelectionMode::Pressure)?;
        steps.push(step);
        match step {
            MaintenanceStep::Published { freed } if freed > 0 => break,
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?);
            }
            _ => {}
        }
    }
    settle(&mut volume)?;
    let stats = volume.reclaim_stats();
    assert!(
        matches!(steps.last(), Some(MaintenanceStep::Published { freed: 1 })),
        "{steps:?}"
    );
    assert_eq!(stats.payloads_copied, 0, "{stats:?}");
    assert_eq!(stats.victims_selected, 0, "{stats:?}");
    assert_eq!(stats.segments_released_without_scan, 1, "{stats:?}");
    assert_eq!(stats.segments_freed, 1);
    assert_eq!(stats.discards_issued, 1);
    assert_eq!(volume.log.segments.state(0), SegmentState::Free);
    assert!(
        volume.space_usage()?.allocated_bytes < allocated_before,
        "hole punch released space"
    );
    volume.log.segments.check_conservation()?;
    let oracle: Vec<Option<u32>> = (0..8).map(|lba| (lba < 3).then_some(lba + 10)).collect();
    verify(&mut volume, &oracle)?;
    volume.close()?;
    let mut reopened = open_live_with_options(&backing.0, options(1))?;
    assert_eq!(reopened.log.segments.state(0), SegmentState::Free);
    verify(&mut reopened, &oracle)?;
    reopened.close()
}

#[test]
fn backing_discard_can_be_disabled() -> io::Result<()> {
    let backing = fixture(8, SEGMENTS)?;
    let mut volume = open_live_with_options(
        &backing.0,
        VolumeOpenOptions {
            backing_discard: BackingDiscard::Off,
            ..options(1)
        },
    )?;
    for round in [1, 10] {
        for lba in 0..3 {
            volume.write_block(lba, &value(lba + round))?;
        }
    }
    let steps = drain(&mut volume, SelectionMode::Pressure, 40)?;
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, MaintenanceStep::Published { freed } if *freed > 0))
    );
    settle(&mut volume)?;
    assert_eq!(volume.reclaim_stats().discards_issued, 0);
    assert_eq!(volume.reclaim_stats().discards_failed, 0);
    volume.close()
}

fn relocate_sparse_pages(slots: usize) -> io::Result<()> {
    let page = crate::mapping_cache::ENTRIES_PER_PAGE as u32;
    let backing = fixture(3 * page, SEGMENTS)?;
    let options = VolumeOpenOptions {
        cache_budget_bytes: Some(
            crate::CacheSizing::for_capacity(slots)
                .unwrap()
                .allocated_bytes as u64,
        ),
        ..options(1)
    };
    let mut volume = open_live_with_options(&backing.0, options)?;
    // Seal segment zero with exactly two live payloads on mapping pages 0 and 2.
    for (index, lba) in [0, 2 * page, 1, 1].into_iter().enumerate() {
        volume.write_block(lba, &value(index as u32 + 10))?;
    }
    volume.flush()?;
    scan_one_window(&mut volume)?;
    assert_eq!(volume.reclaim_stats().payloads_proposed, 2);
    // Dirty page 1 while the proposal is waiting. Only pages 0 and 2 need relocation.
    volume.write_block(page, &value(14))?;
    assert_eq!(
        volume.maintain(SelectionMode::Pressure)?,
        MaintenanceStep::Applied
    );
    assert_eq!(volume.reclaim_stats().payloads_copied, 2);
    volume.flush()?;
    drop(volume);
    let mut reopened = open_live_with_options(&backing.0, options)?;
    let mut bytes = [0; BLOCK_SIZE];
    for (lba, expected) in [(0, 10), (2 * page, 11), (1, 13), (page, 14)] {
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(expected), "LBA {lba}");
    }
    reopened.close()
}

#[test]
fn relocation_accounts_for_dirty_pages_between_nonadjacent_source_pages() -> io::Result<()> {
    relocate_sparse_pages(2)
}

#[test]
fn relocation_splits_records_that_need_more_pages_than_the_cache() -> io::Result<()> {
    relocate_sparse_pages(1)
}

#[test]
fn user_overwrite_or_discard_between_scan_and_apply_rejects_the_stale_copy() -> io::Result<()> {
    for discard in [false, true] {
        let backing = fixture(8, SEGMENTS)?;
        let mut volume = open_live_with_options(&backing.0, options(1))?;
        // Segment 0: LBAs 0..3; the fourth write seals it with LBAs 0 and 1 still live.
        for lba in 0..3 {
            volume.write_block(lba, &value(lba + 1))?;
        }
        volume.write_block(2, &value(20))?;
        assert_eq!(volume.log.segments.state(0), SegmentState::Sealed);
        assert_eq!(volume.log.segments.live_blocks(0), 2);
        volume.flush()?;
        // Publish twice so segment 0 is eligible, then scan it.
        scan_one_window(&mut volume)?;
        assert_eq!(volume.reclaim_stats().payloads_proposed, 2);
        // The user changes LBA 1 before the writer applies the window.
        if discard {
            volume.discard_blocks(1, 1)?;
        } else {
            volume.write_block(1, &value(30))?;
        }
        assert_eq!(
            volume.maintain(SelectionMode::Pressure)?,
            MaintenanceStep::Applied
        );
        let stats = volume.reclaim_stats();
        assert_eq!(stats.payloads_stale, 1, "{stats:?}");
        assert_eq!(stats.payloads_copied, 1);
        let mut bytes = [0; BLOCK_SIZE];
        volume.read_block(1, &mut bytes)?;
        assert_eq!(bytes, if discard { [0; BLOCK_SIZE] } else { value(30) });
        volume.read_block(0, &mut bytes)?;
        assert_eq!(bytes, value(1));
        volume.close()?;
        let mut reopened = open_live_with_options(&backing.0, options(1))?;
        reopened.read_block(1, &mut bytes)?;
        assert_eq!(bytes, if discard { [0; BLOCK_SIZE] } else { value(30) });
        reopened.read_block(0, &mut bytes)?;
        assert_eq!(bytes, value(1));
        reopened.close()?;
    }
    Ok(())
}

#[test]
fn proposal_from_a_reused_victim_is_rejected_by_its_seal_lsn() -> io::Result<()> {
    let backing = fixture(8, SEGMENTS)?;
    // Two window buffers: the test holds one while maintenance continues with the other.
    let mut volume = open_live_with_options(
        &backing.0,
        VolumeOpenOptions {
            heap: HeapBudgetOptions {
                cleaner_bytes: Some(2 * 1024 * 1024),
                ..HeapBudgetOptions::default()
            },
            ..options(1)
        },
    )?;
    for lba in 0..3 {
        volume.write_block(lba, &value(lba + 1))?;
    }
    volume.write_block(3, &value(4))?;
    assert_eq!(volume.log.segments.state(0), SegmentState::Sealed);
    volume.flush()?;
    scan_one_window(&mut volume)?;
    let held = volume.take_queued().expect("a scanned window");
    assert_eq!(held.victim, 0);
    let old_seal = held.seal_lsn;
    // Kill the victim's payloads, let maintenance free it and write until segment 0 is reused.
    for lba in 0..3 {
        volume.write_block(lba, &value(lba + 40))?;
    }
    drain(&mut volume, SelectionMode::Pressure, 60)?;
    // The barrier freed segment 0; the lowest free segment is reallocated as soon as a head
    // advances, so it is either free or in a later incarnation.
    assert!(volume.reclaim_stats().segments_freed >= 1);
    let mut writes = 50;
    while volume.log.segments.state(0) == SegmentState::Free {
        volume.write_block(5, &value(writes))?;
        writes += 1;
        assert!(writes < 200, "segment 0 was never reallocated");
    }
    assert!(
        volume.log.segments.state(0) != SegmentState::Sealed
            || volume.log.segments.seal_lsn(0) != old_seal
    );
    let before = mapping_arrays(&volume)?;
    volume.apply_buffer(&held)?;
    assert_eq!(volume.reclaim_stats().proposals_rejected_source, 1);
    assert_eq!(mapping_arrays(&volume)?, before);
    assert_ne!(volume.log.segments.seal_lsn(0), old_seal);
    let mut bytes = [0; BLOCK_SIZE];
    for lba in 0..3 {
        volume.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(lba + 40));
    }
    volume.close()
}

#[test]
fn fallback_to_the_older_root_replays_a_link_into_a_pending_segment() -> io::Result<()> {
    let backing = fixture(8, SEGMENTS)?;
    let mut volume = open_live_with_options(&backing.0, options(1))?;
    for round in [1, 10] {
        for lba in 0..3 {
            volume.write_block(lba, &value(lba + round))?;
        }
    }
    // Free segment 0 through the barrier: pending in root A, free in root B.
    let steps = drain(&mut volume, SelectionMode::Pressure, 40)?;
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, MaintenanceStep::Published { freed } if *freed > 0))
    );
    assert_eq!(volume.log.segments.state(0), SegmentState::Free);
    let newest_slot = volume.log.active_slot;
    let newest_lsn = volume.log.checkpoint_lsn();
    let older_lsn = volume.log.protected_lsn();
    assert!(older_lsn < newest_lsn);
    // Write until the User head reuses segment 0, then add a marker and flush without publishing.
    let mut writes = 100;
    while volume.log.head(HeadId::User).segment != 0 {
        volume.write_block(4, &value(writes))?;
        writes += 1;
        assert!(writes < 300, "segment 0 was never reused");
    }
    volume.write_block(5, &value(777))?;
    volume.flush()?;
    assert_eq!(
        volume.log.checkpoint_lsn(),
        newest_lsn,
        "no publication after the barrier"
    );
    let last_write = writes - 1;
    drop(volume);

    // Damage root B; recovery must select A, where segment 0 is PendingFree, and still follow
    // the link into it (review finding T7).
    let file = OpenOptions::new().read(true).write(true).open(&backing.0)?;
    let offset = newest_slot.block() as u64 * BLOCK_SIZE as u64 + 100;
    let mut byte = [0; 1];
    file.read_exact_at(&mut byte, offset)?;
    byte[0] ^= 0xff;
    file.write_all_at(&byte, offset)?;
    file.sync_all()?;
    drop(file);

    let mut reopened = open_live_with_options(&backing.0, options(1))?;
    assert_eq!(reopened.log.checkpoint_lsn(), older_lsn);
    assert_eq!(reopened.log.segments.state(0), SegmentState::Open);
    let mut bytes = [0; BLOCK_SIZE];
    reopened.read_block(5, &mut bytes)?;
    assert_eq!(bytes, value(777));
    reopened.read_block(4, &mut bytes)?;
    assert_eq!(bytes, value(last_write));
    for lba in 0..3 {
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(lba + 10));
    }
    reopened.log.segments.check_conservation()?;
    reopened.close()
}

#[test]
fn backing_growth_adds_free_segments_and_is_idempotent_by_bound() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    // Five segments: two heads plus the reserve. One write fits, the second cannot.
    format_segments(&backing, 8, 5, TINY_SEGMENT_BLOCKS)?;
    let grown_blocks = 2 + 9 * u64::from(TINY_SEGMENT_BLOCKS);
    let mut volume = open_live_with_options(
        &backing.0,
        VolumeOpenOptions {
            growth_capacity_bytes: Some(grown_blocks * BLOCK_SIZE as u64),
            ..options(1)
        },
    )?;
    volume.write_block(0, &value(1))?;
    assert_eq!(
        volume.write_block(1, &value(2)).unwrap_err().raw_os_error(),
        Some(libc::ENOSPC)
    );
    // An unrecorded extension stays unusable.
    OpenOptions::new()
        .write(true)
        .open(&backing.0)?
        .set_len((grown_blocks + 3) * BLOCK_SIZE as u64)?;
    assert_eq!(
        volume.write_block(1, &value(2)).unwrap_err().raw_os_error(),
        Some(libc::ENOSPC)
    );
    // Growth must fit the actual file and the preallocated state.
    assert!(
        volume
            .grow_backing((grown_blocks + 4) * BLOCK_SIZE as u64)
            .is_err()
    );
    assert!(
        volume
            .grow_backing((grown_blocks + 2 * u64::from(TINY_SEGMENT_BLOCKS)) * BLOCK_SIZE as u64)
            .is_err()
    );
    assert!(volume.grow_backing(BLOCK_SIZE as u64).is_err());
    volume.grow_backing(grown_blocks * BLOCK_SIZE as u64)?;
    assert_eq!(volume.log.geometry.segment_count, 9);
    assert_eq!(volume.space_usage()?.free_segments, 7);
    // A retry at the recovered bound appends nothing.
    let lsn = last_lsn(&volume);
    volume.grow_backing(grown_blocks * BLOCK_SIZE as u64)?;
    assert_eq!(last_lsn(&volume), lsn);
    // The trailing three blocks are a partial segment and do not count.
    volume.grow_backing((grown_blocks + 3) * BLOCK_SIZE as u64)?;
    assert_eq!(volume.log.geometry.segment_count, 9);
    assert_eq!(volume.log.geometry.backing_blocks, grown_blocks + 3);
    for lba in 1..8 {
        volume.write_block(lba, &value(lba + 1))?;
    }
    volume.close()?;
    let mut reopened = open_live_with_options(&backing.0, options(1))?;
    assert_eq!(reopened.log.geometry.segment_count, 9);
    let oracle: Vec<Option<u32>> = (0..8).map(|lba| Some(lba + 1)).collect();
    verify(&mut reopened, &oracle)?;
    reopened.log.segments.check_conservation()?;
    reopened.close()?;
    // A backing that shrank below the recorded bound is rejected.
    OpenOptions::new()
        .write(true)
        .open(&backing.0)?
        .set_len((grown_blocks - 1) * BLOCK_SIZE as u64)?;
    assert_eq!(
        open_live_with_options(&backing.0, options(1))
            .err()
            .unwrap()
            .kind(),
        io::ErrorKind::InvalidData
    );
    Ok(())
}

#[test]
fn growth_record_survives_sigkill_at_both_boundaries() -> io::Result<()> {
    const GROWN_BLOCKS: u64 = 2 + 9 * TINY_SEGMENT_BLOCKS as u64;
    if let Some(path) = std::env::var_os(CRASH_TEST_BACKING) {
        let mut volume = open_live_with_options(
            PathBuf::from(&path),
            VolumeOpenOptions {
                growth_capacity_bytes: Some(GROWN_BLOCKS * BLOCK_SIZE as u64),
                ..options(1)
            },
        )?;
        OpenOptions::new()
            .write(true)
            .open(&path)?
            .set_len(GROWN_BLOCKS * BLOCK_SIZE as u64)?;
        volume.grow_backing(GROWN_BLOCKS * BLOCK_SIZE as u64)?;
        return Err(io::Error::other("growth failpoint did not pause"));
    }
    for boundary in ["growth-write-complete", "growth-fsync-complete"] {
        for _ in 0..configured_crash_test_plan(2)?.repetitions {
            let backing = TemporaryBacking::new()?;
            format_segments(&backing, 8, 5, TINY_SEGMENT_BLOCKS)?;
            let mut volume = open_live_with_options(&backing.0, options(1))?;
            volume.write_block(0, &value(1))?;
            volume.close()?;
            sigkill_child_at_handshake(
                "tests::reclaim::growth_record_survives_sigkill_at_both_boundaries",
                &backing.0,
                boundary,
                Some(boundary),
            )?;
            let mut reopened = open_live_with_options(&backing.0, options(1))?;
            let segments = reopened.log.geometry.segment_count;
            assert!(segments == 5 || segments == 9, "{boundary}: {segments}");
            let mut bytes = [0; BLOCK_SIZE];
            reopened.read_block(0, &mut bytes)?;
            assert_eq!(bytes, value(1));
            if segments == 9 {
                reopened.write_block(1, &value(2))?;
            } else {
                // Retrying at the same bound succeeds exactly once more.
                reopened.grow_backing(GROWN_BLOCKS * BLOCK_SIZE as u64)?;
                assert_eq!(reopened.log.geometry.segment_count, 9);
            }
            reopened.close()?;
        }
    }
    Ok(())
}

#[test]
fn steady_state_writes_reads_and_maintenance_allocate_nothing() -> io::Result<()> {
    let backing = wrap_fixture(128)?;
    let mut volume = open_live_with_options(&backing.0, options(8))?;
    let mut random = Random(0x2545_f491);
    for index in 1..=300 {
        volume.write_block(random.next() % 48, &value(index))?;
    }
    volume.flush()?;
    // The first blocking wait on a channel allocates its thread-local waiter once: wait on a
    // cleaner report before measuring.
    for _ in 0..60 {
        if volume.maintain(SelectionMode::Pressure)? == MaintenanceStep::Waiting {
            assert!(volume.wait_for_cleaner(CLEANER_WAIT)?);
            break;
        }
    }
    settle(&mut volume)?;
    let (result, allocations) = super::allocations::measure(|| -> io::Result<()> {
        let mut bytes = [0; BLOCK_SIZE];
        for index in 301..=1500 {
            volume.write_block(random.next() % 48, &value(index))?;
            if index % 5 == 0 {
                volume.flush()?;
            }
            volume.read_block(random.next() % 16, &mut bytes)?;
        }
        for _ in 0..60 {
            match volume.maintain(SelectionMode::Idle)? {
                MaintenanceStep::Idle => break,
                MaintenanceStep::Waiting => {
                    volume.wait_for_cleaner(CLEANER_WAIT)?;
                }
                _ => {}
            }
        }
        volume.flush()
    });
    result?;
    assert_eq!(allocations, 0);
    assert!(volume.reclaim_stats().segments_freed > 0);
    volume.close()
}

/// After backing growth, the cleaner must scan and discard segments in the grown range: its
/// geometry follows the writer's, both when the writer grows and when replay applies a growth
/// record before the cleaner learned about it.
#[test]
fn cleaner_follows_backing_growth_at_runtime_and_after_replay() -> io::Result<()> {
    let grown_blocks = 2 + 16 * u64::from(TINY_SEGMENT_BLOCKS);
    let options = VolumeOpenOptions {
        growth_capacity_bytes: Some(grown_blocks * BLOCK_SIZE as u64),
        ..options(1)
    };
    // Five 8-block segments hold one write before growth; the fifteen that follow spread over
    // the grown range, and overwriting every other one leaves grown victims partially live.
    let populate = |backing: &TemporaryBacking| -> io::Result<Volume> {
        format_segments(backing, 16, 5, TINY_SEGMENT_BLOCKS)?;
        let mut volume = open_live_with_options(&backing.0, options)?;
        volume.write_block(0, &value(1))?;
        OpenOptions::new()
            .write(true)
            .open(&backing.0)?
            .set_len(grown_blocks * BLOCK_SIZE as u64)?;
        volume.grow_backing(grown_blocks * BLOCK_SIZE as u64)?;
        assert_eq!(volume.log.geometry.segment_count, 16);
        for lba in 1..16_u32 {
            volume.write_block(lba, &value(lba + 1))?;
        }
        for round in 1..=2_u32 {
            for lba in (1..16_u32).step_by(2) {
                volume.write_block(lba, &value(100 * round + lba))?;
            }
        }
        volume.flush()?;
        let grown_in_use = (5..16)
            .filter(|segment| volume.log.segments.state(*segment) != SegmentState::Free)
            .count();
        assert!(grown_in_use > 0, "grown segments were used");
        Ok(volume)
    };
    let expected = |lba: u32| {
        if lba == 0 {
            1
        } else if lba % 2 == 1 {
            200 + lba
        } else {
            lba + 1
        }
    };

    // Pressure cleaning has no floor of its own (`reclaim_for_space` stops when the write
    // fits), and on eight-block segments the barrier's own table pages keep producing victims,
    // so these loops stop once the grown range has been scanned, copied from and discarded.
    let cleaned = |volume: &mut Volume| -> io::Result<()> {
        for _ in 0..300 {
            let stats = volume.reclaim_stats();
            if stats.windows_scanned > 0
                && stats.payloads_copied > 0
                && stats.discards_issued > 0
                && volume.cleaner_outstanding() == 0
            {
                return Ok(());
            }
            match volume.maintain(SelectionMode::Pressure)? {
                MaintenanceStep::Idle => break,
                MaintenanceStep::Waiting => {
                    assert!(volume.wait_for_cleaner(CLEANER_WAIT)?);
                }
                _ => {}
            }
        }
        settle(volume)
    };

    let backing = TemporaryBacking::new()?;
    let mut volume = populate(&backing)?;
    cleaned(&mut volume)?;
    let stats = volume.reclaim_stats();
    assert!(stats.windows_scanned > 0, "{stats:?}");
    assert!(stats.payloads_copied > 0, "{stats:?}");
    assert!(stats.discards_issued > 0, "{stats:?}");
    assert_eq!(stats.discards_failed, 0, "{stats:?}");
    assert!(!volume.is_failed());
    let mut bytes = [0; BLOCK_SIZE];
    for lba in 0..16_u32 {
        volume.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(expected(lba)), "LBA {lba}");
    }
    volume.close()?;

    // Replay path: the same volume, dropped without publishing after the growth, is reopened
    // with the grown geometry coming from the replayed record.
    let backing = TemporaryBacking::new()?;
    let volume = populate(&backing)?;
    drop(volume);
    let mut reopened = open_live_with_options(&backing.0, options)?;
    assert_eq!(reopened.log.geometry.segment_count, 16);
    cleaned(&mut reopened)?;
    let stats = reopened.reclaim_stats();
    assert!(stats.windows_scanned > 0, "{stats:?}");
    assert!(stats.discards_issued > 0, "{stats:?}");
    assert_eq!(stats.discards_failed, 0, "{stats:?}");
    assert!(!reopened.is_failed());
    for lba in 0..16_u32 {
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(expected(lba)), "LBA {lba}");
    }
    reopened.close()
}

/// Return a live volume with no selectable victim and a sealed segment pinned only by a
/// snapshot that the last scan marked dirty. The caller owns the backing for the whole test.
fn metadata_only_stuck_victim() -> io::Result<(TemporaryBacking, Volume)> {
    let backing = fixture(1024, SEGMENTS)?;
    let mut volume = open_live_with_options(&backing.0, options(1))?;
    // Two pages: LBA 0 (page 0) and LBA 400 (page 1) share segment 0 with their snapshots.
    volume.write_block(0, &value(1))?;
    volume.write_block(400, &value(2))?;
    volume.close()?;
    let mut volume = open_live_with_options(&backing.0, options(1))?;
    let snapshot = volume.log.index.snapshot_block(1);
    assert_eq!(
        volume.log.geometry.segment_of(snapshot)?,
        0,
        "snapshot lives in segment 0"
    );
    // Make page 1 resident and clean, then kill segment 0's payloads without touching page 1.
    let mut bytes = [0; BLOCK_SIZE];
    volume.read_block(400, &mut bytes)?;
    for round in 1..=4_u32 {
        volume.write_block(0, &value(10 + round))?;
        volume.write_block(1, &value(20 + round))?;
    }
    volume.flush()?;
    assert_eq!(volume.log.segments.state(0), SegmentState::Sealed);
    assert!(volume.log.segments.metadata_blocks(0) > 0);
    let steps = drain(&mut volume, SelectionMode::Pressure, 200)?;
    settle(&mut volume)?;
    // The scan copied LBA 400 and dirtied page 1, so its snapshot in segment 0 stays current
    // until a publication re-emits it: the victim is stuck, not lost.
    assert_eq!(
        volume.log.segments.state(0),
        SegmentState::Sealed,
        "{steps:?}"
    );
    assert!(volume.log.segments.is_stuck(0));
    assert_eq!(volume.log.segments.live_blocks(0), 0);
    Ok((backing, volume))
}

#[test]
fn pressure_publishes_a_metadata_only_victim_without_reopen() -> io::Result<()> {
    let (backing, mut volume) = metadata_only_stuck_victim()?;
    let g = volume.log.geometry;
    let available = crate::format_v4::heads::user_available_blocks(
        g,
        volume.log.head(HeadId::User).room(g),
        volume.log.segments.allocatable_count(),
        volume.reserve,
    );
    volume.reclaim_for_space(available + 1)?;
    assert_eq!(volume.log.segments.state(0), SegmentState::Free);
    assert!(volume.reclaim_stats().segments_freed > 0);
    volume.write_block(2, &value(42))?;
    volume.flush()?;
    volume.close()?;
    let mut reopened = open_live_with_options(&backing.0, options(1))?;
    let mut bytes = [0; BLOCK_SIZE];
    for (lba, expected) in [(0, 14), (1, 24), (2, 42), (400, 2)] {
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, value(expected));
    }
    reopened.close()
}

/// A victim whose scan leaves only a resident, current snapshot behind is not lost: the next
/// publication re-emits the snapshot and the emptied segment is released without another scan.
#[test]
fn victim_left_with_only_current_metadata_is_released_after_the_next_publication() -> io::Result<()>
{
    let (backing, volume) = metadata_only_stuck_victim()?;
    let mut bytes = [0; BLOCK_SIZE];
    // Close publishes: the re-emission empties segment 0. The published root still says Sealed,
    // so open releases it without a scan and the barrier frees it.
    volume.close()?;
    let mut volume = open_live_with_options(&backing.0, options(1))?;
    assert_eq!(volume.log.segments.state(0), SegmentState::PendingFree);
    assert!(volume.reclaim_stats().segments_released_without_scan >= 1);
    let steps = drain(&mut volume, SelectionMode::Pressure, 200)?;
    settle(&mut volume)?;
    let stats = volume.reclaim_stats();
    assert!(
        matches!(
            volume.log.segments.state(0),
            SegmentState::Free | SegmentState::Open
        ),
        "segment 0 stays reclaimable: {:?} stuck={} {stats:?} {steps:?}",
        volume.log.segments.state(0),
        volume.log.segments.is_stuck(0)
    );
    assert!(
        stats.segments_freed > 0 || volume.log.segments.state(0) == SegmentState::Open,
        "{stats:?}"
    );
    volume.read_block(400, &mut bytes)?;
    assert_eq!(bytes, value(2));
    volume.read_block(0, &mut bytes)?;
    assert_eq!(bytes, value(14));
    volume.close()
}

#[test]
fn maintain_for_ends_its_slice_on_the_injected_clock() -> io::Result<()> {
    let backing = wrap_fixture(128)?;
    let mut volume = open_live_with_options(&backing.0, options(8))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    // Three full overwrites empty the first segments, so freeing publications are due.
    for pass in 1..=3 {
        for lba in 0..128 {
            volume.write_block(lba, &value(pass * 1000 + lba))?;
        }
        volume.flush()?;
    }
    assert!(volume.space_usage()?.pending_free_segments > 0);
    let clock = crate::ManualClock::new(std::time::Instant::now());
    // A zero slice ends after the first step that did work.
    let first = volume.maintain_for(SelectionMode::Idle, Duration::ZERO, &clock)?;
    assert!(
        matches!(first, MaintenanceStep::Published { .. }),
        "{first:?}"
    );
    // A clock that never reaches the deadline runs maintenance until nothing is left to do.
    let last = volume.maintain_for(SelectionMode::Idle, Duration::from_secs(3600), &clock)?;
    assert!(
        matches!(last, MaintenanceStep::Idle | MaintenanceStep::Waiting),
        "{last:?}"
    );
    Ok(())
}

/// The active cleaner turns on when writes leave fewer free segments than the start threshold,
/// stays on while active maintenance frees segments, and turns off at the stop threshold.
/// Forty segments keep the stop threshold reachable while the data stays live.
#[test]
fn active_cleaner_runs_from_the_start_to_the_stop_threshold() -> io::Result<()> {
    // Bounded: 40 segments of 64 blocks fill within this many single-block writes.
    const MAXIMUM_WRITES: u32 = 40 * 64;
    // Bounded: each victim takes a few windows and two publications.
    const MAXIMUM_STEPS: usize = 2000;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, 128, 40, WRAP_SEGMENT_BLOCKS)?;
    let mut volume = open_live_with_options(&backing.0, options(8))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    let watermarks = volume.active_watermarks();
    assert!(!volume.active_cleaner(), "a fresh log has room");
    let mut random = Random(0x9e37_79b9);
    let mut writes = 0;
    while !volume.active_cleaner() {
        writes += 1;
        assert!(
            writes <= MAXIMUM_WRITES,
            "free space never fell to the start threshold"
        );
        volume.write_block(random.next() % 48, &value(writes))?;
        if writes % 7 == 0 {
            volume.flush()?;
        }
    }
    let free = volume.log.segments.allocatable_count();
    assert!(
        watermarks.active(false, free),
        "on below start: {free} free"
    );
    assert_eq!(
        volume.reclaim_stats().pressure_steps,
        0,
        "on before writes had to clean"
    );
    for _ in 0..MAXIMUM_STEPS {
        if !volume.active_cleaner() {
            break;
        }
        match volume.maintain(SelectionMode::Active)? {
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
            }
            MaintenanceStep::Idle => panic!("active cleaning stopped below the stop threshold"),
            _ => {}
        }
    }
    let free = volume.log.segments.allocatable_count();
    assert!(!volume.active_cleaner(), "off again: {free} free");
    assert!(!watermarks.active(true, free), "off at stop: {free} free");
    assert!(volume.reclaim_stats().segments_freed > 0);
    volume.close()
}

/// A full log can hold no segment that is a quarter dead. Idle cleaning then refuses every
/// victim, but the active cleaner must still clean: any victim that frees more than its copies
/// append is worth it.
#[test]
fn active_cleaner_cleans_a_log_where_no_segment_is_a_quarter_dead() -> io::Result<()> {
    // Each victim gains a few blocks after its copies and publications, so whole free segments
    // appear only after several victims.
    const VICTIMS: u64 = 10;
    // Bounded: each victim takes a selection, a window or two and two publications.
    const MAXIMUM_STEPS: usize = 1000;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, 1536, 40, WRAP_SEGMENT_BLOCKS)?;
    // A buffer of one segment packs each record into a whole segment: one footer and one link.
    let mut volume = open_live_with_options(&backing.0, options(64))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    for lba in 0..1536 {
        volume.write_block(lba, &value(lba))?;
    }
    // One overwrite in six: every sealed segment ends about 20% dead with its footer and link,
    // below the idle quarter and enough for a progress window to gain space.
    for lba in (0..1536).step_by(6) {
        volume.write_block(lba, &value(10_000 + lba))?;
    }
    volume.flush()?;
    let floor = crate::format_v4::reclaim::select::idle_minimum_dead(volume.log.geometry);
    let sealed: Vec<u32> = (0..volume.log.geometry.segment_count)
        .filter(|&segment| volume.log.segments.state(segment) == SegmentState::Sealed)
        .collect();
    assert!(!sealed.is_empty());
    for &segment in &sealed {
        let dead = crate::format_v4::reclaim::select::dead_blocks(&volume.log, segment);
        assert!(dead > 0 && dead < floor, "segment {segment}: {dead} dead");
    }
    drain(&mut volume, SelectionMode::Idle, MAXIMUM_STEPS)?;
    assert_eq!(
        volume.reclaim_stats().victims_selected,
        0,
        "idle refuses them all"
    );
    let before = volume.log_writes();
    for _ in 0..MAXIMUM_STEPS {
        if volume.reclaim_stats().segments_freed >= VICTIMS {
            break;
        }
        match volume.maintain(SelectionMode::Active)? {
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
            }
            MaintenanceStep::Idle => panic!("active cleaning refused every victim"),
            _ => {}
        }
    }
    let stats = volume.reclaim_stats();
    assert!(stats.segments_freed >= VICTIMS, "{stats:?}");
    assert_eq!(stats.active_stalls, 0, "{stats:?}");
    // Net progress: the freed segments hold more blocks than the copies, their footers and
    // links, and the publications appended. The gain sits in head room, not in whole segments.
    let after = volume.log_writes();
    let appended = (after.relocation_payload_blocks - before.relocation_payload_blocks)
        + (after.relocation_footer_blocks - before.relocation_footer_blocks)
        + (after.link_blocks - before.link_blocks)
        + (after.metadata_blocks - before.metadata_blocks);
    let freed = stats.segments_freed * u64::from(volume.log.geometry.blocks_per_segment);
    assert!(
        freed > appended,
        "freed {freed} blocks, appended {appended}"
    );
    volume.close()
}

/// A log so full that each victim frees less than its copies and publications append: the active
/// cleaner stalls after one window of victims, and one segment of user writes lets it try again.
#[test]
fn active_cleaner_stalls_without_net_gain_until_a_segment_of_user_writes() -> io::Result<()> {
    // 400 segments of 64 blocks: the latch starts below 13 free segments; this fill leaves 11.
    const VOLUME_BLOCKS: u32 = 23_250;
    // Bounded: one window is eight victims of a selection, a window and two publications each.
    const MAXIMUM_STEPS: usize = 1000;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, VOLUME_BLOCKS, 400, WRAP_SEGMENT_BLOCKS)?;
    // A buffer of one segment packs each record into a whole segment: one footer and one link.
    let mut volume = open_live_with_options(&backing.0, options(64))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    // About one overwrite per segment: a victim gains about one block before its publications.
    for lba in (0..VOLUME_BLOCKS).step_by(62) {
        volume.write_block(lba, &value(lba + 1))?;
    }
    volume.flush()?;
    assert!(
        volume.active_cleaner(),
        "the latch is on and nothing stalled yet: {} free, {:?}",
        volume.log.segments.allocatable_count(),
        volume.active_watermarks()
    );
    for _ in 0..MAXIMUM_STEPS {
        if !volume.active_cleaner() {
            break;
        }
        match volume.maintain(SelectionMode::Active)? {
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
            }
            // The window's verdict: no net gain, so the step stalls instead of selecting.
            MaintenanceStep::Idle => break,
            _ => {}
        }
    }
    let stats = volume.reclaim_stats();
    assert_eq!(stats.active_stalls, 1, "{stats:?}");
    assert_eq!(stats.active_pauses, 0, "{stats:?}");
    assert_eq!(
        stats.victims_selected, 8,
        "the stall started no ninth victim"
    );
    assert!(
        volume.log.segments.active_cleaner(),
        "the latch itself stays on"
    );
    assert!(!volume.active_cleaner(), "stalled");
    for lba in 0..63 {
        volume.write_block(lba, &value(lba + 2))?;
    }
    volume.flush()?;
    assert!(
        !volume.active_cleaner(),
        "one block short of a segment of user writes"
    );
    volume.write_block(63, &value(65))?;
    volume.flush()?;
    assert!(
        volume.active_cleaner(),
        "a segment of user writes ends the stall"
    );
    volume.close()
}

/// Below the victim floor the active cleaner still starts victims: it may spend the reserve
/// (BUG-PERF-2). Once it stops gaining or finds nothing to start, it pauses instead of scanning
/// every segment on every tick, and one segment of user writes ends the pause.
#[test]
fn active_cleaner_starts_victims_below_the_victim_floor_then_pauses() -> io::Result<()> {
    // 400 segments of 64 blocks: this fill leaves fewer free segments than a victim start needs.
    const VOLUME_BLOCKS: u32 = 23_800;
    // Bounded: a few victims of a selection, a window and two publications each, then the
    // selection that finds nothing more to start.
    const MAXIMUM_STEPS: usize = 1000;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, VOLUME_BLOCKS, 400, WRAP_SEGMENT_BLOCKS)?;
    let mut volume = open_live_with_options(&backing.0, options(64))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    // One victim at a time: the test counts the victims and pauses of single starts.
    volume.unbatch_victims();
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    volume.flush()?;
    let free = volume.log.segments.allocatable_count();
    assert!(volume.active_cleaner(), "the latch is on: {free} free");
    assert!(free < volume.victim_floor(), "{free} free");
    let mut last = MaintenanceStep::Idle;
    for _ in 0..MAXIMUM_STEPS {
        last = volume.maintain(SelectionMode::Active)?;
        match last {
            MaintenanceStep::Waiting => {
                assert!(volume.wait_for_cleaner(CLEANER_WAIT)?, "cleaner report");
            }
            MaintenanceStep::Idle => break,
            _ => {}
        }
    }
    assert_eq!(last, MaintenanceStep::Idle);
    let stats = volume.reclaim_stats();
    assert!(stats.victims_selected >= 1, "{stats:?}");
    // The victims of a log this full gain little, so a window of them may stall the cleaner
    // before it runs out of victims to start. Either way it stops once, for one segment.
    assert_eq!(stats.active_pauses + stats.active_stalls, 1, "{stats:?}");
    assert!(!volume.active_cleaner(), "paused");
    for lba in 0..63 {
        volume.write_block(lba, &value(lba + 1))?;
    }
    volume.flush()?;
    assert!(
        !volume.active_cleaner(),
        "one block short of a segment of user writes"
    );
    volume.write_block(63, &value(64))?;
    volume.flush()?;
    assert!(
        volume.active_cleaner(),
        "a segment of user writes ends the pause"
    );
    volume.close()
}

/// Past the start threshold, writes alone keep the log out of pressure: with no maintenance call
/// at all, each write that finds the active cleaner more than one window behind runs active
/// steps first. Free space then settles above the reserve instead of falling to it.
#[test]
fn writes_wait_for_the_active_cleaner_instead_of_cleaning_under_pressure() -> io::Result<()> {
    // 15,000 live LBAs in 400 segments of 64 blocks: victims stay about 60% live, so cleaning
    // copies, and the latch starts 20 free segments, well above the reserve. Four passes latch
    // the cleaner and wrap the log.
    const VOLUME_BLOCKS: u32 = 15_000;
    const WRITES: u32 = VOLUME_BLOCKS * 4;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, VOLUME_BLOCKS, 400, WRAP_SEGMENT_BLOCKS)?;
    let mut volume = open_live_with_options(&backing.0, options(8))?;
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    let mut random = Random(0x9e37_79b9);
    let mut lowest_free = u32::MAX;
    let mut latched = false;
    for write in 1..=WRITES {
        volume.write_block(random.next() % VOLUME_BLOCKS, &value(write))?;
        if write % 7 == 0 {
            volume.flush()?;
        }
        latched |= volume.log.segments.active_cleaner();
        if latched {
            lowest_free = lowest_free.min(volume.log.segments.allocatable_count());
        }
    }
    let stats = volume.reclaim_stats();
    assert!(latched, "free space fell to the start threshold");
    assert!(stats.throttle_steps > 0, "{stats:?}");
    assert!(stats.payloads_copied > 0, "{stats:?}");
    assert_eq!(
        stats.pressure_steps, 0,
        "no write cleaned for itself: {stats:?}"
    );
    assert!(
        lowest_free > volume.reserve.segments,
        "free space stayed above the reserve: lowest {lowest_free}"
    );
    volume.close()
}

/// An idle log below the victim floor still compacts: idle cleaning may spend the reserve, so it
/// starts victims that are a quarter dead and frees segments. It used to keep the reserve, and an
/// idle log whose active cleaner had paused stayed at the floor until the next writes.
#[test]
fn idle_cleaning_compacts_a_log_below_the_victim_floor() -> io::Result<()> {
    // 400 segments of 64 blocks; bounded drain steps as in the other idle tests.
    const VOLUME_BLOCKS: u32 = 22_000;
    const MAXIMUM_STEPS: usize = 5000;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, VOLUME_BLOCKS, 400, WRAP_SEGMENT_BLOCKS)?;
    let mut volume = open_live_with_options(&backing.0, options(64))?;
    // The writes build the log under test; they must not clean it.
    volume.unthrottle_writes();
    for lba in 0..VOLUME_BLOCKS {
        volume.write_block(lba, &value(lba))?;
    }
    // Overwrite every other block of the oldest segments: they end half dead.
    let mut lba = 0;
    while volume.log.segments.allocatable_count() >= volume.victim_floor() {
        volume.write_block(lba, &value(lba + 1))?;
        lba += 2;
    }
    volume.flush()?;
    let before = volume.log.segments.allocatable_count();
    assert!(before < volume.victim_floor(), "{before} free");
    drain(&mut volume, SelectionMode::Idle, MAXIMUM_STEPS)?;
    let stats = volume.reclaim_stats();
    assert!(stats.victims_selected > 0, "{stats:?}");
    assert_eq!(stats.pressure_steps, 0, "{stats:?}");
    let after = volume.log.segments.allocatable_count();
    assert!(after > before, "free segments {before} -> {after}");
    volume.close()
}
