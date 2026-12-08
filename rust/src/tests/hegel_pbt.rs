//! First-wave property tests of the direct tier (evaluation: wiki
//! `storage/references/hegel-rust-evaluation.md`). These generalise the hand-written
//! geometry, plan and round-trip scenarios of `format_geometry` into generated cases
//! with shrinking: when a generated case fails, Hegel reports the smallest failing
//! inputs, and `HEGEL_SEED=<n>` replays any run deterministically.
//!
//! Run with `cargo test --features lab --lib hegel_pbt`. `#[hegel::test]` bodies
//! return `()` — failures surface as panics, which Hegel shrinks. Case counts stay
//! modest so the lib suite keeps its deadline budgets.
use super::*;
use hegel::TestCase;
use hegel::generators as gs;

/// `Geometry::new` and the format path must agree on validity for any generated
/// geometry, and an accepted layout must carry the documented structure. The hand
/// written `format_validates_geometry_boundaries` samples five points; this samples
/// the boundary neighbourhoods around all three rejected dimensions.
#[hegel::test(test_cases = 60)]
fn geometry_validation_agrees_across_paths(tc: TestCase) {
    let volume_blocks = tc.draw(gs::integers::<u32>().min_value(0).max_value(512));
    let segments = tc.draw(gs::integers::<u64>().min_value(1).max_value(8));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(3).max_value(16));
    let backing_blocks = 2 + segments * u64::from(blocks_per_segment);

    let direct = Layout::new(volume_blocks, backing_blocks, blocks_per_segment);
    let backing = TemporaryBacking::new().expect("temporary backing");
    let backed = format_segments(&backing, volume_blocks, segments, blocks_per_segment);
    assert_eq!(
        direct.is_ok(),
        backed.is_ok(),
        "geometry volume={volume_blocks} backing={backing_blocks} segment={blocks_per_segment}: \
         the two validation paths disagree"
    );
    let Ok(layout) = direct else {
        return;
    };
    assert_eq!(layout.volume_blocks, volume_blocks);
    assert_eq!(layout.blocks_per_segment, blocks_per_segment);
    assert_eq!(layout.backing_blocks, backing_blocks);
    assert_eq!(
        u64::from(layout.page_count),
        u64::from(volume_blocks).div_ceil(u64::from(PAGE))
    );
    // The validation error promises at least three segments ("holds fewer than three").
    assert!(u64::from(layout.segment_count) >= 3);
    let volume = open_live(&backing.0).expect("opening a formatted volume");
    assert_eq!(volume.volume_blocks(), volume_blocks);
    drop(volume);
}

/// `plan_format`'s contract for any generated sizes and fill target: either
/// `InvalidInput`, or a plan whose segment size is one of the supported powers, whose
/// segment count clears the minimum, and whose advertised fill meets the target. A
/// lower-or-equal target is never harder to meet, and never picks a smaller segment,
/// because the selection walks sizes largest-first.
#[hegel::test(test_cases = 100)]
fn plan_format_contract_and_monotonic_fill(tc: TestCase) {
    const MIB: u64 = 1 << 20;
    let logical_mib = tc.draw(gs::integers::<u64>().min_value(1).max_value(16_384));
    let raw_mib = tc.draw(gs::integers::<u64>().min_value(1).max_value(16_384));
    let fill = tc.draw(gs::integers::<u8>().min_value(1).max_value(100));
    let what = format!("logical {logical_mib} MiB on raw {raw_mib} MiB");
    match crate::plan_format(logical_mib * MIB, raw_mib * MIB, fill) {
        Err(error) => assert_eq!(
            error.kind(),
            io::ErrorKind::InvalidInput,
            "{what}: rejection must be InvalidInput"
        ),
        Ok(plan) => {
            assert!(
                plan.segment_bytes.is_multiple_of(BLOCK_SIZE as u64),
                "{what}: segment bytes {} are not whole blocks",
                plan.segment_bytes
            );
            assert!(
                (8 * MIB..=64 * MIB).contains(&plan.segment_bytes),
                "{what}: segment size {} is not a supported size",
                plan.segment_bytes
            );
            assert!(
                plan.segment_count >= 3,
                "{what}: only {} segments",
                plan.segment_count
            );
            assert!(
                plan.expected_max_logical_fill >= fill,
                "{what}: plan advertises {}% against a {fill}% target",
                plan.expected_max_logical_fill
            );
            assert!(plan.expected_max_logical_fill <= 100, "{what}");
        }
    }
    let lower = tc.draw(gs::integers::<u8>().min_value(1).max_value(100));
    let (f1, f2) = (lower.min(fill), lower.max(fill));
    if let Ok(high) = crate::plan_format(logical_mib * MIB, raw_mib * MIB, f2) {
        let low =
            crate::plan_format(logical_mib * MIB, raw_mib * MIB, f1).unwrap_or_else(|error| {
                panic!("{what}: a {f1}% target is never harder than the met {f2}% one: {error}")
            });
        assert!(
            low.segment_bytes >= high.segment_bytes,
            "{what}: fill {f1}% picked {} bytes over fill {f2}%'s {} bytes",
            low.segment_bytes,
            high.segment_bytes
        );
    }
}

