use super::*;

/// Five tiny segments: two heads plus the three reserve segments, so exactly one
/// write-through record fits in the User head's segment.
fn one_write_volume(volume_blocks: u32) -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, volume_blocks, 5, TINY_SEGMENT_BLOCKS)?;
    Ok(backing)
}

fn small_volume(volume_blocks: u32) -> io::Result<TemporaryBacking> {
    let backing = TemporaryBacking::new()?;
    format_segments(&backing, volume_blocks, 12, TINY_SEGMENT_BLOCKS)?;
    Ok(backing)
}

#[test]
fn multiple_lbas_read_correctly_before_and_after_reopen() -> io::Result<()> {
    let backing = small_volume(2)?;
    let expected = [[0xa5; BLOCK_SIZE], [0x5a; BLOCK_SIZE]];
    let mut actual = [0; BLOCK_SIZE];
    let mut volume = open_live(&backing.0)?;
    for (lba, block) in expected.iter().enumerate() {
        volume.write_block(lba as u32, block)?;
    }
    for (lba, block) in expected.iter().enumerate() {
        volume.read_block(lba as u32, &mut actual)?;
        assert_eq!(&actual, block);
    }
    volume.close()?;

    let mut volume = open_live(&backing.0)?;
    for (lba, block) in expected.iter().enumerate() {
        volume.read_block(lba as u32, &mut actual)?;
        assert_eq!(&actual, block);
    }
    volume.close()
}

#[test]
fn repeated_overwrite_returns_only_latest_value() -> io::Result<()> {
    let backing = small_volume(1)?;
    let mut volume = open_live(&backing.0)?;

    let values = [[0xa5; BLOCK_SIZE], [0x5a; BLOCK_SIZE], [0xc3; BLOCK_SIZE]];
    for expected in values {
        volume.write_block(0, &expected)?;
        let mut actual = [0; BLOCK_SIZE];
        volume.read_block(0, &mut actual)?;
        assert_eq!(actual, expected);
    }
    volume.flush()?;
    volume.close()?;

    let mut volume = open_live(&backing.0)?;
    let mut actual = [0; BLOCK_SIZE];
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, values[2]);
    volume.close()
}

#[test]
fn overwriting_lba_with_zeroes_returns_zeroes_before_and_after_reopen() -> io::Result<()> {
    let backing = small_volume(1)?;
    let mut volume = open_live(&backing.0)?;
    volume.write_block(0, &[0xa5; BLOCK_SIZE])?;
    volume.write_block(0, &[0; BLOCK_SIZE])?;
    let mut actual = [0xa5; BLOCK_SIZE];
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, [0; BLOCK_SIZE]);
    volume.close()?;

    let mut volume = open_live(&backing.0)?;
    actual.fill(0xa5);
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, [0; BLOCK_SIZE]);
    volume.close()
}

#[test]
fn raw_footer_linkage_and_lsns_are_contiguous_inside_a_segment() -> io::Result<()> {
    let backing = small_volume(1)?;
    let mut volume = open_live(&backing.0)?;
    let initial_footer_block = user_position(&volume).boundary;
    assert_eq!(initial_footer_block, FIRST_DATA_BLOCK - 1);

    for byte in [0xa5, 0x5a, 0xc3] {
        volume.write_block(0, &[byte; BLOCK_SIZE])?;
    }

    let file = File::open(&backing.0)?;
    let mut previous_footer_block = initial_footer_block;
    for lsn in FORMAT_LSN + 1..=FORMAT_LSN + 3 {
        let footer_block = previous_footer_block + 2;
        let mut footer = [0; BLOCK_SIZE];
        file.read_exact_at(&mut footer, u64::from(footer_block) * BLOCK_SIZE as u64)?;
        assert_eq!(read_u64(&footer, 16), lsn);
        assert_eq!(read_u32(&footer, 24), previous_footer_block);
        assert_eq!(read_u32(&footer, 28), footer_block);
        previous_footer_block = footer_block;
    }
    Ok(())
}

