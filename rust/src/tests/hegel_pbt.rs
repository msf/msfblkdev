//! Property tests of the direct tier (evaluation: wiki
//! `storage/references/hegel-rust-evaluation.md`). These generalise the hand-written
//! geometry, plan, round-trip, overwrite, inspection and accounting scenarios into
//! generated cases with shrinking: when a generated case fails, Hegel reports the
//! smallest failing inputs, and `HEGEL_SEED=<n>` replays any run deterministically.
//!
//! Wave 1 covers geometry validation, `plan_format` and the write/discard recovery
//! contract; wave 2 (tranche 1 of the conversion plan) adds overwrite/reopen cycles,
//! the view/check/space-usage agreement web, and accounting conservation; tranche 1.5
//! adds the failure and rejection contracts: ENOSPC atomicity, tail agreement and
//! replay after a dirty drop, out-of-range rejection, planned-vs-reserved agreement,
//! and cache-configuration structural bounds. The hand-written tests stay: they pin
//! exact error kinds, exact operation counts and boundary scales the properties
//! deliberately do not re-assert.
//!
//! Run with `cargo test --lib hegel_pbt`. `#[hegel::test]` bodies
//! return `()` — failures surface as panics, which Hegel shrinks. Case counts stay
//! modest so the lib suite keeps its deadline budgets.
use super::*;
use crate::io_accounting::{Reader, Snapshot, Writer};
use crate::{MaintenanceStep, RootStatus, SelectionMode};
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
        // Inline cleaner + the ManualClock below make the churn deterministic.
        cleaner: crate::CleanerMode::Inline,
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options).expect("open");
    for lba in 0..volume_blocks {
        volume
            .write_block(lba, &[(lba % 251) as u8; BLOCK_SIZE])
            .expect("initial write");
    }
    volume.flush().expect("flush");
    // A ManualClock keeps the churn's maintenance deterministic across seed replays.
    let clock = crate::clock::ManualClock::new(std::time::Instant::now());
    for version in 1..=rounds {
        for offset in 0..hot {
            let lba = offset * (volume_blocks / hot).max(1);
            volume
                .write_block(lba, &[(lba % 251) as u8 ^ version as u8; BLOCK_SIZE])
                .expect("hot overwrite");
        }
        volume.flush().expect("flush");
        volume
            .maintain_for(SelectionMode::Idle, Duration::from_millis(1), &clock)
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

/// ENOSPC atomicity over the hand-proven one-write geometry (five tiny segments hold
/// exactly one write-through record): the first rejected write must fail with ENOSPC,
/// change no mapping, latch nothing failed, and leave every successful value
/// readable live and after recovery. Generated: the volume size, the fill values and
/// the distinct-then-overwrite attempt pattern; the failure contract is asserted, not
/// the record count.
#[hegel::test(test_cases = 30)]
fn rejected_writes_never_publish_and_the_last_success_survives(tc: TestCase) {
    let volume_blocks = tc.draw(gs::integers::<u32>().min_value(1).max_value(8));
    let backing = TemporaryBacking::new().expect("temporary backing");
    format_segments(&backing, volume_blocks, 5, TINY_SEGMENT_BLOCKS).expect("format");
    let mut volume = open_live(&backing.0).expect("open");
    let mut successes: Vec<(u32, u8)> = Vec::new();
    let mut pre_attempt = mapping_arrays(&volume).expect("mapping snapshot");
    let mut enospc = false;
    // Distinct LBAs first (no garbage for reclaim to recycle), then overwrites.
    for attempt in 0..=volume_blocks + 2 {
        let lba = attempt.min(volume_blocks - 1);
        let fill = tc.draw(gs::integers::<u8>());
        match volume.write_block(lba, &[fill; BLOCK_SIZE]) {
            Ok(()) => {
                successes.push((lba, fill));
                pre_attempt = mapping_arrays(&volume).expect("mapping snapshot");
            }
            Err(error) => {
                assert_eq!(
                    error.raw_os_error(),
                    Some(libc::ENOSPC),
                    "attempt {attempt} on lba {lba}: {error}"
                );
                enospc = true;
                break;
            }
        }
    }
    assert!(
        enospc,
        "{volume_blocks} LBAs on the one-write geometry never filled"
    );
    assert!(
        !successes.is_empty(),
        "at least one write succeeded before the rejection"
    );
    assert!(
        !volume.failed,
        "a rejected write must not latch the volume failed"
    );
    assert_eq!(
        mapping_arrays(&volume).expect("mapping"),
        pre_attempt,
        "the rejected write changed the mapping"
    );
    let mut actual = [0u8; BLOCK_SIZE];
    for &(lba, fill) in &successes {
        volume.read_block(lba, &mut actual).expect("live read");
        assert_eq!(actual, [fill; BLOCK_SIZE], "successful LBA {lba}, live");
    }
    volume.close().expect("close");
    let mut reopened = open_live(&backing.0).expect("reopen");
    for &(lba, fill) in &successes {
        reopened
            .read_block(lba, &mut actual)
            .expect("recovered read");
        assert_eq!(
            actual, [fill; BLOCK_SIZE],
            "successful LBA {lba} after recovery"
        );
    }
    reopened.close().expect("close");
    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))
        .expect("offline check");
    assert!(findings.is_empty(), "checker findings: {findings:#?}");
    assert_eq!(report.errors, 0);
}

