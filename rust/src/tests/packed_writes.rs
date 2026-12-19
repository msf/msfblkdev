use super::*;
use crate::format_v5::{
    heads::Head,
    tail::{Probe, probe_next},
};
use crate::io_accounting::{Reader, Writer};
use crate::mapping_cache::sizing::Sizing;

/// Eight 2048-block segments: 1,500 payloads fit in segment 0 and the clamp admits them.
fn fixture(pages: u32) -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, pages * PAGE, 8, 2048)?;
    Ok(backing)
}

#[test]
fn sorting_buffer_preserves_payload_locations_and_coalesced_values_without_allocating() {
    let mut buffer = WriteBackBuffer::with_capacity(4096);
    for lba in (0..4096).rev() {
        buffer.store(lba, &[lba as u8; BLOCK_SIZE]);
    }
    buffer.store(PAGE, &[99; BLOCK_SIZE]);
    let (_, allocations) = super::allocations::measure(|| buffer.sort_by_lba());
    assert_eq!(allocations, 0);
    assert!(buffer.lbas.windows(2).all(|pair| pair[0] < pair[1]));
    for lba in 0..4096 {
        let byte = if lba == PAGE { 99 } else { lba as u8 };
        assert_eq!(buffer.get(lba), Some(&[byte; BLOCK_SIZE]));
    }
    buffer.clear();
    assert!(buffer.store(7, &[42; BLOCK_SIZE]));
    assert_eq!(buffer.get(7), Some(&[42; BLOCK_SIZE]));
}

#[test]
fn removing_a_range_keeps_the_remaining_payloads_reachable_without_allocating() {
    let mut buffer = WriteBackBuffer::with_capacity(16);
    for lba in [5, 100, 6, 7, 200, 8] {
        buffer.store(lba, &[lba as u8; BLOCK_SIZE]);
    }
    let (removed, allocations) = super::allocations::measure(|| buffer.remove_range(6, 3));
    assert!(removed);
    assert_eq!(allocations, 0);
    assert_eq!(buffer.len(), 3);
    for lba in [5, 100, 200] {
        assert_eq!(buffer.get(lba), Some(&[lba as u8; BLOCK_SIZE]), "LBA {lba}");
    }
    for lba in [6, 7, 8] {
        assert_eq!(buffer.get(lba), None);
    }
    assert!(!buffer.remove_range(6, 3));
    assert_eq!(buffer.distinct_pages(), 1);
    assert!(buffer.store(6, &[1; BLOCK_SIZE]));
    assert_eq!(buffer.len(), 4);
}

#[test]
fn packed_buffers_cross_record_boundaries_with_one_log_flush() -> io::Result<()> {
    for payloads in [RECORD_PAYLOADS, RECORD_PAYLOADS + 1, 1024, 1500] {
        let backing = fixture(payloads)?;
        let ledger = TemporaryBacking::new()?;
        // SAFETY: the private ledger outlives its handles and is never externally modified.
        let reader = unsafe { Reader::create(&ledger.0, 128 << 20)? };
        // SAFETY: same private inode lifetime as the reader above.
        let writer = unsafe { Writer::open(&ledger.0)? };
        // Room for every payload: open rounds the buffer down to whole records. The larger
        // buffer needs a heap above the default 1% of this small volume.
        let buffer_blocks = u64::from(payloads + 1).next_multiple_of(MAXIMUM_PAYLOAD_BLOCKS as u64);
        let options = VolumeOpenOptions {
            write_buffer_bytes: buffer_blocks * BLOCK_SIZE as u64,
            heap: HeapBudgetOptions {
                total_bytes: Some(64 << 20),
                ..HeapBudgetOptions::default()
            },
            ..VolumeOpenOptions::default()
        };
        let mut volume = open_live_with_accounting(&backing.0, options, writer)?;
        let before = reader.snapshot()?;
        for page in (0..payloads).rev() {
            volume.write_block(page * PAGE, &[page as u8; BLOCK_SIZE])?;
        }
        volume.flush()?;
        let after = reader.snapshot()?;
        let records = u64::from(payloads).div_ceil(MAXIMUM_PAYLOAD_BLOCKS as u64);
        assert_eq!(
            after.write_completed_operations - before.write_completed_operations,
            records
        );
        assert_eq!(
            after.flush_completed_operations - before.flush_completed_operations,
            1
        );
        assert_eq!(
            after.write_completed_bytes - before.write_completed_bytes,
            (u64::from(payloads) + records) * BLOCK_SIZE as u64
        );
        assert_eq!(volume.release_stats().records, records);
        assert_eq!(volume.mapping_stats().pressure_checkpoints, 0);
        assert_eq!(volume.mapping_stats().cache.dirty_slots, payloads as usize);
        check_sorted_records(&volume, payloads)?;
        drop(volume);
        let mut reopened = open_live_with_options(&backing.0, options)?;
        let mut bytes = [0; BLOCK_SIZE];
        for page in 0..payloads {
            reopened.read_block(page * PAGE, &mut bytes)?;
            assert_eq!(bytes, [page as u8; BLOCK_SIZE]);
        }
        reopened.close()?;
    }
    Ok(())
}