#[test]
fn log_full_write_leaves_last_successful_value_readable_after_reopen() -> io::Result<()> {
    let backing = one_write_volume(1)?;
    let expected = [0xa5; BLOCK_SIZE];
    let mut volume = open_live(&backing.0)?;
    volume.write_block(0, &expected)?;
    let physical_blocks = mapping_arrays(&volume)?.0.clone();
    let checksums = mapping_arrays(&volume)?.1.clone();
    let file = File::open(&backing.0)?;
    let mut log_bytes = [0; 2 * BLOCK_SIZE];
    file.read_exact_at(
        &mut log_bytes,
        u64::from(FIRST_DATA_BLOCK) * BLOCK_SIZE as u64,
    )?;

    assert_eq!(
        volume
            .write_block(0, &[0x5a; BLOCK_SIZE])
            .unwrap_err()
            .raw_os_error(),
        Some(libc::ENOSPC)
    );

    // The rejected write changes no mapping and no payload; the pressure loop only published
    // a checkpoint before finding that every sealed segment is live.
    assert_eq!(mapping_arrays(&volume)?.0, physical_blocks);
    assert_eq!(mapping_arrays(&volume)?.1, checksums);
    assert!(!volume.failed);
    assert_eq!(volume.reclaim_stats().enospc_all_live, 1);
    assert_eq!(volume.reclaim_stats().payloads_copied, 0);
    assert_eq!(volume.space_usage()?.live_bytes, BLOCK_SIZE as u64);
    let mut unchanged_log_bytes = [0; 2 * BLOCK_SIZE];
    file.read_exact_at(
        &mut unchanged_log_bytes,
        u64::from(FIRST_DATA_BLOCK) * BLOCK_SIZE as u64,
    )?;
    assert_eq!(unchanged_log_bytes, log_bytes);

    let mut actual = [0; BLOCK_SIZE];
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, expected);
    volume.close()?;

    let mut volume = open_live(&backing.0)?;
    actual.fill(0);
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, expected);
    volume.close()
}

#[test]
fn out_of_range_write_leaves_mapping_and_cursors_unchanged() -> io::Result<()> {
    let backing = small_volume(1)?;
    let mut volume = open_live(&backing.0)?;

    let expected = [0xa5; BLOCK_SIZE];
    volume.write_block(0, &expected)?;
    volume.flush()?;
    let physical_blocks = mapping_arrays(&volume)?.0.clone();
    let checksums = mapping_arrays(&volume)?.1.clone();
    let cursors = (
        last_lsn(&volume),
        volume.log.checkpoint_lsn(),
        user_position(&volume),
        volume.log.active_slot,
        log_bytes_since_checkpoint(&volume),
        volume.failed,
    );

    let error = volume
        .write_block(volume.volume_blocks(), &[0x5a; BLOCK_SIZE])
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(mapping_arrays(&volume)?.0, physical_blocks);
    assert_eq!(mapping_arrays(&volume)?.1, checksums);
    assert_eq!(
        (
            last_lsn(&volume),
            volume.log.checkpoint_lsn(),
            user_position(&volume),
            volume.log.active_slot,
            log_bytes_since_checkpoint(&volume),
            volume.failed,
        ),
        cursors
    );
    let mut actual = [0; BLOCK_SIZE];
    volume.read_block(0, &mut actual)?;
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn write_block_appends_complete_raw_record_and_publishes_mapping() -> io::Result<()> {
    let backing = small_volume(2)?;
    let mut volume = open_live(&backing.0)?;

    let lba = 1_u32;
    let payload = [0xa5; BLOCK_SIZE];
    let previous_footer_block = user_position(&volume).boundary;
    let payload_block = previous_footer_block + 1;
    let footer_block = payload_block + 1;
    volume.write_block(lba, &payload)?;

    let mut record = [0; 2 * BLOCK_SIZE];
    File::open(&backing.0)?
        .read_exact_at(&mut record, u64::from(payload_block) * BLOCK_SIZE as u64)?;
    assert_eq!(&record[..BLOCK_SIZE], &payload);
    let footer = &mut record[BLOCK_SIZE..];
    assert_eq!(&footer[..4], FOOTER_MAGIC);
    assert_eq!(&footer[4..8], &[FORMAT_VERSION, RECORD_KIND_WRITE, 0, 0]);
    assert_eq!(read_u64(footer, 8), volume.log.volume_id);
    assert_eq!(read_u64(footer, 16), FORMAT_LSN + 1);
    assert_eq!(read_u32(footer, 24), previous_footer_block);
    assert_eq!(read_u32(footer, 28), footer_block);
    assert_eq!(read_u32(footer, FOOTER_LBA_OFFSET), lba);
    let mut checksum_input = [0; BLOCK_SIZE + 8];
    checksum_input[..4].copy_from_slice(&lba.to_le_bytes());
    checksum_input[4..8].copy_from_slice(&payload_block.to_le_bytes());
    checksum_input[8..].copy_from_slice(&payload);
    // The low 32 bits of the seeded XXH3-64 (ADR-12).
    let expected_payload_checksum = xxh3_64_with_seed(&checksum_input, volume.log.volume_id) as u32;
    assert_eq!(
        read_u32(footer, FOOTER_PAYLOAD_CHECKSUM_OFFSET),
        expected_payload_checksum
    );
    assert!(
        footer[FOOTER_LBA_OFFSET + 4..FOOTER_PAYLOAD_CHECKSUM_OFFSET]
            .iter()
            .all(|byte| *byte == 0)
    );
    assert!(
        footer[FOOTER_PAYLOAD_CHECKSUM_OFFSET + 4..FOOTER_CHECKSUM_OFFSET]
            .iter()
            .all(|byte| *byte == 0)
    );
    let stored_footer_checksum = read_u32(footer, FOOTER_CHECKSUM_OFFSET);
    assert_eq!(
        xxh3_64(&footer[..FOOTER_CHECKSUM_OFFSET]) as u32,
        stored_footer_checksum
    );

    assert_eq!(mapping_arrays(&volume)?.0, [0, payload_block]);
    assert_eq!(
        mapping_arrays(&volume)?.1,
        [
            crate::PayloadChecksum::ZERO,
            crate::PayloadChecksum(expected_payload_checksum)
        ]
    );
    assert_eq!(last_lsn(&volume), FORMAT_LSN + 1);
    assert_eq!(user_position(&volume).boundary, footer_block);
    assert_eq!(log_bytes_since_checkpoint(&volume), (2 * BLOCK_SIZE) as u64);
    assert_eq!(volume.space_usage()?.live_bytes, BLOCK_SIZE as u64);
    Ok(())
}

#[test]
fn failed_write_is_not_published() -> io::Result<()> {
    let backing = small_volume(1)?;
    let mut volume = open_live(&backing.0)?;
    volume.backing = backing.reopen()?;

    let initial = user_position(&volume);
    let error = volume.write_block(0, &[0xa5; BLOCK_SIZE]).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::EBADF));
    assert_eq!(mapping_arrays(&volume)?.0, [0]);
    assert_eq!(mapping_arrays(&volume)?.1, [crate::PayloadChecksum::ZERO]);
    assert_eq!(last_lsn(&volume), FORMAT_LSN);
    assert_eq!(user_position(&volume), initial);
    assert_eq!(log_bytes_since_checkpoint(&volume), 0);

    let mut block = [0x5a; BLOCK_SIZE];
    assert_eq!(
        volume.read_block(0, &mut block).unwrap_err().to_string(),
        "volume failed"
    );
    assert_eq!(block, [0x5a; BLOCK_SIZE]);
    assert_eq!(
        volume
            .write_block(0, &[0; BLOCK_SIZE])
            .unwrap_err()
            .to_string(),
        "volume failed"
    );
    assert_eq!(volume.flush().unwrap_err().to_string(), "volume failed");
    assert_eq!(volume.close().unwrap_err().to_string(), "volume failed");
    Ok(())
}