/// A dirty drop (flushed records, no close) leaves a tail the checker and the
/// read-only view must agree on; reopening replays every written LBA; a clean close
/// clears the tail. Generalises `check_validates_and_reports_the_tail_that_open_live_replays`
/// over generated geometries and subsets. Tail *existence* is asserted: the geometry
/// appends at most 8 write records plus one `LbaDiscard` record per page chunk, far
/// below the `MAXIMUM_RECORD_BLOCKS * BLOCK_SIZE` checkpoint threshold, and no other
/// path publishes a checkpoint before the drop, so the flushed records always follow
/// the last checkpoint.
#[hegel::test(test_cases = 20)]
fn dirty_drop_leaves_an_agreed_tail_that_replays_and_clears(tc: TestCase) {
    let segments = tc.draw(gs::integers::<u64>().min_value(12).max_value(16));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(48).max_value(64));
    let total = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value(64)
            .max_value((total / 2) as u32),
    );
    let written = tc.draw(gs::integers::<u32>().min_value(2).max_value(8));
    let block = BLOCK_SIZE as u64;
    let value = |lba: u32| [(lba % 251) as u8 ^ 0x5a; BLOCK_SIZE];

    let backing = TemporaryBacking::new().expect("temporary backing");
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");
    let options = VolumeOpenOptions {
        write_buffer_bytes: 8 * block,
        // The smallest interval publishes often, so roots move during the writes.
        checkpoint_after_bytes: crate::MAXIMUM_RECORD_BLOCKS * block,
        ..VolumeOpenOptions::default()
    };
    let mut volume = open_live_with_options(&backing.0, options).expect("open");
    for lba in 0..written {
        volume.write_block(lba, &value(lba)).expect("write");
    }
    volume.flush().expect("flush");
    let start = tc.draw(
        gs::integers::<u32>()
            .min_value(written)
            .max_value(volume_blocks - 1),
    );
    let count = tc.draw(
        gs::integers::<u32>()
            .min_value(1)
            .max_value(volume_blocks - start),
    );
    volume.discard_blocks(start, count).expect("discard");
    volume.flush().expect("flush");
    // Dropping without close leaves the flushed records after the checkpoint.
    drop(volume);

    let view = crate::open_readonly(&backing.0).expect("read-only view");
    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))
        .expect("offline check with a tail");
    assert!(
        findings.is_empty(),
        "checker findings with a tail: {findings:#?}"
    );
    assert_eq!((report.errors, report.warnings), (0, 0));
    assert!(
        report.has_tail(),
        "a dirty drop must leave a tail: the flushed records follow the last checkpoint"
    );
    assert_eq!(
        report.tail, view.tail,
        "checker and view disagree on the tail"
    );
    assert_eq!(
        report.has_tail(),
        view.tail.iter().any(|tail| tail.records > 0),
        "has_tail must mirror the view's tail records"
    );

    let mut reopened = open_live_with_options(&backing.0, options).expect("replay open");
    let mut actual = [0u8; BLOCK_SIZE];
    for lba in 0..written {
        reopened
            .read_block(lba, &mut actual)
            .expect("replayed read");
        assert_eq!(actual, value(lba), "LBA {lba} after tail replay");
    }
    reopened.close().expect("close after replay");

    let view = crate::open_readonly(&backing.0).expect("view after clean close");
    let mut findings = Vec::new();
    let report = crate::check(&backing.0, &mut |finding| findings.push(finding.clone()))
        .expect("offline check after close");
    assert!(
        findings.is_empty(),
        "checker findings after close: {findings:#?}"
    );
    assert!(!report.has_tail(), "a clean close clears the tail");
    assert!(
        view.tail.iter().all(|tail| tail.records == 0),
        "{:?}",
        view.tail
    );
}