/// Walks the User chain from the format-time position through the packed records.
fn check_sorted_records(volume: &Volume, payloads: u32) -> io::Result<()> {
    let geometry = volume.log.geometry;
    let mut head = Head::opened(HeadId::User, 0, geometry)?;
    head.next_block = FIRST_DATA_BLOCK;
    head.last_boundary = FIRST_DATA_BLOCK - 1;
    head.last_lsn = FORMAT_LSN;
    let mut io = BackingIo::new(None)?;
    let mut seen = 0;
    while seen < payloads {
        let Some(Probe::Data(record)) = probe_next(
            &mut io,
            &volume.backing,
            geometry,
            volume.log.volume_id,
            head,
            FORMAT_LSN + 1,
        )?
        else {
            panic!("no mapping snapshots inside a packed release");
        };
        let count = record.header.payload_count(geometry)? as u32;
        assert_eq!(count, (payloads - seen).min(MAXIMUM_PAYLOAD_BLOCKS as u32));
        for (index, lba) in record.lba_ids[..count as usize].iter().enumerate() {
            assert_eq!(*lba, (seen + index as u32) * PAGE);
        }
        seen += count;
        head.advance(record.header);
    }
    assert_eq!(head.position(), user_position(volume));
    Ok(())
}

#[test]
fn incompatible_cache_or_checkpoint_budget_is_rejected_before_recovery_writes() -> io::Result<()> {
    let backing = fixture(1024)?;
    let file = OpenOptions::new().write(true).open(&backing.0)?;
    // Open would sanitize this tail if configuration validation happened too late.
    file.write_all_at(&[0x5a; BLOCK_SIZE], 16 * BLOCK_SIZE as u64)?;
    let before = std::fs::read(&backing.0)?;
    // A 4 MiB buffer rounds down to two full records.
    let buffer_blocks = 2 * MAXIMUM_PAYLOAD_BLOCKS;
    let minimum = Sizing::for_capacity(buffer_blocks).unwrap().allocated_bytes as u64;
    for options in [
        VolumeOpenOptions {
            write_buffer_bytes: 4 << 20,
            cache_budget_bytes: Some(minimum - 1),
            ..VolumeOpenOptions::default()
        },
        VolumeOpenOptions {
            write_buffer_bytes: 4 << 20,
            checkpoint_after_bytes: crate::MAXIMUM_RECORD_BLOCKS * BLOCK_SIZE as u64,
            ..VolumeOpenOptions::default()
        },
        VolumeOpenOptions {
            write_buffer_bytes: 4 << 20,
            heap: HeapBudgetOptions {
                total_bytes: Some(6 << 20),
                ..HeapBudgetOptions::default()
            },
            ..VolumeOpenOptions::default()
        },
    ] {
        let error = open_live_with_options(&backing.0, options).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(std::fs::read(&backing.0)?, before);
    }
    let options = VolumeOpenOptions {
        write_buffer_bytes: 4 << 20,
        cache_budget_bytes: Some(minimum),
        ..VolumeOpenOptions::default()
    };
    let volume = open_live_with_options(&backing.0, options)?;
    assert_eq!(volume.mapping_stats().cache.sizing.capacity, buffer_blocks);
    assert!(volume.heap_budget().allocated_bytes() <= volume.heap_budget().total_bytes);
    volume.close()
}

