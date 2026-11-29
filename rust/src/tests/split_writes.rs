//! Split writes: a record larger than the backing's request limit is written as several
//! in-limit requests. It counts as written only when all of them complete, and a torn record
//! recovers as a torn single write did.
use super::*;
use crate::accounted_io::WriteLimits;
use crate::accounted_io::fault_plan::{Action, FaultPlan};
use crate::format_v5::segment_table::SegmentState;
use crate::io_accounting::{Reader, Writer};
use crate::{MaintenanceStep, SelectionMode};
use ::io_uring::opcode;

/// 1,500 mapping pages in eight 2,048-block segments: four full records fit segment 0.
const PAGES: u32 = 1500;
/// Four full records: one group.
const PAYLOADS: u32 = 4 * crate::MAXIMUM_PAYLOAD_BLOCKS as u32;
/// This machine's NVMe limit, 512 KiB: a full record is requests of 128, 128, 128 and 124 blocks.
const LIMIT_BLOCKS: u32 = 128;
const RECORD_BLOCKS: u64 = crate::MAXIMUM_RECORD_BLOCKS;

fn fixture() -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, PAGES * PAGE, 8, 2048)?;
    Ok(backing)
}

fn copy(backing: &TemporaryBacking) -> io::Result<TemporaryBacking> {
    let copy = TemporaryBacking::new()?;
    std::fs::copy(&backing.0, &copy.0)?;
    Ok(copy)
}

fn options() -> VolumeOpenOptions {
    VolumeOpenOptions {
        write_buffer_bytes: u64::from(PAYLOADS) * BLOCK_SIZE as u64,
        // Four records and their pages exceed the default heap share of a small volume.
        heap: HeapBudgetOptions {
            total_bytes: Some(64 << 20),
            ..HeapBudgetOptions::default()
        },
        ..VolumeOpenOptions::default()
    }
}

/// Distinct LBAs spread over the volume.
fn lba(index: u32) -> u32 {
    (index * 7919) % (PAGES * PAGE)
}

fn payload(index: u32) -> [u8; BLOCK_SIZE] {
    let mut block = [0x5a; BLOCK_SIZE];
    block[..4].copy_from_slice(&(index + 1).to_le_bytes());
    block
}

fn write_payloads(volume: &mut Volume, payloads: std::ops::Range<u32>) -> io::Result<()> {
    for index in payloads {
        volume.write_block(lba(index), &payload(index))?;
    }
    volume.flush()
}

/// Gives `volume` request limits as a block device would, and records its writes.
fn split(volume: &mut Volume, max_blocks: u32, chunk_blocks: u32) {
    volume.backing_io.write_limits = WriteLimits::for_test(max_blocks, chunk_blocks);
    volume.backing_io.observed_writes = Some(Vec::new());
}

fn observed(volume: &mut Volume) -> Vec<Vec<(u64, i32)>> {
    volume.backing_io.observed_writes.take().expect("observed")
}

/// Request sizes in blocks.
fn block_counts(requests: &[(u64, i32)]) -> Vec<u64> {
    requests
        .iter()
        .map(|&(_, bytes)| bytes as u64 / BLOCK_SIZE as u64)
        .collect()
}

/// Asserts that the requests follow each other on the backing and returns their blocks.
fn consecutive_blocks(requests: &[(u64, i32)]) -> u64 {
    let mut next = requests[0].0;
    for &(block, bytes) in requests {
        assert_eq!(block, next, "requests are consecutive: {requests:?}");
        next += bytes as u64 / BLOCK_SIZE as u64;
    }
    next - requests[0].0
}