/// An out-of-range write is rejected with `InvalidInput` and leaves every mapping,
/// checksum and cursor untouched — and the volume still serves valid writes.
/// Generalises `out_of_range_write_leaves_mapping_and_cursors_unchanged` over
/// generated geometries and rejection offsets.
#[hegel::test(test_cases = 40)]
fn out_of_range_writes_are_rejected_without_touching_any_state(tc: TestCase) {
    let segments = tc.draw(gs::integers::<u64>().min_value(8).max_value(12));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(8).max_value(16));
    let capacity = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value(1)
            .max_value(capacity as u32),
    );
    let beyond = tc.draw(gs::integers::<u32>().min_value(1).max_value(64));

    let backing = TemporaryBacking::new().expect("temporary backing");
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");
    let mut volume = open_live(&backing.0).expect("open");
    volume
        .write_block(0, &[0xa5; BLOCK_SIZE])
        .expect("valid write");
    volume.flush().expect("flush");
    let (physical, checksums) = mapping_arrays(&volume).expect("mapping snapshot");
    let cursors = (
        last_lsn(&volume),
        volume.log.checkpoint_lsn(),
        user_position(&volume),
        volume.log.active_slot,
        log_bytes_since_checkpoint(&volume),
        volume.failed,
    );

    let error = volume
        .write_block(volume.volume_blocks() + beyond, &[0x5a; BLOCK_SIZE])
        .expect_err("out-of-range write");
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{error}");
    let (physical_after, checksums_after) = mapping_arrays(&volume).expect("mapping");
    assert_eq!(
        physical_after, physical,
        "mapping moved on a rejected write"
    );
    assert_eq!(
        checksums_after, checksums,
        "checksums moved on a rejected write"
    );
    assert_eq!(
        (
            last_lsn(&volume),
            volume.log.checkpoint_lsn(),
            user_position(&volume),
            volume.log.active_slot,
            log_bytes_since_checkpoint(&volume),
            volume.failed,
        ),
        cursors,
        "cursors moved on a rejected write"
    );
    let mut actual = [0u8; BLOCK_SIZE];
    volume.read_block(0, &mut actual).expect("read");
    assert_eq!(actual, [0xa5; BLOCK_SIZE], "the valid write survived");
    volume
        .write_block(0, &[0x5a; BLOCK_SIZE])
        .expect("write after rejection");
    volume.read_block(0, &mut actual).expect("read");
    assert_eq!(actual, [0x5a; BLOCK_SIZE], "the volume is not poisoned");
    volume.close().expect("close");
}

