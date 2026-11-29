use super::*;

#[test]
fn public_cache_configuration_reports_requested_and_effective_capacity() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    // Three mapping pages, the last holding one entry.
    let logical_blocks = 2 * PAGE + 1;
    format_segments(&backing, logical_blocks, 8, TINY_SEGMENT_BLOCKS)?;
    // Without an explicit budget the cache takes the remaining heap, capped at three pages.
    for (budget, capacity, hits, misses) in
        [(None, 3, 2, 3), (Some(1), 1, 1, 4), (Some(20_000), 3, 2, 3)]
    {
        let mut volume = open_live_with_options(
            &backing.0,
            VolumeOpenOptions {
                cache_budget_bytes: budget,
                ..VolumeOpenOptions::default()
            },
        )?;
        let initial = volume.mapping_stats();
        if let Some(budget) = budget {
            assert_eq!(initial.cache.sizing.requested_bytes, budget);
        } else {
            assert!(
                initial.cache.sizing.requested_bytes >= initial.cache.sizing.allocated_bytes as u64
            );
        }
        assert_eq!(initial.cache.sizing.capacity, capacity);
        // Three snapshot pointers, one direct-page pointer and one dirty flag.
        assert_eq!(initial.index_bytes, 3 * 4 + 4 + 1);
        assert!(initial.cache.sizing.allocated_bytes >= capacity * 4048);
        assert_eq!(initial.cache.counters.foreground.hit_rate(), None);
        let budget_report = volume.heap_budget();
        assert!(budget_report.allocated_bytes() <= budget_report.total_bytes);
        assert_eq!(budget_report.total_bytes, MINIMUM_HEAP_BYTES);
        let mut bytes = [0xff; BLOCK_SIZE];
        for lba in [0, 0, PAGE, 2 * PAGE, 0] {
            volume.read_block(lba, &mut bytes)?;
            assert_eq!(bytes, [0; BLOCK_SIZE]);
        }
        let stats = volume.mapping_stats();
        assert_eq!(stats.cache.counters.foreground.hits, hits);
        assert_eq!(stats.cache.counters.foreground.misses, misses);
        assert_eq!(
            stats.io.page_reads, 1,
            "the table page is the only metadata read"
        );
        assert_eq!(stats.io.page_writes, 0);
        assert_eq!(stats.pressure_checkpoints, 0);
        volume.close()?;
    }
    Ok(())
}

#[test]
fn xxh3_matches_persistent_format_vectors() {
    assert_eq!(xxh3_64(b""), 0x2d06_8005_38d3_94c2);
    assert_eq!(xxh3_64(&[0; BLOCK_SIZE]), 0x93d7_6fe1_48c6_89ba);

    let mut payload_input = [0xa5; BLOCK_SIZE + 8];
    payload_input[..4].copy_from_slice(&0x0102_0304_u32.to_le_bytes());
    payload_input[4..8].copy_from_slice(&0x0506_0708_u32.to_le_bytes());
    assert_eq!(
        xxh3_64_with_seed(&payload_input, 0x1122_3344_5566_7788),
        0x4681_58e2_0c4c_72c4
    );
}