#[test]
fn a_record_over_the_limit_is_written_as_in_limit_requests_and_the_same_bytes() -> io::Result<()> {
    let reference = fixture()?;
    let grouped = copy(&reference)?;
    let serial = copy(&reference)?;
    let mut volume = open_live_with_options(&reference.0, options())?;
    write_payloads(&mut volume, 0..PAYLOADS)?;
    volume.close()?;

    // Grouped: the four records' sixteen requests go in one batch.
    let mut volume = open_live_with_options(&grouped.0, options())?;
    split(&mut volume, LIMIT_BLOCKS, 0);
    write_payloads(&mut volume, 0..PAYLOADS)?;
    assert_eq!(volume.release_stats().grouped_releases, 1);
    let batches = observed(&mut volume);
    assert_eq!(batches.len(), 1, "{batches:?}");
    assert_eq!(block_counts(&batches[0]), [128, 128, 128, 124].repeat(4));
    assert_eq!(consecutive_blocks(&batches[0]), 4 * RECORD_BLOCKS);
    volume.close()?;

    // Serial: the I/O ledger forces one record at a time, and one request at a time.
    let ledger = TemporaryBacking::new()?;
    // SAFETY: the private ledger outlives all handles and has no external writers.
    let reader = unsafe { Reader::create(&ledger.0, 128 << 20)? };
    // SAFETY: same private ledger lifetime as above.
    let writer = unsafe { Writer::open(&ledger.0)? };
    let mut volume = open_live_with_accounting(&serial.0, options(), writer)?;
    split(&mut volume, LIMIT_BLOCKS, 0);
    let before = reader.snapshot()?;
    write_payloads(&mut volume, 0..PAYLOADS)?;
    let after = reader.snapshot()?;
    assert_eq!(volume.release_stats().grouped_releases, 0);
    let records = observed(&mut volume);
    assert_eq!(records.len(), 4, "{records:?}");
    for record in &records {
        assert_eq!(block_counts(record), [128, 128, 128, 124]);
        assert_eq!(consecutive_blocks(record), RECORD_BLOCKS);
    }
    // Sixteen requests, each through the ledger.
    assert_eq!(
        after.write_completed_operations - before.write_completed_operations,
        16
    );
    volume.close()?;

    let bytes = std::fs::read(&reference.0)?;
    assert!(
        bytes == std::fs::read(&grouped.0)?,
        "grouped backing differs"
    );
    assert!(bytes == std::fs::read(&serial.0)?, "serial backing differs");
    Ok(())
}

#[test]
fn chunk_boundaries_and_the_ring_bound_the_requests_of_a_group() -> io::Result<()> {
    let reference = fixture()?;
    let backing = copy(&reference)?;
    let mut volume = open_live_with_options(&reference.0, options())?;
    write_payloads(&mut volume, 0..PAYLOADS)?;
    volume.close()?;

    // 32-block requests (the floor) within 33-block chunks: a record needs about 31 requests,
    // so a batch of at most 64 holds two records.
    let mut volume = open_live_with_options(&backing.0, options())?;
    split(&mut volume, 32, 33);
    write_payloads(&mut volume, 0..PAYLOADS)?;
    let batches = observed(&mut volume);
    assert_eq!(batches.len(), 2, "two records per batch");
    for batch in &batches {
        assert!(batch.len() <= crate::accounted_io::READ_BATCH_BLOCKS);
        assert_eq!(consecutive_blocks(batch), 2 * RECORD_BLOCKS);
        for &(block, bytes) in batch {
            let last = block + bytes as u64 / BLOCK_SIZE as u64 - 1;
            assert!(last - block < 32, "{block}: {bytes} bytes");
            assert_eq!(
                block / 33,
                last / 33,
                "{block}: {bytes} bytes cross a chunk"
            );
        }
    }
    volume.close()?;
    assert!(std::fs::read(&reference.0)? == std::fs::read(&backing.0)?);
    Ok(())
}

/// A short request, whichever request of the group it is, fails every record of the group:
/// the volume latches and installs no record.
#[test]
fn a_short_request_latches_and_installs_no_record_of_the_group() -> io::Result<()> {
    // The first and the last request of the first record, a middle one, and the last one.
    for failed in [0, 3, 6, 15] {
        let backing = fixture()?;
        let mut volume = open_live_with_options(&backing.0, options())?;
        split(&mut volume, LIMIT_BLOCKS, 0);
        let lsn = volume.log.next_lsn;
        let head = volume.log.head(HeadId::User);
        volume.backing_io.fail_batch_write = Some(failed);
        assert!(write_payloads(&mut volume, 0..PAYLOADS).is_err());
        assert!(volume.failed);
        assert_eq!(observed(&mut volume)[0].len(), 16);
        assert_eq!(
            volume.log.next_lsn, lsn,
            "request {failed}: no record committed"
        );
        assert_eq!(volume.log.head(HeadId::User), head);
        assert_eq!(volume.release_stats().records, 0);
        assert_eq!(
            volume.mapping.cache.dirty_count(),
            0,
            "no mapping installed"
        );
        assert!(volume.close().is_err());
    }
    Ok(())
}