/// The reserve the planner advertises is the reserve the engine actually holds: for
/// any generated (logical, raw) pair whose `plan_format` succeeds, `open_live` with
/// the default serve write buffer must reserve exactly `plan.reserve_segments` over
/// exactly `plan.segment_count` segments. Generalises
/// `planned_reserve_matches_what_open_live_reserves_with_default_serve_options` from
/// three fixed pairs to the generated space. Rejections belong to the plan-format
/// property, so unsuccessful plans are skipped here. `create_sized` is `set_len`, so
/// large raws stay sparse and cheap.
#[hegel::test(test_cases = 25)]
fn the_planned_reserve_is_what_open_live_actually_reserves(tc: TestCase) {
    const MIB: u64 = 1 << 20;
    let logical_mib = tc.draw(gs::integers::<u64>().min_value(8).max_value(4096));
    let raw_mib = tc.draw(
        gs::integers::<u64>()
            .min_value(logical_mib)
            .max_value(logical_mib * 2 + 64),
    );
    let Ok(plan) = crate::plan_format(logical_mib * MIB, raw_mib * MIB, 100) else {
        return;
    };
    let blocks_per_segment =
        u32::try_from(plan.segment_bytes / BLOCK_SIZE as u64).expect("segment blocks fit u32");
    let what = format!("logical {logical_mib} MiB on raw {raw_mib} MiB");

    let backing = TemporaryBacking::new().expect("temporary backing");
    backing.create_sized(raw_mib * MIB).expect("sized backing");
    format_with_options(
        &backing.0,
        logical_mib * MIB,
        FormatOptions { blocks_per_segment },
    )
    .expect("format");
    let options = VolumeOpenOptions {
        write_buffer_bytes: crate::DEFAULT_FORMAT_WRITE_BUFFER_BYTES,
        ..VolumeOpenOptions::default()
    };
    let usage = open_live_with_options(&backing.0, options)
        .expect("open")
        .space_usage()
        .expect("space usage");
    assert_eq!(
        usage.reserve_segments, plan.reserve_segments,
        "{what}: reserved {} segments, planned {}",
        usage.reserve_segments, plan.reserve_segments
    );
    assert_eq!(
        usage.segment_count, plan.segment_count,
        "{what}: opened with {} segments, planned {}",
        usage.segment_count, plan.segment_count
    );
}

/// Bytes per mapping-cache page: one [`MappingEntries`]. Pinned by
/// `mapping_cache::tests`; derived here so the property cannot drift from it.
const CACHE_PAGE_BYTES: u64 = std::mem::size_of::<crate::mapping_cache::MappingEntries>() as u64;

/// Cache configuration reports structural bounds for any generated volume size and
/// budget: the requested budget is echoed, capacity stays within one page per
/// volume page and within what the budget bought, allocation covers the capacity,
/// the cache page size is the named constant, and a fresh cache has no hit rate.
/// The exact hit/miss counts stay hand-written: they are fixed-scenario evidence.
#[hegel::test(test_cases = 30)]
fn cache_configuration_reports_structural_bounds(tc: TestCase) {
    let pages = tc.draw(gs::integers::<u32>().min_value(1).max_value(4));
    let volume_blocks =
        (pages - 1) * PAGE + tc.draw(gs::integers::<u32>().min_value(1).max_value(PAGE));
    let budget = match tc.draw(gs::integers::<u8>().min_value(0).max_value(3)) {
        0 => None,
        1 => Some(1),
        2 => Some(20_000),
        _ => Some(8096),
    };
    let segments = tc.draw(gs::integers::<u64>().min_value(8).max_value(12));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(8).max_value(16));

    let backing = TemporaryBacking::new().expect("temporary backing");
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");
    let mut volume = open_live_with_options(
        &backing.0,
        VolumeOpenOptions {
            cache_budget_bytes: budget,
            ..VolumeOpenOptions::default()
        },
    )
    .expect("open");
    let initial = volume.mapping_stats();
    match budget {
        Some(requested) => assert_eq!(
            initial.cache.sizing.requested_bytes, requested,
            "budget {requested} must be echoed"
        ),
        None => assert!(
            initial.cache.sizing.requested_bytes >= initial.cache.sizing.allocated_bytes as u64,
            "an unbudgeted cache asks for at least what it got: {initial:?}"
        ),
    }
    let capacity = u64::try_from(initial.cache.sizing.capacity).expect("capacity fits u64");
    assert!(
        capacity >= 1,
        "a cache always holds at least one page: {initial:?}"
    );
    assert!(
        capacity <= u64::from(volume_blocks).div_ceil(u64::from(PAGE)),
        "capacity {capacity} exceeds the volume's pages: {initial:?}"
    );
    if let Some(requested) = budget {
        assert!(
            capacity <= (requested / CACHE_PAGE_BYTES).max(1),
            "budget {requested} bought {capacity} pages: {initial:?}"
        );
    }
    assert!(
        initial.cache.sizing.allocated_bytes as u64 >= capacity * CACHE_PAGE_BYTES,
        "allocation {initial:?} does not cover capacity {capacity}"
    );
    // index_bytes is deliberately not asserted: the hand-written test pins its exact
    // layout, and the snapshot-pointer count scales with the volume's page count
    // (3 pages -> 17 bytes, 1 page -> 9), so no constant survives generation.
    assert_eq!(
        initial.cache.counters.foreground.hit_rate(),
        None,
        "a fresh cache has no hit rate"
    );
    let budget_report = volume.heap_budget();
    assert!(budget_report.allocated_bytes() <= budget_report.total_bytes);
    assert_eq!(budget_report.total_bytes, MINIMUM_HEAP_BYTES);
    let mut bytes = [0xff; BLOCK_SIZE];
    volume.read_block(0, &mut bytes).expect("read");
    assert_eq!(bytes, [0u8; BLOCK_SIZE], "an unwritten LBA reads zero");
    volume.close().expect("close");
}