#[test]
fn public_operations_complete_v0_4_acceptance() -> io::Result<()> {
    let backing = small_volume(2)?;
    let volume_blocks = 2_u32;

    let mut expected = [0; BLOCK_SIZE];
    for (index, byte) in expected.iter_mut().enumerate() {
        *byte = index as u8;
    }
    {
        let mut volume = open_live(&backing.0)?;
        let mut actual = [0xa5; BLOCK_SIZE];
        volume.read_block(0, &mut actual)?;
        assert_eq!(actual, [0; BLOCK_SIZE]);
        assert_eq!(
            volume
                .read_block(volume_blocks, &mut actual)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );

        volume.write_block(1, &expected)?;
        volume.read_block(1, &mut actual)?;
        assert_eq!(actual, expected);
        volume.flush()?;
        volume.close()?;
    }
    {
        let mut volume = open_live(&backing.0)?;
        let mut actual = [0; BLOCK_SIZE];
        volume.read_block(1, &mut actual)?;
        assert_eq!(actual, expected);
        volume.close()?;
    }

    let file = OpenOptions::new().write(true).open(&backing.0)?;
    file.write_all_at(
        &[expected[0] ^ 0xff],
        u64::from(FIRST_DATA_BLOCK) * BLOCK_SIZE as u64,
    )?;
    file.sync_all()?;
    let mut volume = open_live(&backing.0)?;
    let mut actual = [0x5a; BLOCK_SIZE];
    assert_eq!(
        volume.read_block(1, &mut actual).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(actual, [0x5a; BLOCK_SIZE]);
    Ok(())
}