/// One at a time, a failed second request stops the record before its footer. After a crash,
/// recovery keeps the flushed record before it and nothing of the torn one, as for a torn single
/// write, and the volume takes new writes.
#[test]
fn a_record_torn_before_its_footer_recovers_the_flushed_prefix() -> io::Result<()> {
    let backing = fixture()?;
    let record = crate::MAXIMUM_PAYLOAD_BLOCKS as u32;
    let mut volume = open_live_with_options(&backing.0, options())?;
    split(&mut volume, LIMIT_BLOCKS, 0);
    write_payloads(&mut volume, 0..record)?;
    let flushed_lsn = volume.log.next_lsn;
    let hits = FaultPlan::install(
        &mut volume.backing_io,
        opcode::Writev::CODE,
        2,
        Action::Reject(libc::EIO),
    );
    assert!(write_payloads(&mut volume, record..2 * record).is_err());
    assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(observed(&mut volume).len(), 2, "one write per record");
    assert_eq!(
        volume.log.next_lsn, flushed_lsn,
        "the torn record is not committed"
    );
    drop(volume);

    let mut volume = open_live_with_options(&backing.0, options())?;
    let mut bytes = [0; BLOCK_SIZE];
    for index in 0..2 * record {
        volume.read_block(lba(index), &mut bytes)?;
        let expected = if index < record {
            payload(index)
        } else {
            [0; BLOCK_SIZE]
        };
        assert_eq!(bytes, expected, "payload {index}");
    }
    write_payloads(&mut volume, record..2 * record)?;
    volume.close()?;
    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))?;
    assert_eq!((report.errors, report.warnings), (0, 0), "{findings:?}");
    Ok(())
}

/// Requests of one record complete in any order. A crash can keep the footer and lose a payload
/// request, as a crash could keep part of one large write that the kernel split. Recovery
/// replays the record as before: the lost payloads fail their checksum on read, and the others
/// read back.
#[test]
fn a_record_that_lost_a_payload_request_recovers_as_a_torn_single_write() -> io::Result<()> {
    let backing = fixture()?;
    let mut volume = open_live_with_options(&backing.0, options())?;
    split(&mut volume, LIMIT_BLOCKS, 0);
    // A full buffer releases without a flush; dropping the volume is the crash.
    for index in 0..PAYLOADS {
        volume.write_block(lba(index), &payload(index))?;
    }
    let (lost_block, lost_bytes) = observed(&mut volume)[0][1];
    drop(volume);
    let raw = OpenOptions::new().write(true).open(&backing.0)?;
    raw.write_all_at(
        &vec![0; lost_bytes as usize],
        lost_block * BLOCK_SIZE as u64,
    )?;
    raw.sync_all()?;

    // The first record's payloads in LBA order; its second request held 128..256.
    let mut sorted: Vec<u32> = (0..PAYLOADS).collect();
    sorted.sort_by_key(|&index| lba(index));
    let mut volume = open_live_with_options(&backing.0, options())?;
    let mut bytes = [0; BLOCK_SIZE];
    for (position, &index) in sorted.iter().enumerate() {
        let read = volume.read_block(lba(index), &mut bytes);
        if (128..256).contains(&position) {
            let error = read.expect_err("a lost payload fails its checksum");
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            continue;
        }
        read?;
        assert_eq!(bytes, payload(index), "payload {index}");
    }
    Ok(())
}