/// A generated operation history — write, overwrite, zero-write, discard, flush, idle
/// and active maintenance, close/reopen — must agree with a simple in-memory model
/// (LBA -> last value; an absent or discarded LBA reads zero) over any generated
/// geometry. The history is sized from the live log capacity, so a typical case wraps
/// the log and runs cleaning rather than trailing the append pointer; the property
/// asserts it reached both, as the determinism gate does. A fixed cold-set preamble
/// (write every LBA, then overwrite the odd ones) keeps every segment about half dead
/// whatever the generator draws or shrinks to, so the final drain must select a victim
/// and relocate live data. Inline + ManualClock make every seed replay deterministic.
#[hegel::test(test_cases = 10)]
fn generated_history_wraps_the_log_and_matches_the_model(tc: TestCase) {
    // Sized like the hand-written reclaim fixture (12x64, ~20% live): enough segments
    // that reclaim always has a free target, and a modest volume so the live set stays
    // well under log capacity instead of crowding it into ENOSPC.
    let segments = tc.draw(gs::integers::<u64>().min_value(10).max_value(14));
    let blocks_per_segment = tc.draw(gs::integers::<u32>().min_value(48).max_value(64));
    let total = segments * u64::from(blocks_per_segment);
    let volume_blocks = tc.draw(
        gs::integers::<u32>()
            .min_value((total / 8).max(1) as u32)
            .max_value((total / 4).max(2) as u32),
    );

    let backing = TemporaryBacking::new().expect("temporary backing");
    format_segments(&backing, volume_blocks, segments, blocks_per_segment).expect("format");
    let options = VolumeOpenOptions {
        // A one-block write buffer releases after every write, so appends ~= writes and
        // repeated same-LBA writes cannot coalesce. A larger buffer coalesces them, and the
        // log would never append past capacity (the wrap assertion could never hold).
        write_buffer_bytes: BLOCK_SIZE as u64,
        checkpoint_after_bytes: crate::MAXIMUM_RECORD_BLOCKS * BLOCK_SIZE as u64,
        cleaner: crate::CleanerMode::Inline,
        ..VolumeOpenOptions::default()
    };
    let clock = crate::clock::ManualClock::new(std::time::Instant::now());
    let mut volume = open_live_with_options(&backing.0, options).expect("open");

    // LBA -> last written fill; an absent or discarded LBA reads zero.
    let mut model: std::collections::BTreeMap<u32, u8> = std::collections::BTreeMap::new();

    // Cold-set preamble: write every LBA, then overwrite every odd LBA once. Even LBAs
    // are cold (no generated op touches them), so every preamble segment is ~50% dead
    // whatever Hegel draws or shrinks to. The model includes the cold fills, so
    // verify_model also proves relocated cold blocks survive. This is the gate's
    // seal-then-overwrite step; it guarantees victim cleaning has work to do.
    for lba in 0..volume_blocks {
        volume
            .write_block(lba, &[lba as u8; BLOCK_SIZE])
            .expect("cold fill");
    }
    for lba in (1..volume_blocks).step_by(2) {
        volume
            .write_block(lba, &[(10_000 + lba) as u8; BLOCK_SIZE])
            .expect("cold overwrite");
    }
    for lba in 0..volume_blocks {
        model.insert(
            lba,
            if lba % 2 == 0 {
                lba as u8
            } else {
                (10_000 + lba) as u8
            },
        );
    }

    // The live log capacity drives the sizing. Appending more than capacity data blocks
    // forces the log to recycle at least one freed segment - the wrap signal asserted
    // below - and writes = cap + 64 leaves a margin over the preamble's contribution
    // (~0.19-0.375*cap appends) without tripling the case's cleaning work, which scales
    // with the dead data the appends create.
    let capacity_blocks =
        (volume.space_usage().expect("space").log_capacity_bytes / BLOCK_SIZE as u64) as u32;
    let writes = capacity_blocks + 64;

    // log_writes and reclaim_stats are "since open" and reset on every reopen, so the
    // wrap assertion accumulates across the whole generated history.
    let mut total_appended = 0u64;
    // freed_count is a per-open counter (the segment table rebuilds it from zero on every
    // reopen), so segments freed across the whole history accumulate here.
    let mut total_freed = 0u64;
    // victims_selected and payloads_copied are per-open too; accumulated the same way.
    let mut total_victims = 0u64;
    let mut total_copied = 0u64;
    // Reopen on a cadence (~4 per case), not on a per-operation roll: every reopen runs
    // a full offline check, so an open-ended rate would dominate the runtime.
    let reopen_every = (writes / 4).max(1);

    for index in 0..writes {
        // The append that wraps the log: write or overwrite one random odd LBA. Even
        // LBAs are the cold set; the generated loop never touches them, so every
        // preamble segment stays about half dead and reclaim must relocate live data.
        let k = tc.draw(
            gs::integers::<u32>()
                .min_value(0)
                .max_value(volume_blocks / 2 - 1),
        );
        let lba = 2 * k + 1;
        let fill = tc.draw(gs::integers::<u8>());
        volume.write_block(lba, &[fill; BLOCK_SIZE]).expect("write");
        model.insert(lba, fill);

        // Interleave the rest of the generated history. The opcode space is 0..19 so
        // each op fires on ~5% of appends: enough to exercise every path in-history,
        // rare enough that the per-call cleaning scans (the dominant cost) do not
        // dominate the case. The final drain still runs idle cleaning to completion.
        match tc.draw(gs::integers::<u8>().min_value(0).max_value(19)) {
            6 => volume.flush().expect("flush"),
            7 => {
                volume
                    .maintain_for(SelectionMode::Idle, Duration::from_millis(1), &clock)
                    .expect("idle maintain");
            }
            8 => {
                // One Active step, not maintain_for: Active never settles to Idle on a
                // full log, and ManualClock does not advance to expire a slice, so a
                // drain would spin. A single step exercises the path without the spin.
                volume
                    .maintain(SelectionMode::Active)
                    .expect("active maintain");
            }
            9 => {
                // discard and write-zeroes leave the same durable effect: the range
                // reads zero afterwards. The drawn span is a span of k (the odd-LBA
                // index) and each odd LBA is zeroed on its own: one contiguous range
                // starting at an odd LBA would also cover the even LBAs between, and
                // a zeroed cold set would remove the relocation work this property
                // exists to prove. The span is capped so the per-LBA calls stay
                // cheap even when Hegel draws large ranges.
                let span_max = (volume_blocks / 2).min(8);
                let count = tc.draw(gs::integers::<u32>().min_value(1).max_value(span_max));
                let start = tc.draw(
                    gs::integers::<u32>()
                        .min_value(0)
                        .max_value(volume_blocks / 2 - count),
                );
                let zero = tc.draw(gs::integers::<u8>()).is_multiple_of(2);
                for k in start..start + count {
                    let lba = 2 * k + 1;
                    if zero {
                        volume.discard_blocks(lba, 1).expect("discard");
                    } else {
                        volume.write_zeroes(lba, 1).expect("write_zeroes");
                    }
                    model.insert(lba, 0);
                }
            }
            _ => {}
        }

        // Periodic close/reopen: the persisted image must check clean (the checker needs
        // the volume closed) and the recovered reads must match the model.
        if index > 0 && index % reopen_every == 0 {
            total_appended += volume.log_writes().appended_blocks();
            let stats = volume.reclaim_stats();
            total_freed += stats.segments_freed_total;
            total_victims += stats.victims_selected;
            total_copied += stats.payloads_copied;
            volume.close().expect("close");
            check_clean(&backing.0);
            let mut reopened = open_live_with_options(&backing.0, options).expect("reopen");
            verify_model(&mut reopened, &model, volume_blocks);
            volume = reopened;
        }
    }

    // Drive idle cleaning to completion the way the determinism gate does. Under a
    // ManualClock a slice only ends on Idle or Waiting, and Waiting must wait for the
    // cleaner's events instead of moving on - a single maintain_for that lands on Waiting
    // leaves the cleaning merely scheduled, never applied. Bounded so a stuck cleaner
    // fails the case instead of hanging it.
    let mut steps = 0usize;
    loop {
        steps += 1;
        assert!(steps <= 4000, "idle cleaning never stopped");
        let step = volume
            .maintain_for(SelectionMode::Idle, Duration::from_secs(3600), &clock)
            .expect("idle maintain");
        match step {
            MaintenanceStep::Waiting => {
                if !volume
                    .wait_for_cleaner(Duration::from_secs(20))
                    .expect("wait for cleaner")
                {
                    break;
                }
            }
            MaintenanceStep::Idle => break,
            MaintenanceStep::Applied
            | MaintenanceStep::Scanning
            | MaintenanceStep::Published { .. } => {}
        }
    }
    volume.flush().expect("flush");

    // Fold the final instance's counters in, then assert the whole generated history
    // reached the wrap (log_writes resets on every reopen). Appending more than capacity
    // blocks means the log recycled at least one freed segment.
    total_appended += volume.log_writes().appended_blocks();
    assert!(
        total_appended > u64::from(capacity_blocks),
        "the log wrapped: {total_appended} appended vs capacity {capacity_blocks}"
    );
    // The cold-set preamble guarantees every preamble segment is ~50% dead whatever the
    // generated history draws, so the final idle drain must select a victim and relocate
    // live data. victims_selected and payloads_copied are per-open counters; the final
    // instance's share is folded in before asserting.
    let final_stats = volume.reclaim_stats();
    total_freed += final_stats.segments_freed_total;
    total_victims += final_stats.victims_selected;
    total_copied += final_stats.payloads_copied;
    assert!(total_freed > 0, "reclaim freed no segment over the history");
    assert!(
        total_victims > 0,
        "reclaim never selected a victim: the cold set was never relocated"
    );
    assert!(
        total_copied > 0,
        "reclaim selected victims but copied no payload: relocation moved no live data"
    );

    verify_model(&mut volume, &model, volume_blocks);
    volume.close().expect("final close");
    let mut reopened = open_live_with_options(&backing.0, options).expect("reopen");
    verify_model(&mut reopened, &model, volume_blocks);
    reopened.close().expect("final close");
    check_clean(&backing.0);
}

/// Every LBA must read back the model's last value (zero when absent or discarded).
fn verify_model(
    volume: &mut crate::Volume,
    model: &std::collections::BTreeMap<u32, u8>,
    volume_blocks: u32,
) {
    let mut bytes = [0u8; BLOCK_SIZE];
    for lba in 0..volume_blocks {
        volume.read_block(lba, &mut bytes).expect("model read");
        let expected = model.get(&lba).copied().unwrap_or(0);
        assert_eq!(
            bytes, [expected; BLOCK_SIZE],
            "LBA {lba} disagrees with the model"
        );
    }
}

/// The offline checker must find nothing on the persisted image.
fn check_clean(path: &std::path::Path) {
    let mut findings = Vec::new();
    crate::check(path, &mut |finding| findings.push(finding.clone())).expect("check");
    assert!(findings.is_empty(), "checker findings: {findings:#?}");
}
