//! Property tests of the direct tier (evaluation: wiki
//! `storage/references/hegel-rust-evaluation.md`). These generalise the hand-written
//! geometry, plan, round-trip, overwrite, inspection and accounting scenarios into
//! generated cases with shrinking: when a generated case fails, Hegel reports the
//! smallest failing inputs, and `HEGEL_SEED=<n>` replays any run deterministically.
//!
//! Wave 1 covers geometry validation, `plan_format` and the write/discard recovery
//! contract; wave 2 (tranche 1 of the conversion plan) adds overwrite/reopen cycles,
//! the view/check/space-usage agreement web, and accounting conservation. The
//! hand-written tests stay: they pin exact error kinds, exact operation counts and
//! boundary scales the properties deliberately do not re-assert.
//!
//! Run with `cargo test --features lab --lib hegel_pbt`. `#[hegel::test]` bodies
//! return `()` — failures surface as panics, which Hegel shrinks. Case counts stay
//! modest so the lib suite keeps its deadline budgets.
use super::*;
use crate::io_accounting::{Reader, Snapshot, Writer};
use crate::{RootStatus, SelectionMode};
use hegel::TestCase;
use hegel::generators as gs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

/// Overwrite and zero-write histories with interleaved close/reopen cycles: the last
/// writer always wins, live and after recovery, whether or not an explicit flush
/// preceded the close. Generalises `multiple_lbas_read_correctly_before_and_after_reopen`,
/// `repeated_overwrite_returns_only_latest_value` and
/// `overwriting_lba_with_zeroes_returns_zeroes_before_and_after_reopen` into one
/// generated history space. Geometries mirror `small_volume` (12 tiny segments),
/// which the hand-written tests prove absorbs far more records than this writes.
#[hegel::test(test_cases = 40)]
fn overwrite_and_reopen_cycles_preserve_last_writer_wins(tc: TestCase) {
    let segments = tc.draw(gs::integers::<u64>().min_value(8).max_value(12));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(16).max_value(24));
    let capacity = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value(1)
            .max_value(capacity as u32),
    );

    let backing = TemporaryBacking::new().expect("temporary backing");
    // format_segments creates and sizes the backing file itself.
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");

    let mut expected = std::collections::BTreeMap::new();
    let mut bytes = [0xff; BLOCK_SIZE];
    let rounds = tc.draw(gs::integers::<u32>().min_value(1).max_value(3));
    let mut volume = open_live(&backing.0).expect("open after format");
    for round in 0..rounds {
        let operations = tc.draw(gs::integers::<u32>().min_value(1).max_value(2));
        for _ in 0..operations {
            let lba = tc.draw(
                gs::integers::<u32>()
                    .min_value(0)
                    .max_value(volume_blocks - 1),
            );
            // One unconditional draw per operation keeps the generator sequence
            // stable under shrinking; even raws zero the block, odd raws fill it.
            let raw = tc.draw(gs::integers::<u8>());
            let fill = if raw.is_multiple_of(2) { 0 } else { raw };
            volume.write_block(lba, &[fill; BLOCK_SIZE]).expect("write");
            expected.insert(lba, fill);
        }
        // Live reads see the last writer immediately...
        for (lba, fill) in &expected {
            volume.read_block(*lba, &mut bytes).expect("live read");
            assert_eq!(bytes, [*fill; BLOCK_SIZE], "round {round}: LBA {lba} live");
        }
        // ...and a close persists the history with or without an explicit flush.
        if tc.draw(gs::integers::<u8>().min_value(0).max_value(1)) == 1 {
            volume.flush().expect("flush");
        }
        volume.close().expect("close");
        let mut reopened = open_live(&backing.0).expect("reopen");
        for (lba, fill) in &expected {
            reopened
                .read_block(*lba, &mut bytes)
                .expect("recovered read");
            assert_eq!(
                bytes, [*fill; BLOCK_SIZE],
                "round {round}: LBA {lba} recovered"
            );
        }
        volume = reopened;
    }
    volume.close().expect("final close");
}

/// A private accounting ledger removed after the property ends, even on panic.
struct LedgerGuard(PathBuf);

impl Drop for LedgerGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Asserts no accounting counter ever moves backwards between two snapshots.
fn assert_accounting_never_recedes(before: &Snapshot, after: &Snapshot, step: &str) {
    assert_eq!(
        after.write_limit_bytes, before.write_limit_bytes,
        "{step}: the write limit moved"
    );
    for (name, (before_value, after_value)) in [
        (
            "reserved",
            (before.write_reserved_bytes, after.write_reserved_bytes),
        ),
        (
            "completed writes",
            (before.write_completed_bytes, after.write_completed_bytes),
        ),
        (
            "completed reads",
            (before.read_completed_bytes, after.read_completed_bytes),
        ),
        (
            "read operations",
            (
                before.read_completed_operations,
                after.read_completed_operations,
            ),
        ),
        (
            "write operations",
            (
                before.write_completed_operations,
                after.write_completed_operations,
            ),
        ),
        (
            "flush operations",
            (
                before.flush_completed_operations,
                after.flush_completed_operations,
            ),
        ),
    ] {
        assert!(
            after_value >= before_value,
            "{step}: {name} receded {before_value} -> {after_value} ({before:?} -> {after:?})"
        );
    }
}

