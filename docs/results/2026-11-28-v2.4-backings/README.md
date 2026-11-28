# v2.4: which backing is fastest? (2026-11-28)

Open `report.html` for the tables and charts. Under each benchmark, "How the runs evolve" shows
throughput and write p99 over time for every run, dead and free space after each phase, and links
to every `blkctl` snapshot. This file records how the runs were made and what they show.

## What ran

- **Daemon:** `rust/target/profiling/block-storage-ublk`, built at 02:00 UTC from `c3ac866`, which is
  the v2.4 engine (`e786f99`) plus benchmark harness commits. It is a frame-pointer build (Cargo
  `profiling` profile), sha256 `e54fbe1e…`, and every run used it. The `commit` field in 25 run
  summaries reads `v2.5-0-g15cf817`. That is wrong: the harness records the worktree `HEAD` at the
  time of the run, and v2.5 was committed into the same worktree during the matrix. The binary did
  not change.
- **Matrix:** 3 backings × 3 benchmarks × 3 repeats = 27 runs. They ran one at a time, in shuffled
  order (seed 20261127), from 02:06 to 07:00 UTC. All 27 passed.
- **Backings:** each backing has exactly 9 GiB of raw space on one brd RAM disk
  (`tools/aged-sqlite/ram-lvm.sh`):
  - `raw-lv`: our daemon on the raw LV;
  - `xfs-lv`: our daemon on a file that fills XFS on the LV;
  - `ext4-lv`: our daemon on a file that fills ext4 (`-m 0`) on the LV.
- **Device:** 8 GiB logical. The client filesystem is XFS, mounted with `discard`.
- **Benchmarks:**
  - `sqlite-a`: go-ycsb workload A on SQLite 3.51.3 (WAL, `synchronous=FULL`), one client thread,
    4,000-byte records, 75% fill;
  - `rocksdb-a`: go-ycsb workload A on RocksDB 9.11.2 (synced writes), 50% fill;
  - `fio-uniform`: fio 4 KiB uniform random writes at queue depth 32, with an fsync every 256
    writes, on the raw device after a full fill.
- **Host:** Ryzen AI 9 HX 370. The daemon was on CPUs 2–3 and the client on CPUs 0–1, the Zen 5
  cores. The harness was on CPUs 4–11. CPU clock was fixed at 2.0 GHz (boost off). Run-to-run
  spread of throughput was 0.1–2.3%. `kptr_restrict=0`, so the profiles name kernel symbols.

## Definitions

- **Throughput:** operations per second (fio: 4 KiB writes per second). The value is the median of
  the 3 repeats. Each repeat uses its last two aging windows. The stop rule ends a run when the
  write amplification and throughput of two windows are within 5%, after at least 3 backing sizes of
  device writes.
- **Write latency p50, p99, p99.9:** per operation, in µs. For YCSB A the operation is `UPDATE` (one
  SQLite or RocksDB commit with fsync). For fio it is one write completion.
- **WA, write amplification:** bytes that our engine wrote to the backing, divided by bytes that the
  client wrote to the ublk device, in the same window. Backing writes come from the daemon's I/O
  ledger; device writes come from `/sys/block/ublkbN/stat`. WA includes relocation (cleaner)
  copies, record footers and mapping metadata. It doesn't include the host filesystem's own writes
  below a file backing. For a baseline without our daemon, WA is the thin pool's data-device writes
  divided by the thin LV's writes.
- **Daemon CPU per operation:** the daemon's user and system time in a window, divided by the
  operations in that window.

## Results (median of 3)

| Benchmark | Backing | ops/s | WA | Write p50 / p99 / p99.9 µs | Daemon CPU/op |
|---|---|---:|---:|---|---:|
| sqlite-a | **raw-lv** | **9,516** | 3.10 | 93 / 542 / 9,718 | 44 µs |
| | ext4-lv | 7,697 | 3.25 | 140 / 434 / 10,203 | 57 µs |
| | xfs-lv | 5,763 | 3.30 | 202 / 518 / 11,540 | 96 µs |
| rocksdb-a | **raw-lv** | **6,938** | 1.32 | 193 / 314 / 9,800 | 58 µs |
| | ext4-lv | 5,517 | 1.32 | 268 / 430 / 9,572 | 74 µs |
| | xfs-lv | 4,583 | 1.32 | 338 / 504 / 10,366 | 108 µs |
| fio-uniform | **raw-lv** | **35,927** | 10.9 | 82 / 815 / 148,898 | 37 µs |
| | ext4-lv | 21,982 | 16.1 | 81 / 2,851 / 248,512 | 55 µs |
| | xfs-lv | 12,559 | 19.8 | 81 / 3,686 / 444,596 | 86 µs |

`raw-lv` is the fastest backing for all three benchmarks.

## What limits each result

The evidence comes from `perf-report.out` and `observe/<phase>/summary.json` in each run directory.

1. **SQLite and RocksDB wait on round-trips, not on CPU.** On `raw-lv` the daemon's main thread is
   30% on-CPU and 70% blocked. A write takes 0.058 ms at `ublkb0` and 0.007 ms at the LV below it.
   With one client thread and an fsync per commit, the time for each round-trip through ublk sets
   the throughput.
2. **A scan of the mapping cache on every record release is 21% of daemon CPU on SQLite.** See
   [BUG-PERF-1](../../BUG-PERF-1-RELEASE-DIRTY-SCAN.md).
3. **File backings pay for XFS block allocation.** On `xfs-lv`, `xfs_rmapbt_*` and `xfs_alloc_*` run
   in the daemon's context, and the `iou-wrk` thread is 20% on-CPU (4% on `raw-lv`). The daemon
   punches holes in freed segments (`backing_discard=HolePunch`), so XFS allocates the blocks again
   when the segment is used again. This is inferred from the profile; it was not measured with hole
   punching off.
4. **fio's write amplification follows the spare space.** At 100% fill, 8 GiB of live data sits in
   9,216 MiB (`raw-lv`, 12.5% spare), 8,921 MiB (`ext4-lv`, 8.9%) or 8,819 MiB (`xfs-lv`, 7.7%). WA is
   10.9, 16.1 and 19.8. Cleaner work leads fio's profile: `xxh3` 14% and `MappingPageRecord::validate`
   5.6%.

## Evidence

The full evidence is on fw13 at
`evidence/aged-sqlite-matrix-1795831553508973672/`, which Git ignores (836 MB). It includes
`perf.data` for every run, the per-second latency series and the raw mpstat, pidstat and iostat
output. `tools/aged-sqlite/bundle.sh` made this directory from that evidence.