/// The engine's core contract over generated geometry: format, write a few generated
/// patterns, discard a generated range, close, reopen. Every surviving LBA reads back
/// its last written pattern, every discarded LBA reads zero, and the offline checker
/// finds nothing. The hand written `largest_volume_writes_and_discards_its_last_lbas`
/// is one point of this space at the u32 boundary.
#[hegel::test(test_cases = 40)]
fn format_write_discard_recover_roundtrip(tc: TestCase) {
    // Generous capacities keep the write count far below usable space even with the
    // default reserve; the point is the recovery contract, not ENOSPC behaviour.
    let segments = tc.draw(gs::integers::<u64>().min_value(4).max_value(8));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(32).max_value(64));
    let capacity = (segments * u64::from(blocks_per_segment)) as u32;
    let volume_blocks = tc.draw(gs::integers::<u32>().min_value(1).max_value(capacity));

    let backing = TemporaryBacking::new().expect("temporary backing");
    backing
        .create_sized((2 + segments * u64::from(blocks_per_segment)) * BLOCK_SIZE as u64)
        .expect("sized backing");
    format_with_options(
        &backing.0,
        u64::from(volume_blocks) * BLOCK_SIZE as u64,
        FormatOptions { blocks_per_segment },
    )
    .expect("format");

    let mut written = std::collections::BTreeMap::new();
    let mut volume = open_live(&backing.0).expect("open after format");
    let writes = tc.draw(gs::integers::<u32>().min_value(1).max_value(4));
    for _ in 0..writes {
        let lba = tc.draw(
            gs::integers::<u32>()
                .min_value(0)
                .max_value(volume_blocks - 1),
        );
        let fill = tc.draw(gs::integers::<u8>());
        volume.write_block(lba, &[fill; BLOCK_SIZE]).expect("write");
        written.insert(lba, fill);
    }
    volume.flush().expect("flush");
    let start = tc.draw(
        gs::integers::<u32>()
            .min_value(0)
            .max_value(volume_blocks - 1),
    );
    let count = tc.draw(
        gs::integers::<u32>()
            .min_value(1)
            .max_value(volume_blocks - start),
    );
    volume.discard_blocks(start, count).expect("discard");
    volume.close().expect("close");

    let mut reopened = open_live(&backing.0).expect("reopen after recovery");
    let mut bytes = [0xff; BLOCK_SIZE];
    for (lba, fill) in &written {
        reopened
            .read_block(*lba, &mut bytes)
            .expect("read after recovery");
        let expected = if start <= *lba && *lba < start + count {
            [0u8; BLOCK_SIZE]
        } else {
            [*fill; BLOCK_SIZE]
        };
        assert_eq!(bytes, expected, "LBA {lba} after recovery");
    }
    reopened.close().expect("close before check");

    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))
        .expect("offline check");
    assert!(findings.is_empty(), "checker findings: {findings:#?}");
    assert_eq!(report.errors, 0);
}