#[test]
fn pressure_is_resolved_before_a_group_and_overlapping_dirty_pages_need_no_checkpoint()
-> io::Result<()> {
    let backing = fixture(4)?;
    let options = VolumeOpenOptions {
        write_buffer_bytes: 2 * BLOCK_SIZE as u64,
        cache_budget_bytes: Some(Sizing::for_capacity(2).unwrap().allocated_bytes as u64),
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options)?;
    for lba in [PAGE, 0, 0, PAGE] {
        volume.write_block(lba, &[1; BLOCK_SIZE])?;
    }
    assert_eq!(volume.mapping_stats().pressure_checkpoints, 0);
    volume.write_block(3 * PAGE, &[2; BLOCK_SIZE])?;
    volume.write_block(2 * PAGE, &[3; BLOCK_SIZE])?;
    assert_eq!(volume.mapping_stats().pressure_checkpoints, 1);
    assert_eq!(volume.release_stats().records, 3);
    volume.flush()?;
    drop(volume);
    let mut reopened = open_live_with_options(&backing.0, options)?;
    for (lba, byte) in [(0, 1), (PAGE, 1), (2 * PAGE, 3), (3 * PAGE, 2)] {
        let mut bytes = [0; BLOCK_SIZE];
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, [byte; BLOCK_SIZE]);
    }
    reopened.close()
}

#[test]
fn packed_record_recovers_all_mappings_after_a_partial_in_memory_update() -> io::Result<()> {
    let options = VolumeOpenOptions {
        write_buffer_bytes: 1024 * BLOCK_SIZE as u64,
        ..VolumeOpenOptions::default()
    };
    if let Some(path) = std::env::var_os(CRASH_TEST_BACKING) {
        let mut volume = open_live_with_options(PathBuf::from(path), options)?;
        write_seven_hundred_pages(&mut volume)?;
        return Err(io::Error::other("packed release failpoint did not pause"));
    }
    let boundaries = [
        RECORD_WRITE_COMPLETE_FAILPOINT,
        MAPPING_PUBLISHED_FAILPOINT,
        LOG_FSYNC_COMPLETE_FAILPOINT,
    ];
    let plan = configured_crash_test_plan(boundaries.len() as u64)?;
    for boundary in plan
        .boundary_indices
        .iter()
        .map(|&index| boundaries[index as usize])
    {
        for _ in 0..plan.repetitions {
            let backing = fixture(700)?;
            sigkill_child_at_handshake(
                "tests::packed_writes::packed_record_recovers_all_mappings_after_a_partial_in_memory_update",
                &backing.0,
                boundary,
                Some(boundary),
            )?;
            let mut reopened = open_live_with_options(&backing.0, options)?;
            // The release fits one segment, so its two records are submitted together and
            // all complete before the first record is committed: each boundary falls after
            // every record write, and replay recovers all 700 pages.
            for page in 0..700 {
                let mut bytes = [0; BLOCK_SIZE];
                reopened.read_block(page * PAGE, &mut bytes)?;
                let byte = (page % 251 + 1) as u8;
                assert_eq!(bytes, [byte; BLOCK_SIZE], "{boundary}, page {page}");
            }
            reopened.close()?;
        }
    }
    Ok(())
}

#[test]
fn preflight_checkpoint_crashes_preserve_the_previous_complete_group() -> io::Result<()> {
    let options = VolumeOpenOptions {
        write_buffer_bytes: 2 * BLOCK_SIZE as u64,
        cache_budget_bytes: Some(Sizing::for_capacity(2).unwrap().allocated_bytes as u64),
        ..VolumeOpenOptions::default()
    };
    if let Some(path) = std::env::var_os(CRASH_TEST_BACKING) {
        let mut volume = open_live_with_options(PathBuf::from(path), options)?;
        volume.write_block(2 * PAGE, &[2; BLOCK_SIZE])?;
        volume.write_block(3 * PAGE, &[3; BLOCK_SIZE])?;
        return Err(io::Error::other(
            "pressure checkpoint failpoint did not pause",
        ));
    }
    let boundaries = [
        "mapping-page-write-before-0",
        "mapping-page-write-complete-0",
        "direct-page-write-complete-0",
        "checkpoint-records-fsync-complete",
        DESCRIPTOR_WRITE_COMPLETE_FAILPOINT,
        DESCRIPTOR_FSYNC_COMPLETE_FAILPOINT,
    ];
    let plan = configured_crash_test_plan(boundaries.len() as u64)?;
    for boundary in plan
        .boundary_indices
        .iter()
        .map(|&index| boundaries[index as usize])
    {
        for _ in 0..plan.repetitions {
            let backing = fixture(4)?;
            let mut volume = open_live_with_options(&backing.0, options)?;
            for lba in [0, PAGE] {
                volume.write_block(lba, &[1; BLOCK_SIZE])?;
            }
            volume.flush()?;
            drop(volume);
            sigkill_child_at_handshake(
                "tests::packed_writes::preflight_checkpoint_crashes_preserve_the_previous_complete_group",
                &backing.0,
                boundary,
                Some(boundary),
            )?;
            let mut reopened = open_live_with_options(&backing.0, options)?;
            for lba in [0, PAGE, 2 * PAGE, 3 * PAGE] {
                let mut bytes = [0; BLOCK_SIZE];
                reopened.read_block(lba, &mut bytes)?;
                assert_eq!(bytes, [u8::from(lba < 2 * PAGE); BLOCK_SIZE]);
            }
            reopened.close()?;
        }
    }
    Ok(())
}

