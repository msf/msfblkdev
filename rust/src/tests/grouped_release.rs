//! Grouped releases: the records of a release that fits one segment are written together and
//! committed in LSN order, with the same result as one record at a time.
use super::*;
use crate::io_accounting::{Reader, Writer};

/// 1,500 mapping pages in eight 2,048-block segments: up to four full records fit segment 0.
const PAGES: u32 = 1500;
/// A buffer of four full records.
const BUFFER_BLOCKS: u64 = 4 * crate::MAXIMUM_PAYLOAD_BLOCKS as u64;

fn options() -> VolumeOpenOptions {
    VolumeOpenOptions {
        write_buffer_bytes: BUFFER_BLOCKS * BLOCK_SIZE as u64,
        ..VolumeOpenOptions::default()
    }
}

/// Distinct LBAs spread over the volume, one payload each, then one flush.
fn release(volume: &mut Volume, payloads: u32) -> io::Result<()> {
    for index in 0..payloads {
        let lba = (index * 7919) % (PAGES * 336);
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
    for payloads in [1, 338, 339, 676, 1013, 1352] {
        let grouped = TemporaryBacking::new()?;
        format_segments(&grouped, PAGES * 336, 8, 2048)?;
        let serial = TemporaryBacking::new()?;
        std::fs::copy(&grouped.0, &serial.0)?;
        let mut volume = open_live_with_options(&grouped.0, options())?;
        release(&mut volume, payloads)?;
        let records = volume.release_stats().records;
        volume.close()?;
        let ledger = TemporaryBacking::new()?;
        // SAFETY: the private ledger outlives all handles and has no external writers.
        let _reader = unsafe { Reader::create(&ledger.0, 128 << 20)? };
        // SAFETY: same private ledger lifetime as above.
        let writer = unsafe { Writer::open(&ledger.0)? };
        let mut volume = open_live_with_accounting(&serial.0, options(), writer)?;
        release(&mut volume, payloads)?;
        assert_eq!(volume.release_stats().records, records);
        volume.close()?;
        assert_eq!(
            records,
            u64::from(payloads.div_ceil(338)),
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
fn a_short_middle_write_latches_and_installs_no_record_of_the_group() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, PAGES * 336, 8, 2048)?;
    let mut volume = open_live_with_options(&backing.0, options())?;
    let lsn = volume.log.next_lsn;
    let head = volume.log.head(HeadId::User);
    volume.backing_io.fail_batch_write = Some(1);
    assert!(
        release(&mut volume, 1013).is_err(),
        "three records, the second short"
    );
    assert!(volume.failed);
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
    Ok(())
}
