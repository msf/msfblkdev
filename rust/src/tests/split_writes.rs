//! Split writes: a record larger than the backing's request limit is written as several
//! in-limit requests. It counts as written only when all of them complete.
use super::*;
use crate::accounted_io::WriteLimits;
use crate::io_accounting::{Reader, Writer};

/// 1,500 mapping pages in eight 2,048-block segments: four full records fit segment 0.
const PAGES: u32 = 1500;
/// Four full records: one group.
const PAYLOADS: u32 = 4 * crate::MAXIMUM_PAYLOAD_BLOCKS as u32;
/// This machine's NVMe limit, 512 KiB: a full record is requests of 128, 128 and 83 blocks.
const LIMIT_BLOCKS: u32 = 128;
const RECORD_BLOCKS: u64 = crate::MAXIMUM_RECORD_BLOCKS;

fn fixture() -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, PAGES * 336, 8, 2048)?;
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
    (index * 7919) % (PAGES * 336)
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

    // Grouped: the four records' twelve requests go in one batch.
    let mut volume = open_live_with_options(&grouped.0, options())?;
    split(&mut volume, LIMIT_BLOCKS, 0);
    write_payloads(&mut volume, 0..PAYLOADS)?;
    assert_eq!(volume.release_stats().grouped_releases, 1);
    let batches = observed(&mut volume);
    assert_eq!(batches.len(), 1, "{batches:?}");
    assert_eq!(block_counts(&batches[0]), [128, 128, 83].repeat(4));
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
        assert_eq!(block_counts(record), [128, 128, 83]);
        assert_eq!(consecutive_blocks(record), RECORD_BLOCKS);
    }
    // Twelve requests, each through the ledger.
    assert_eq!(
        after.write_completed_operations - before.write_completed_operations,
        12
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

    // 16-block requests within 17-block chunks: a record needs about 40 requests, so a batch
    // of at most 64 holds one record.
    let mut volume = open_live_with_options(&backing.0, options())?;
    split(&mut volume, 16, 17);
    write_payloads(&mut volume, 0..PAYLOADS)?;
    let batches = observed(&mut volume);
    assert_eq!(batches.len(), 4, "one record per batch");
    for batch in &batches {
        assert!(batch.len() <= crate::accounted_io::READ_BATCH_BLOCKS);
        assert_eq!(consecutive_blocks(batch), RECORD_BLOCKS);
        for &(block, bytes) in batch {
            let last = block + bytes as u64 / BLOCK_SIZE as u64 - 1;
            assert!(last - block < 16, "{block}: {bytes} bytes");
            assert_eq!(
                block / 17,
                last / 17,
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
    for failed in [0, 2, 4, 11] {
        let backing = fixture()?;
        let mut volume = open_live_with_options(&backing.0, options())?;
        split(&mut volume, LIMIT_BLOCKS, 0);
        let lsn = volume.log.next_lsn;
        let head = volume.log.head(HeadId::User);
        volume.backing_io.fail_batch_write = Some(failed);
        assert!(write_payloads(&mut volume, 0..PAYLOADS).is_err());
        assert!(volume.failed);
        assert_eq!(observed(&mut volume)[0].len(), 12);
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