/// A checkpoint writes its snapshots in batches of `METADATA_BATCH_BLOCKS` (1 MiB). Each batch
/// is written as in-limit requests, and the backing gets the same bytes.
#[test]
fn checkpoint_batches_are_written_as_in_limit_requests_and_the_same_bytes() -> io::Result<()> {
    // Two full snapshot batches and one more page.
    let pages = 2 * crate::format_v5::storage::METADATA_BATCH_BLOCKS as u32 + 1;
    let options = VolumeOpenOptions {
        write_buffer_bytes: u64::from(pages) * BLOCK_SIZE as u64,
        cache_budget_bytes: Some(
            crate::CacheSizing::for_capacity(pages as usize)
                .unwrap()
                .allocated_bytes as u64,
        ),
        ..VolumeOpenOptions::default()
    };
    let reference = TemporaryBacking::new()?;
    format_segments(&reference, pages * PAGE, 8, 2048)?;
    let backing = copy(&reference)?;
    for (path, limit) in [(&reference.0, None), (&backing.0, Some(LIMIT_BLOCKS))] {
        let mut volume = open_live_with_options(path, options)?;
        for page in 0..pages {
            volume.write_block(page * PAGE, &payload(page))?;
        }
        volume.flush()?;
        let Some(limit) = limit else {
            volume.close()?;
            continue;
        };
        split(&mut volume, limit, 0);
        volume
            .mapping
            .publish(&mut volume.backing_io, &volume.backing, &mut volume.log)?;
        let writes = observed(&mut volume);
        // Snapshot batches of 256, 256 and 1 blocks, then the index and the descriptor.
        let counts: Vec<Vec<u64>> = writes.iter().map(|write| block_counts(write)).collect();
        assert_eq!(counts[..3], [vec![128, 128], vec![128, 128], vec![1]]);
        assert!(
            counts
                .iter()
                .flatten()
                .all(|&blocks| blocks <= u64::from(limit))
        );
        volume.close()?;
    }
    assert!(std::fs::read(&reference.0)? == std::fs::read(&backing.0)?);
    Ok(())
}

/// The cleaner copies a victim's live payloads into records of up to 507 payloads. Such a
/// relocation record is written as in-limit requests, and the copies read back after reopen.
#[test]
fn relocation_records_are_written_as_in_limit_requests() -> io::Result<()> {
    let record = crate::MAXIMUM_PAYLOAD_BLOCKS as u32;
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, 4 * record, 12, 512)?;
    let options = VolumeOpenOptions {
        write_buffer_bytes: u64::from(record) * BLOCK_SIZE as u64,
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options)?;
    // Segment 0 holds the first record whole; the second record does not fit and seals it.
    write_payloads_at(&mut volume, 0..2 * record)?;
    assert_eq!(volume.log.segments.state(0), SegmentState::Sealed);
    split(&mut volume, LIMIT_BLOCKS, 0);
    // Bounded by the steps: segment 0 has two windows, and each step advances or waits for a
    // cleaner report.
    for _ in 0..32 {
        if volume.reclaim_stats().payloads_copied >= u64::from(record) {
            break;
        }
        if volume.maintain(SelectionMode::Pressure)? == MaintenanceStep::Waiting {
            assert!(volume.wait_for_cleaner(std::time::Duration::from_secs(20))?);
        }
    }
    assert!(volume.reclaim_stats().payloads_copied >= u64::from(record));
    let writes = observed(&mut volume);
    assert!(
        writes
            .iter()
            .any(|write| block_counts(write) == [128, 128, 128, 124]),
        "a full relocation record: {writes:?}"
    );
    assert!(
        writes
            .iter()
            .flatten()
            .all(|&(_, bytes)| bytes <= 128 * BLOCK_SIZE as i32)
    );
    volume.close()?;
    let mut volume = open_live_with_options(&backing.0, options)?;
    let mut bytes = [0; BLOCK_SIZE];
    for index in 0..2 * record {
        volume.read_block(index, &mut bytes)?;
        assert_eq!(bytes, payload(index), "LBA {index}");
    }
    volume.close()
}

/// Writes payload `index` at LBA `index` and flushes.
fn write_payloads_at(volume: &mut Volume, payloads: std::ops::Range<u32>) -> io::Result<()> {
    for index in payloads {
        volume.write_block(index, &payload(index))?;
    }
    volume.flush()
}