/// Accounting conservation over a generated clean lifecycle: counters never recede,
/// every write accounts at least its two-block record, and a clean lifecycle leaves
/// nothing reserved, pending or failed. The hand-written accounting tests pin exact
/// operation counts at one geometry; this generalises the conservation contract over
/// generated geometries and histories without re-asserting those exact counts.
#[hegel::test(test_cases = 30)]
fn accounting_never_recedes_over_a_generated_lifecycle(tc: TestCase) {
    let segments = tc.draw(gs::integers::<u64>().min_value(8).max_value(12));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(8).max_value(16));
    let capacity = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value(1)
            .max_value(capacity as u32),
    );
    let limit = 64 * 1024 * 1024;

    let backing = TemporaryBacking::new().expect("temporary backing");
    backing
        .create_sized((2 + capacity) * BLOCK_SIZE as u64)
        .expect("sized backing");
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ledger = std::env::temp_dir().join(format!(
        "block-storage-engine-hegel-accounting-{}-{nonce}",
        std::process::id()
    ));
    let _ledger = LedgerGuard(ledger.clone());
    // SAFETY: this property owns the private ledger and does not truncate or
    // externally mutate it while any handle is live.
    let reader = unsafe { Reader::create(&ledger, limit) }.expect("accounting ledger");
    let writer = || {
        // SAFETY: the ledger guard owns the file for this property's lifetime.
        unsafe { Writer::open(&ledger) }.expect("accounting writer")
    };

    // Explicit geometry with an accounted writer: `format_with_accounting` auto-plans
    // and needs an 8 MiB+ raw backing, the hand-written tiny fixtures do not.
    crate::format_v5::storage::format(
        &backing.0,
        u64::from(volume_blocks) * BLOCK_SIZE as u64,
        FormatOptions { blocks_per_segment },
        Some(writer()),
    )
    .expect("format with accounting");
    let after_format = reader.snapshot().expect("format snapshot");
    assert_eq!(
        after_format.write_reserved_bytes, after_format.write_completed_bytes,
        "format reserves exactly what it completes"
    );
    assert_eq!(after_format.errors, 0, "format accounting is clean");
    assert!(!after_format.completed_totals_incomplete);
    assert!(
        !after_format.budget_exhausted,
        "a 64 MiB limit cannot be exhausted by a tiny format"
    );

    // The tiny cache budget matches the hand-written tiny-geometry fixtures.
    let options = VolumeOpenOptions {
        cache_budget_bytes: Some(1),
        ..VolumeOpenOptions::default()
    };
    let mut volume =
        open_live_with_accounting(&backing.0, options, writer()).expect("open with accounting");
    let mut last = reader.snapshot().expect("open snapshot");
    assert_accounting_never_recedes(&after_format, &last, "open");

    let writes = tc.draw(gs::integers::<u32>().min_value(1).max_value(4));
    for write in 0..writes {
        let lba = tc.draw(
            gs::integers::<u32>()
                .min_value(0)
                .max_value(volume_blocks - 1),
        );
        let fill = tc.draw(gs::integers::<u8>());
        volume.write_block(lba, &[fill; BLOCK_SIZE]).expect("write");
        let written = reader.snapshot().expect("write snapshot");
        assert_accounting_never_recedes(&last, &written, "write");
        assert!(
            written.write_completed_bytes >= last.write_completed_bytes + 2 * BLOCK_SIZE as u64,
            "write {write} must account at least its two-block record: {last:?} -> {written:?}"
        );
        let mut bytes = [0u8; BLOCK_SIZE];
        volume.read_block(lba, &mut bytes).expect("read");
        assert_eq!(bytes, [fill; BLOCK_SIZE], "read-back after write {write}");
        let read = reader.snapshot().expect("read snapshot");
        assert_accounting_never_recedes(&written, &read, "read");
        last = read;
    }
    volume.flush().expect("flush");
    let after_flush = reader.snapshot().expect("flush snapshot");
    assert_accounting_never_recedes(&last, &after_flush, "flush");
    assert!(
        after_flush.flush_completed_operations > last.flush_completed_operations,
        "flush must be accounted: {last:?} -> {after_flush:?}"
    );
    volume.close().expect("close");
    let final_snapshot = reader.snapshot().expect("close snapshot");
    assert_accounting_never_recedes(&after_flush, &final_snapshot, "close");
    assert_eq!(
        final_snapshot.write_reserved_bytes, final_snapshot.write_completed_bytes,
        "a clean lifecycle leaves nothing reserved: {final_snapshot:?}"
    );
    assert_eq!(final_snapshot.pending_operations, 0);
    assert_eq!(final_snapshot.errors, 0);
    assert!(!final_snapshot.completed_totals_incomplete);
    assert!(!final_snapshot.budget_exhausted);
    assert!(
        final_snapshot.write_completed_bytes
            >= after_format.write_completed_bytes + u64::from(writes) * 2 * BLOCK_SIZE as u64,
        "the lifecycle must account every write record: {after_format:?} -> {final_snapshot:?}"
    );
}