#[test]
fn format_validates_geometry_boundaries() -> io::Result<()> {
    assert!(Layout::new(0, 100, 8).is_err());
    assert!(Layout::new(1, 2 + 3 * 8, 8).is_ok());
    assert!(Layout::new(1, 2 + 3 * 8 - 1, 8).is_err());
    assert!(Layout::new(1, MAX_BACKING_BLOCKS + 1, 8).is_err());
    assert!(Layout::new(1, 2 + 3 * 4, 3).is_err());

    let missing = TemporaryBacking::new()?;
    assert_eq!(
        format(&missing.0, 0).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(
        format(&missing.0, BLOCK_SIZE as u64 - 1)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(
        format(&missing.0, (MAX_VOLUME_BLOCKS + 1) * BLOCK_SIZE as u64)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidInput
    );
    assert!(!missing.0.exists());
    let too_small = TemporaryBacking::new()?;
    too_small.create_sized((2 + 2 * 8) * BLOCK_SIZE as u64)?;
    assert_eq!(
        format_with_options(
            &too_small.0,
            BLOCK_SIZE as u64,
            FormatOptions {
                blocks_per_segment: 8
            }
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::InvalidInput
    );
    // No automatically selected geometry fits on this tiny backing.
    assert_eq!(
        format(&too_small.0, BLOCK_SIZE as u64).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    let misaligned = TemporaryBacking::new()?;
    misaligned.create_sized((2 + 3 * 8) * BLOCK_SIZE as u64 - 1)?;
    assert_eq!(
        format_with_options(
            &misaligned.0,
            BLOCK_SIZE as u64,
            FormatOptions {
                blocks_per_segment: 8
            }
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::InvalidInput
    );
    Ok(())
}

#[test]
fn open_reconstructs_empty_volume_and_requires_matching_roots() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    let volume_blocks = 1025_u32;
    let layout = format_segments(&backing, volume_blocks, 3, 4)?;
    let backing_blocks = layout.backing_blocks;

    let file = OpenOptions::new().read(true).write(true).open(&backing.0)?;
    let mut descriptors = [0; 2 * BLOCK_SIZE];
    file.read_exact_at(&mut descriptors, 0)?;
    let volume_id = read_u64(&descriptors, 8);
    let blue_descriptor = descriptors[BLOCK_SIZE..].to_vec();

    let volume = open_live(&backing.0)?;
    assert_eq!(volume.log.volume_id, volume_id);
    assert_eq!(volume.volume_blocks(), volume_blocks);
    assert_eq!(volume.log.geometry.backing_blocks, backing_blocks);
    assert!(mapping_arrays(&volume)?.0.iter().all(|block| *block == 0));
    assert!(
        mapping_arrays(&volume)?
            .1
            .iter()
            .all(|checksum| *checksum == crate::PayloadChecksum::ZERO)
    );
    assert_eq!(last_lsn(&volume), FORMAT_LSN);
    assert_eq!(volume.log.checkpoint_lsn(), FORMAT_LSN);
    assert_eq!(user_position(&volume).boundary, 2);
    assert_eq!(volume.log.active_slot, CheckpointSlot::Green);
    assert_eq!(log_bytes_since_checkpoint(&volume), 0);
    drop(volume);

    let green = &mut descriptors[..BLOCK_SIZE];
    green[0] ^= 1;
    file.write_all_at(green, 0)?;
    let volume = open_live(&backing.0)?;
    assert_eq!(volume.log.active_slot, CheckpointSlot::Blue);
    assert_eq!(volume.log.root_lsn, [None, Some(FORMAT_LSN)]);
    drop(volume);

    green.copy_from_slice(&blue_descriptor);
    green[5] = CheckpointSlot::Green as u8;
    green[8] ^= 1;
    green[DESCRIPTOR_CHECKSUM_OFFSET..].fill(0);
    let checksum = xxh3_64(&green[..DESCRIPTOR_CHECKSUM_OFFSET]) as u32;
    green[DESCRIPTOR_CHECKSUM_OFFSET..].copy_from_slice(&checksum.to_le_bytes());
    file.write_all_at(green, 0)?;
    assert_eq!(
        open_live(&backing.0).err().unwrap().kind(),
        io::ErrorKind::InvalidData
    );

    Ok(())
}

#[test]
fn format_writes_valid_empty_checkpoint_roots() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    let volume_blocks = 1025_u32;
    let segments = 3_u64;
    let blocks_per_segment = 4_u32;
    backing.create_sized((2 + segments * u64::from(blocks_per_segment)) * BLOCK_SIZE as u64)?;
    let stale = vec![0xa5; (segments as usize * blocks_per_segment as usize) * BLOCK_SIZE];
    OpenOptions::new()
        .write(true)
        .open(&backing.0)?
        .write_all_at(&stale, 2 * BLOCK_SIZE as u64)?;
    format_with_options(
        &backing.0,
        u64::from(volume_blocks) * BLOCK_SIZE as u64,
        FormatOptions { blocks_per_segment },
    )?;
    let backing_blocks = 2 + segments * u64::from(blocks_per_segment);

    let file = File::open(&backing.0)?;
    let mut descriptors = [0; 2 * BLOCK_SIZE];
    file.read_exact_at(&mut descriptors, 0)?;
    let volume_id = read_u64(&descriptors, 8);

    for index in 0..2 {
        let descriptor = &descriptors[index * BLOCK_SIZE..(index + 1) * BLOCK_SIZE];
        assert_eq!(&descriptor[..4], CHECKPOINT_MAGIC);
        assert_eq!(descriptor[4], FORMAT_VERSION);
        assert_eq!(descriptor[5], index as u8);
        assert_eq!(&descriptor[6..8], &[0, 0]);
        assert_eq!(read_u64(descriptor, 8), volume_id);
        assert_eq!(read_u32(descriptor, 16), BLOCK_SIZE as u32);
        assert_eq!(read_u32(descriptor, 20), volume_blocks);
        assert_eq!(read_u64(descriptor, 24), backing_blocks);
        assert_eq!(read_u64(descriptor, 32), FORMAT_LSN);
        assert_eq!(read_u32(descriptor, 40), blocks_per_segment);
        assert_eq!(read_u32(descriptor, 44), 2);
        assert_eq!(read_u32(descriptor, 48), 0);
        assert!(descriptor[52..344].iter().all(|byte| *byte == 0));
        assert_eq!(read_u32(descriptor, 344), 1);
        assert_eq!(read_u32(descriptor, 348), 2);
        assert!(
            descriptor[352..DESCRIPTOR_CHECKSUM_OFFSET]
                .iter()
                .all(|byte| *byte == 0)
        );

        let expected_checksum = read_u32(descriptor, DESCRIPTOR_CHECKSUM_OFFSET);
        assert_eq!(
            xxh3_64(&descriptor[..DESCRIPTOR_CHECKSUM_OFFSET]) as u32,
            expected_checksum
        );
    }

    // Format writes only the table page; stale bytes stay until open sanitizes both heads.
    let mut table_page = [0; BLOCK_SIZE];
    file.read_exact_at(&mut table_page, 2 * BLOCK_SIZE as u64)?;
    assert_eq!(&table_page[..4], FOOTER_MAGIC);
    assert_eq!(table_page[5], 3);
    let mut untouched = [0; BLOCK_SIZE];
    file.read_exact_at(&mut untouched, 3 * BLOCK_SIZE as u64)?;
    assert_eq!(untouched, [0xa5; BLOCK_SIZE]);
    let volume = open_live(&backing.0)?;
    assert_eq!(volume.log.active_slot, CheckpointSlot::Green);
    drop(volume);
    let mut sanitized = vec![1; 2 * blocks_per_segment as usize * BLOCK_SIZE - BLOCK_SIZE];
    file.read_exact_at(&mut sanitized, 3 * BLOCK_SIZE as u64)?;
    assert!(sanitized.iter().all(|byte| *byte == 0));
    let mut free_segment = [0; BLOCK_SIZE];
    file.read_exact_at(
        &mut free_segment,
        (2 + 2 * u64::from(blocks_per_segment)) * BLOCK_SIZE as u64,
    )?;
    assert_eq!(free_segment, [0xa5; BLOCK_SIZE]);

    for descriptor in descriptors.as_chunks_mut::<BLOCK_SIZE>().0 {
        descriptor[6] = 1;
        descriptor[DESCRIPTOR_CHECKSUM_OFFSET..].fill(0);
        let checksum = xxh3_64(&descriptor[..DESCRIPTOR_CHECKSUM_OFFSET]) as u32;
        descriptor[DESCRIPTOR_CHECKSUM_OFFSET..].copy_from_slice(&checksum.to_le_bytes());
    }
    OpenOptions::new()
        .write(true)
        .open(&backing.0)?
        .write_all_at(&descriptors, 0)?;
    assert_eq!(
        open_live(&backing.0).err().unwrap().kind(),
        io::ErrorKind::InvalidData
    );
    Ok(())
}

#[test]
fn format_three_and_four_images_are_rejected_without_modification() -> io::Result<()> {
    for version in [3, 4] {
        reject_earlier_format_without_modification(version)?;
    }
    Ok(())
}

fn reject_earlier_format_without_modification(version: u8) -> io::Result<()> {
    // A captured format-3 descriptor pair from v1.2.3 (green slot, then blue), sealed with the
    // 64-bit full-block checksum that formats 3 and 4 use. The version byte alone must reject it.
    let backing = TemporaryBacking::new()?;
    backing.create_sized(64 * BLOCK_SIZE as u64)?;
    let file = OpenOptions::new().write(true).open(&backing.0)?;
    for slot in 0..2_u8 {
        let mut descriptor = [0; BLOCK_SIZE];
        descriptor[..4].copy_from_slice(b"VBLC");
        descriptor[4] = version;
        descriptor[5] = slot;
        descriptor[8..16].copy_from_slice(&19_u64.to_le_bytes());
        descriptor[16..20].copy_from_slice(&4096_u32.to_le_bytes());
        descriptor[20..24].copy_from_slice(&1_u32.to_le_bytes());
        descriptor[24..32].copy_from_slice(&64_u64.to_le_bytes());
        descriptor[40..44].copy_from_slice(&3_u32.to_le_bytes());
        descriptor[44..52].copy_from_slice(&xxh3_64(&[0; BLOCK_SIZE]).to_le_bytes());
        let checksum = xxh3_64(&descriptor);
        descriptor[BLOCK_SIZE - 8..].copy_from_slice(&checksum.to_le_bytes());
        file.write_all_at(&descriptor, u64::from(slot) * BLOCK_SIZE as u64)?;
    }
    file.sync_all()?;
    let before = std::fs::read(&backing.0)?;
    for _ in 0..2 {
        assert_eq!(
            open_live(&backing.0).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(std::fs::read(&backing.0)?, before);
    }
    Ok(())
}

#[test]
fn planned_reserve_matches_what_open_live_reserves_with_default_serve_options() -> io::Result<()> {
    const MIB: u64 = 1 << 20;
    for (logical, raw) in [
        (128 * MIB, 185 * MIB),
        (4096 * MIB, 6144 * MIB),
        (640 * MIB, 1024 * MIB),
    ] {
        let backing = TemporaryBacking::new()?;
        backing.create_sized(raw)?;
        let plan = crate::plan_format(logical, raw, 100)?;
        let blocks_per_segment =
            u32::try_from(plan.segment_bytes / BLOCK_SIZE as u64).expect("segment blocks fit u32");
        format_with_options(&backing.0, logical, FormatOptions { blocks_per_segment })?;
        let options = VolumeOpenOptions {
            write_buffer_bytes: crate::DEFAULT_FORMAT_WRITE_BUFFER_BYTES,
            ..VolumeOpenOptions::default()
        };
        let usage = open_live_with_options(&backing.0, options)?.space_usage()?;
        assert_eq!(
            usage.reserve_segments, plan.reserve_segments,
            "{logical} on {raw}"
        );
        assert_eq!(
            usage.segment_count, plan.segment_count,
            "{logical} on {raw}"
        );
    }
    Ok(())
}

/// The largest volume (2^32 - 1 blocks) on a small thin backing: the last LBAs, whose mapping
/// page ends past u32::MAX, write, discard and recover.
#[test]
fn largest_volume_writes_and_discards_its_last_lbas() -> io::Result<()> {
    let backing = TemporaryBacking::new()?;
    let layout = format_segments(&backing, u32::MAX, 16, 2048)?;
    assert_eq!(layout.page_count, 8_488_078);
    assert_eq!(layout.indirect_pages, 9);
    let options = VolumeOpenOptions {
        cache_budget_bytes: Some(
            crate::CacheSizing::for_capacity(4).unwrap().allocated_bytes as u64,
        ),
        ..VolumeOpenOptions::default()
    };
    let last = u32::MAX - 1;
    let mut volume = open_live_with_options(&backing.0, options)?;
    for lba in [0, last - PAGE, last - 1, last] {
        volume.write_block(lba, &[lba.to_le_bytes()[0] | 1; BLOCK_SIZE])?;
    }
    volume.flush()?;
    // From inside the second-to-last page through the very last LBA.
    volume.discard_blocks(last - PAGE, PAGE)?;
    volume.close()?;
    let mut reopened = open_live_with_options(&backing.0, options)?;
    let mut bytes = [0xff; BLOCK_SIZE];
    for (lba, expected) in [
        (0, 1),
        (last - PAGE, 0),
        (last - 1, 0),
        (last, last.to_le_bytes()[0] | 1),
    ] {
        reopened.read_block(lba, &mut bytes)?;
        assert_eq!(bytes, [expected; BLOCK_SIZE], "LBA {lba}");
    }
    reopened.close()?;
    // The offline check walks the last mapping page, whose LBA range ends at u32::MAX.
    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))?;
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(report.errors, 0);
    Ok(())
}
