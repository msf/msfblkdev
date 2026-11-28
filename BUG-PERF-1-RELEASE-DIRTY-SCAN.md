# BUG-PERF-1: every record release scans the whole mapping cache

Found on 2026-11-28 in the v2.4 benchmark matrix
([docs/results/2026-11-28-v2.4-backings](docs/results/2026-11-28-v2.4-backings/README.md)).

Fixed in v2.6. `5c6221a` counts the union as `dirty_count()` minus the buffer's touched pages that
are already dirty, one lookup per touched page. `d38201e` does the same for the discard path, the
other per-call scan that `21c00fd` left in place. Debug builds still compare both results with the
old scan. Measured with `write_path_bench`, 30,000 random 4 KiB writes with a flush after each:
1.37 times faster, user CPU from 166 ms to 79 ms.

## Symptom

With go-ycsb workload A on SQLite on the `raw-lv` backing, `Volume::release_records` has 21.25% of
the daemon's perf samples. It is the hottest function in the daemon
(`runs/raw-lv__sqlite-a__r1/perf-report.out`). On fio, where a release holds more payloads, the
cost is too small to show.

## Cause

`prepare_release` (`rust/src/format_v4/volume/write.rs`, called from `release_records`) counts the
dirty mapping pages that the write buffer does not touch:

```rust
let unrelated_dirty = self
    .mapping
    .cache
    .dirty_pages()
    .filter(|(page_id, _)| {
        self.write_buffer
            .lbas
            .binary_search_by(|lba| (lba / ENTRIES_PER_PAGE as u32).cmp(page_id))
            .is_err()
    })
    .count();
```

`dirty_pages()` (`rust/src/mapping_cache.rs`) walks every resident slot and tests `slot.dirty`.
On an 8 GiB device the cache has 6,242 slots, about 4 KiB apart, so each walk costs one cache miss
per slot. SQLite fsyncs every commit, and each fsync releases a record, so the walk runs once per
operation.

Verified:
- `perf annotate` of `release_records` puts its hottest instructions in a loop that advances by
  0xfc8 bytes (the slot size) and compares the byte at offset 0xfc4 with 1, which is
  `slot.dirty`.
- The source above.

Inferred: the loop in the annotation is the `dirty_pages()` walk, inlined into
`release_records` through `prepare_release`.

`21c00fd` ("Count dirty mapping pages instead of scanning the cache per write") fixed the same
pattern in `write_block`. Its message says that the scans that run once per release or discard
stay. With one fsync per operation, once per release is once per operation.

## Proposed fix

Compute the count from the counter the cache already keeps, at a cost proportional to the buffer
instead of the cache:

```text
unrelated_dirty = cache.dirty_count() - |{ distinct pages of the buffered LBAs that are dirty in the cache }|
```

The buffered LBAs are sorted, so their distinct pages come from one pass over the buffer. Each
needs one page-to-slot lookup. Find and fix the other per-release and per-discard
`dirty_pages()` filters in the same way.

## Check the fix

- A unit test: `unrelated_dirty` equals the old scan result for buffers that touch no dirty pages,
  some of them and all of them.
- Measure: `make bench-write-path REVS="<before> <after>"`, then the `raw-lv` SQLite runs of the
  aged matrix. Expected: `release_records` drops out of the top of the profile, and daemon CPU per
  operation goes down by up to about 20%. Throughput gains only as much as the daemon's CPU time
  is on the critical path; the thread is 70% blocked, so expect less.