/// The read-only view, the live space usage and the offline checker must agree over
/// generated churned images, and inspection must leave the image byte-identical.
/// Generalises `view_agrees_with_space_usage_after_a_clean_close` and
/// `info_and_check_leave_the_image_byte_identical`: generated geometries, generated
/// hot-LBA churn, the same agreement web and the same byte-identity guarantee. The
/// log-to-backing oversubscription stays at or below the hand-written
/// `churned_image` ratio, which the reclaim path is proven to absorb.
#[hegel::test(test_cases = 25)]
fn churned_images_agree_across_view_check_and_space_usage(tc: TestCase) {
    let segments = tc.draw(gs::integers::<u64>().min_value(12).max_value(16));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(48).max_value(64));
    let total = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value(64)
            .max_value((total / 2) as u32),
    );
    let hot = (volume_blocks / 4).clamp(1, 48);
    let rounds = tc.draw(gs::integers::<u32>().min_value(2).max_value(4));
    let block = BLOCK_SIZE as u64;

    let backing = TemporaryBacking::new().expect("temporary backing");
    // format_segments creates and sizes the backing file itself.
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");
    let options = VolumeOpenOptions {
        write_buffer_bytes: 8 * block,
        // The smallest interval publishes often, so roots move during the churn.
        checkpoint_after_bytes: crate::MAXIMUM_RECORD_BLOCKS * block,
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options).expect("open");
    for lba in 0..volume_blocks {
        volume
            .write_block(lba, &[(lba % 251) as u8; BLOCK_SIZE])
            .expect("initial write");
    }
    volume.flush().expect("flush");
    for version in 1..=rounds {
        for offset in 0..hot {
            let lba = offset * (volume_blocks / hot).max(1);
            volume
                .write_block(lba, &[(lba % 251) as u8 ^ version as u8; BLOCK_SIZE])
                .expect("hot overwrite");
        }
        volume.flush().expect("flush");
        volume
            .maintain_for(
                SelectionMode::Idle,
                Duration::from_millis(1),
                &crate::MonotonicClock,
            )
            .expect("idle maintenance");
    }
    volume.close().expect("clean close");

    let before = std::fs::read(&backing.0).expect("image bytes before inspection");
    let view = crate::open_readonly(&backing.0).expect("read-only view");
    for root in &view.roots {
        assert!(matches!(root, RootStatus::Valid { .. }), "{root:?}");
    }
    assert_eq!(view.restarts, 0);
    assert_eq!(
        view.mapped_blocks,
        u64::from(volume_blocks),
        "every written LBA stays mapped"
    );
    assert!(
        view.tail.iter().all(|tail| tail.records == 0),
        "a clean close leaves no tail: {:?}",
        view.tail
    );
    let totals = view.totals();
    assert_eq!(totals.live_blocks, view.mapped_blocks);
    assert_eq!(
        totals.used_blocks + totals.free_blocks,
        total,
        "segments are wholly used or free"
    );

    let usage = {
        let volume = open_live_with_options(&backing.0, options).expect("reopen for usage");
        let usage = volume.space_usage().expect("space usage");
        drop(volume);
        usage
    };
    assert_eq!(usage.live_bytes, view.mapped_blocks * block);
    assert_eq!(usage.log_used_bytes, totals.used_blocks * block);
    assert_eq!(usage.metadata_bytes, (totals.metadata_blocks + 2) * block);
    assert_eq!(usage.segment_count as usize, view.segments.len());
    assert_eq!(usage.free_segments, totals.free_segments);
    assert_eq!(usage.provisioned_bytes, view.provisioned_blocks * block);
    assert_eq!(usage.backing_bytes, view.backing.bytes);

    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))
        .expect("offline check");
    assert!(findings.is_empty(), "checker findings: {findings:#?}");
    assert_eq!((report.errors, report.warnings), (0, 0));
    assert!(
        report.segments_walked > 0 && report.payloads > 0,
        "{report:?}"
    );
    assert_eq!(report.mapped_blocks, u64::from(volume_blocks));
    assert!(!report.has_tail(), "a clean close leaves no tail");
    assert_eq!(
        std::fs::read(&backing.0).expect("image bytes after inspection"),
        before,
        "inspection changed the image"
    );
}
