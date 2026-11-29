//! Grouped releases: the records of a release that fits one segment are written together and
//! committed in LSN order, with the same result as one record at a time.
use super::*;
use crate::io_accounting::{Reader, Writer};

/// 1,500 mapping pages in eight 4,096-block segments: up to eight full records fit segment 0.
const PAGES: u32 = 1500;
/// A buffer of four full records.
const BUFFER_BLOCKS: u64 = 4 * crate::MAXIMUM_PAYLOAD_BLOCKS as u64;
/// A buffer of six full records: more than one group of `RECORDS_IN_FLIGHT`.
const LARGE_BUFFER_BLOCKS: u64 = 6 * crate::MAXIMUM_PAYLOAD_BLOCKS as u64;

fn options() -> VolumeOpenOptions {
    options_for(BUFFER_BLOCKS)
}

fn options_for(buffer_blocks: u64) -> VolumeOpenOptions {
    VolumeOpenOptions {
        write_buffer_bytes: buffer_blocks * BLOCK_SIZE as u64,
        // The six-record buffer and its pages exceed the default heap share of a small volume.
        heap: HeapBudgetOptions {
            total_bytes: Some(64 << 20),
            ..HeapBudgetOptions::default()
        },
        ..VolumeOpenOptions::default()
    }
}

/// Distinct LBAs spread over the volume, one payload each, then one flush.
fn release(volume: &mut Volume, payloads: u32) -> io::Result<()> {
    for index in 0..payloads {
        let lba = (index * 7919) % (PAGES * PAGE);
        let mut block = [0; BLOCK_SIZE];
        block[..4].copy_from_slice(&index.to_le_bytes());
        volume.write_block(lba, &block)?;
    }
    volume.flush()
}

/// The I/O ledger forces one record at a time, so a ledger-attached copy of the same backing
/// is the serial reference.
#[test]
fn grouped_and_serial_releases_write_identical_backings() -> io::Result<()> {
    // Six full records are two groups, so the loop over groups runs twice.
    let full = RECORD_PAYLOADS;
    for payloads in [
        1,
        full,
        full + 1,
        2 * full,
        3 * full - 1,
        4 * full,
        6 * full,
    ] {
        let options = options_for(if payloads > 4 * full {
            LARGE_BUFFER_BLOCKS
        } else {
            BUFFER_BLOCKS
        });
        let grouped = TemporaryBacking::new()?;
        format_segments(&grouped, PAGES * PAGE, 8, 4096)?;
        let serial = TemporaryBacking::new()?;
        std::fs::copy(&grouped.0, &serial.0)?;
        let mut volume = open_live_with_options(&grouped.0, options)?;
        release(&mut volume, payloads)?;
        let stats = volume.release_stats();
        assert_eq!(
            stats.grouped_releases, 1,
            "{payloads} payloads: grouped path"
        );
        let records = stats.records;
        volume.close()?;
        let ledger = TemporaryBacking::new()?;
        // SAFETY: the private ledger outlives all handles and has no external writers.
        let _reader = unsafe { Reader::create(&ledger.0, 128 << 20)? };
        // SAFETY: same private ledger lifetime as above.
        let writer = unsafe { Writer::open(&ledger.0)? };
        let mut volume = open_live_with_accounting(&serial.0, options, writer)?;
        release(&mut volume, payloads)?;
        assert_eq!(volume.release_stats().records, records);
        assert_eq!(volume.release_stats().grouped_releases, 0, "serial path");
        volume.close()?;
        assert_eq!(
            records,
            u64::from(payloads.div_ceil(RECORD_PAYLOADS)),
            "{payloads} payloads"
        );
        assert!(
            std::fs::read(&grouped.0)? == std::fs::read(&serial.0)?,
            "{payloads} payloads: grouped and serial backings differ"
        );
    }
    Ok(())
}

#[test]
fn a_default_buffer_holds_two_full_records_and_releases_them_when_full() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, PAGES * PAGE, 8, 4096)?;
    let options = VolumeOpenOptions {
        write_buffer_bytes: crate::DEFAULT_FORMAT_WRITE_BUFFER_BYTES,
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options)?;
    // 4 MiB is 1,024 blocks; open rounds it down to two records of 507 payloads.
    let buffer_blocks = 2 * RECORD_PAYLOADS;
    assert_eq!(
        volume.heap_budget().write_buffer_bytes,
        u64::from(buffer_blocks) * BLOCK_SIZE as u64
    );
    for index in 0..buffer_blocks {
        volume.write_block(index * 7, &[1; BLOCK_SIZE])?;
        let full = index + 1 == buffer_blocks;
        let stats = volume.release_stats();
        assert_eq!(stats.records, if full { 2 } else { 0 }, "write {index}");
        assert_eq!(
            stats.payloads,
            if full { u64::from(buffer_blocks) } else { 0 }
        );
    }
    volume.close()
}

/// A short write of record `failed` among three latches the volume and installs no record of
/// the group, whichever record it is.
#[test]
fn a_short_write_latches_and_installs_no_record_of_the_group() -> io::Result<()> {
    for failed in [0, 1, 2] {
        let backing = TemporaryBacking::new()?;
        format_segments(&backing, PAGES * PAGE, 8, 4096)?;
        let mut volume = open_live_with_options(&backing.0, options())?;
        let lsn = volume.log.next_lsn;
        let head = volume.log.head(HeadId::User);
        volume.backing_io.fail_batch_write = Some(failed);
        assert!(
            release(&mut volume, 3 * RECORD_PAYLOADS - 1).is_err(),
            "three records, record {failed} short"
        );
        assert!(volume.failed);
        assert_eq!(volume.release_stats().grouped_releases, 1);
        assert_eq!(volume.log.next_lsn, lsn, "no record committed");
        assert_eq!(volume.log.head(HeadId::User), head);
        assert_eq!(volume.release_stats().records, 0);
        assert_eq!(
            volume.mapping.cache.dirty_count(),
            0,
            "no mapping installed"
        );
        assert!(volume.write_block(0, &[1; BLOCK_SIZE]).is_err());
        assert!(volume.close().is_err());
    }
    Ok(())
}