/// The 700 one-page payloads both crash tests write, in reverse page order.
fn write_seven_hundred_pages(volume: &mut Volume) -> io::Result<()> {
    for page in (0..700).rev() {
        volume.write_block(page * PAGE, &[(page % 251 + 1) as u8; BLOCK_SIZE])?;
    }
    volume.flush()
}

/// A release that does not fit the open segment takes the serial path: it writes and commits
/// one record at a time. A crash after the first record's write, or inside its mapping update,
/// recovers that record's 507 pages and nothing of the records not yet written. After the log
/// fsync every page survives. 512-block segments make the 700-payload release cross a link;
/// 32 of them leave room for the reserve.
#[test]
fn serial_release_recovers_only_completed_records_after_a_crash() -> io::Result<()> {
    let options = VolumeOpenOptions {
        write_buffer_bytes: 1024 * BLOCK_SIZE as u64,
        ..VolumeOpenOptions::default()
    };
    if let Some(path) = std::env::var_os(CRASH_TEST_BACKING) {
        let mut volume = open_live_with_options(PathBuf::from(path), options)?;
        write_seven_hundred_pages(&mut volume)?;
        return Err(io::Error::other("serial release failpoint did not pause"));
    }
    let serial_fixture = || -> io::Result<TemporaryBacking> {
        let backing = TemporaryBacking::new()?;
        format_segments(&backing, 700 * PAGE, 32, 512)?;
        Ok(backing)
    };
    // The same release without a crash: serial, with a full first record.
    let reference = serial_fixture()?;
    let mut volume = open_live_with_options(&reference.0, options)?;
    write_seven_hundred_pages(&mut volume)?;
    let stats = volume.release_stats();
    assert_eq!(stats.grouped_releases, 0, "the release crosses a segment");
    assert!(stats.records >= 3, "{stats:?}");
    volume.close()?;
    let boundaries = [
        RECORD_WRITE_COMPLETE_FAILPOINT,
        MAPPING_PUBLISHED_FAILPOINT,
        LOG_FSYNC_COMPLETE_FAILPOINT,
    ];
    let plan = configured_crash_test_plan(boundaries.len() as u64)?;
    for boundary in plan
        .boundary_indices
        .iter()
        .map(|&index| boundaries[index as usize])
    {
        for _ in 0..plan.repetitions {
            let backing = serial_fixture()?;
            sigkill_child_at_handshake(
                "tests::packed_writes::serial_release_recovers_only_completed_records_after_a_crash",
                &backing.0,
                boundary,
                Some(boundary),
            )?;
            let mut reopened = open_live_with_options(&backing.0, options)?;
            for page in 0..700 {
                let mut bytes = [0; BLOCK_SIZE];
                reopened.read_block(page * PAGE, &mut bytes)?;
                let byte = if boundary == LOG_FSYNC_COMPLETE_FAILPOINT || page < RECORD_PAYLOADS {
                    (page % 251 + 1) as u8
                } else {
                    0
                };
                assert_eq!(bytes, [byte; BLOCK_SIZE], "{boundary}, page {page}");
            }
            reopened.close()?;
        }
    }
    Ok(())
}
