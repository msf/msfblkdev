# Backings and versions: v2.4 against v2.8

Open `report.html` for the tables, the charts, the time plots of every run and the exact commands.
This file records how the runs were made and what they show.

All 26 runs of this comparison passed (2026-11-29, 00:29-14:05 UTC). [Test setup](#test-setup)
at the end explains the RAM disk under every stack.

## 2026-11-29: v2.4 against v2.8

### What ran

- **v2.4 (vA):** `block-storage-ublk` built from `c3ac866`. That commit is the v2.4 engine plus
  harness commits; its daemon code is the same as the `v2.4` tag. sha256 `fa5e0402b066a74a…`.
- **v2.8 (vB):** `msfblkd` built from the `v2.8` tag (`717ccf5`). sha256 `89dc04b2742a8963…`.
- **Build:** both use the Cargo `profiling` profile with frame pointers, and every run records a perf
  profile. The binaries were copied into the evidence directory before the runs. `matrix.json`
  records each hash and commit, and the report header shows them.
- **Method:** one run per cell. A run ages for at least 15 minutes (`--min-minutes 15`) and
  at least 3 backing sizes of device writes. Then it stops when two consecutive windows agree
  within 5% on throughput and WA. The measures come from the last 2 windows. For one run, the
  range in a cell is the spread of those 2 windows. The 2026-11-28 method was 3 short repeats.
- **Host:** CPUs 0-3 and their SMT siblings 12-15 had a fixed clock of 2.0 GHz (scaling minimum =
  maximum), and boost was off. The queue checked this before each matrix. The 2026-11-28 runs
  did not pin the clock.
- **Benchmarks:** the client filesystem is XFS on the 8 GiB device.
  - `sqlite-a`, `rocksdb-a`: YCSB A, 50% reads and 50% updates, uniform keys.
  - `sqlite-a-zipf`, `rocksdb-a-zipf`: YCSB A with Zipfian keys, so a small set of keys is hot.
  - `sqlite-b`, `rocksdb-b`: YCSB B, 95% reads and 5% updates.
  - `fio-uniform-90`, `fio-uniform-95`, `fio-uniform`: fio 4 KiB uniform random writes at queue
    depth 32 on the raw device, filled and overwritten at 90%, 95% and 100% of its size.
- **Definitions:** throughput, latency, WA and daemon CPU per operation are as in
  [Definitions](#definitions) below.
- **Backings:** `raw-lv` for every benchmark; `xfs-lv` and `ext4-lv` for `sqlite-a`, `rocksdb-a`
  and `fio-uniform`. The host
  XFS under `xfs-lv` is now made with `rmapbt=0,reflink=0` (`9f5651f`). That leaves a backing file
  of 8,946 MiB, against 8,819 MiB on 2026-11-28. `ext4-lv` is unchanged (8,921 MiB).
- **Order:** on the raw LV, v2.8 ran from 00:29 to 03:34 UTC and v2.4 from 03:34 to 06:47 UTC.
  On the file backings, both versions ran from 10:08 to 14:05 UTC: fio first, then the databases. Each matrix ran one run at a
  time in a shuffled order. The evidence is in `evidence/night-2026-11-29/` on fw13.

### Failed and excluded runs

- The first v2.8 `rocksdb-a-zipf` run failed the record-count gate: RocksDB held one key more than
  the load. go-ycsb's Zipfian key range includes one key past the loaded keys, and an update of
  that key creates it. The harness now accepts that key (`47bc752`). The rerun passed, and its
  throughput is within 0.1% of the failed run.
- No run was excluded.

### Limits of these numbers

- **Idle time between windows:** each window starts a new client. Between the operations of two
  windows, the client starts and closes, and the harness parses the latency output. The daemon
  has no load then, and its idle cleaner runs. This time is 0.3-0.6 s per window for fio, about
  6 s for RocksDB A and about 65 s for `sqlite-b` (12% of the window). WA includes the cleaning in
  that time. "Throughput" divides by the operation time only. The report also shows "Throughput
  over each window's wall time".
- **B workloads age longer:** B writes only about 20 MB/s to the device, so one window takes about
  10 minutes. `sqlite-b` aged 34 minutes on v2.4 and 42 minutes on v2.8. The v2.8 WA rose in each
  window, from 4.1 to 5.3. So the two versions stopped at different points of the run.
- **One run per cell:** a difference smaller than the window spread is noise.
- v2.8 `rocksdb-a` ran before the harness recorded the wall time of each window. That one cell has
  no wall-time throughput.

### Results: one run each

The change in brackets is v2.8 against v2.4. Pressure steps and checkpoints per freed segment
come from the daemon's totals for the whole run.

| Benchmark | Stack | ops/s | Write p50 / p99 / p99.9 µs | WA | Daemon CPU/op µs | Pressure steps /1k | Ckpt / freed seg |
|---|---|---:|---|---:|---:|---:|---:|
| sqlite-a | ours, raw LV (v2.4) | 9,577 | 93 / 535 / 10,009 | 3.12 | 43.9 | 0.0 | 1.40 |
|  | ours, raw LV (v2.8) | 11,106 (+16%) | 75 / 452 / 9,669 | 2.85 | 32.8 | 0.0 | 0.33 |
|  | ours, file on XFS LV (v2.4) | 5,930 | 186 / 595 / 13,142 | 3.32 | 89.5 | 0.0 | 1.40 |
|  | ours, file on XFS LV (v2.8) | 6,713 (+13%) | 162 / 520 / 12,776 | 2.99 | 72.0 | 0.0 | 0.36 |
|  | ours, file on ext4 LV (v2.4) | 7,086 | 148 / 602 / 12,270 | 3.31 | 63.1 | 0.0 | 1.35 |
|  | ours, file on ext4 LV (v2.8) | 8,068 (+14%) | 126 / 564 / 12,443 | 2.97 | 49.4 | 0.0 | 0.35 |
| sqlite-b | ours, raw LV (v2.4) | 24,327 | 196 / 910 / 8,711 | 4.60 | 6.8 | 0.0 | 1.66 |
|  | ours, raw LV (v2.8) | 25,282 (+4%) | 160 / 898 / 9,153 | 5.23 | 5.8 | 0.0 | 1.15 |
| sqlite-a-zipf | ours, raw LV (v2.4) | 9,728 | 93 / 530 / 8,747 | 2.88 | 42.1 | 0.0 | 1.42 |
|  | ours, raw LV (v2.8) | 11,242 (+16%) | 76 / 454 / 8,442 | 2.56 | 30.5 | 0.0 | 0.32 |
| rocksdb-a | ours, raw LV (v2.4) | 6,912 | 193 / 308 / 9,831 | 1.35 | 59.9 | 0.0 | 0.91 |
|  | ours, raw LV (v2.8) | 8,172 (+18%) | 156 / 274 / 8,307 | 1.40 | 41.8 | 0.0 | 0.41 |
|  | ours, file on XFS LV (v2.4) | 4,549 | 322 / 622 / 11,470 | 1.35 | 105.5 | 0.0 | 0.87 |
|  | ours, file on XFS LV (v2.8) | 6,087 (+34%) | 255 / 395 / 9,787 | 1.33 | 67.4 | 0.0 | 0.44 |
|  | ours, file on ext4 LV (v2.4) | 5,090 | 282 / 524 / 11,813 | 1.34 | 81.1 | 0.0 | 0.86 |
|  | ours, file on ext4 LV (v2.8) | 6,634 (+30%) | 222 / 349 / 8,793 | 1.37 | 53.3 | 0.0 | 0.44 |
| rocksdb-b | ours, raw LV (v2.4) | 25,737 | 205 / 805 / 9,766 | 1.68 | 7.3 | 0.0 | 1.29 |
|  | ours, raw LV (v2.8) | 27,770 (+8%) | 164 / 744 / 8,294 | 1.68 | 5.4 | 0.0 | 1.02 |
| rocksdb-a-zipf | ours, raw LV (v2.4) | 7,545 | 184 / 283 / 8,064 | 1.43 | 55.1 | 0.0 | 0.91 |
|  | ours, raw LV (v2.8) | 8,831 (+17%) | 150 / 248 / 6,506 | 1.44 | 38.3 | 0.0 | 0.43 |
| fio-uniform-90 | ours, raw LV (v2.4) | 58,062 | 82 / 11,207 / 15,008 | 6.88 | 25.9 | 0.0 | 1.39 |
|  | ours, raw LV (v2.8) | 63,865 (+10%) | 152 / 12,321 / 17,302 | 6.17 | 21.7 | 0.0 | 1.25 |
| fio-uniform-95 | ours, raw LV (v2.4) | 48,970 | 80 / 1,214 / 115,868 | 7.34 | 26.9 | 40.3 | 1.34 |
|  | ours, raw LV (v2.8) | 44,567 (-9%) | 178 / 16,187 / 18,743 | 8.53 | 30.0 | 1.4 | 1.48 |
| fio-uniform | ours, raw LV (v2.4) | 34,336 | 80 / 831 / 153,092 | 10.98 | 38.9 | 61.5 | 1.42 |
|  | ours, raw LV (v2.8) | 32,552 (-5%) | 110 / 19,136 / 92,799 | 11.93 | 41.5 | 22.0 | 1.40 |
|  | ours, file on XFS LV (v2.4) | 17,543 | 82 / 3,736 / 320,864 | 15.46 | 63.9 | 79.8 | 1.51 |
|  | ours, file on XFS LV (v2.8) | 17,773 (+1%) | 83 / 43,778 / 195,035 | 16.27 | 65.2 | 46.5 | 1.38 |
|  | ours, file on ext4 LV (v2.4) | 20,767 | 82 / 2,654 / 272,630 | 16.33 | 58.6 | 79.1 | 1.52 |
|  | ours, file on ext4 LV (v2.8) | 20,969 (+1%) | 84 / 34,341 / 168,821 | 17.24 | 59.3 | 48.4 | 1.38 |

### What changed from v2.4 to v2.8

1. **All database workloads on the raw LV are faster.** Throughput is 4-18% higher, and daemon CPU per
   operation is 15-30% lower. Write p50 and p99 are lower in all 6 cells. WA is 9-11% lower on
   SQLite A, within 4% on RocksDB, and 14% higher on `sqlite-b` (see the limits above).
2. **fio at 90% fill is better on throughput, WA and CPU:** 10% more throughput, 10% less WA and
   16% less CPU per write. Write p50 is 85% higher (82 to 152 µs), and write p99 is 10% higher.
3. **fio at 95% and 100% fill regresses on throughput, WA and p99.** Throughput is 9% and 5%
   lower, and WA is 16% and 9% higher. Write p99 is 13 and 23 times higher, but p99.9 is 6 and 1.6
   times lower.
   - v2.4 frees space inline when it runs out: 40 and 62 pressure steps per 1,000 user blocks.
     A few writes wait a long time, which gives the long p99.9.
   - v2.8 throttles writes while the active cleaner runs: 5.6 million throttle steps at 95%.
     Many writes wait a short time, which gives the higher p50 and p99.
   - At 95%, v2.8 copies 4.41 blocks per user block against 3.78 for v2.4 (17% more), and writes
     2.64 metadata blocks against 2.28. We think the active cleaner picks victims with more live
     data. This is an inference; we have not checked the victims.
4. **Checkpoints per freed segment fell on the databases,** from 0.9-1.7 to 0.3-1.2.
5. **On the file backings, fio at 100% fill shows the same trade as on the raw LV.** Throughput is
   1% higher on both. WA is 5-6% higher. Write p99 is 12-13 times higher (3.7 to 43.8 ms on XFS,
   2.7 to 34.3 ms on ext4), and p99.9 is 38-39% lower.
6. **On the file backings, the databases gain more than on the raw LV.** v2.8 is 13-14% faster on
   SQLite A and 30-34% faster on RocksDB A. Daemon CPU per operation is 20-22% lower on SQLite and
   34-36% lower on RocksDB. Write p50 and p99 are lower in all 4 cells, and WA is about the same.
7. **`raw-lv` is still the fastest backing.** On v2.8, SQLite A does 11,106 ops/s on `raw-lv`,
   8,068 on `ext4-lv` and 6,713 on `xfs-lv`. fio does 32,552, 20,969 and 17,773 IOPS.
8. **XFS without `rmapbt` and `reflink` helps fio, not the databases.** v2.4 on `xfs-lv` did 17,543
   IOPS with a WA of 15.5, against 12,559 IOPS and a WA of 19.8 on 2026-11-28. Its databases
   changed by 1-3% (SQLite A 5,763 to 5,930, RocksDB A 4,583 to 4,549). `ext4-lv` changed by
   6% or less between the two dates. fio at 100% fill is bound by cleaning, and the new XFS leaves
   a backing file 127 MiB larger, so the cleaner has more spare space. We think the larger file
   explains most of the fio gain. This is an inference; we did not measure each effect alone.

## 2026-11-28: v2.4 on three backings (superseded)

These runs used 3 short repeats and a CPU clock that was not pinned. Use the 2026-11-29 numbers to compare versions.

This run's `report.html` is in Git history: `git show 6603698:docs/results/2026-11-28-v2.4-backings/report.html`. Under each benchmark, "How the runs evolve" shows
throughput and write p99 over time for every run, dead and free space after each phase, and links
to every `blkctl` snapshot. This file records how the runs were made and what they show.

### What ran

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

### Definitions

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

### Results (median of 3)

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

### What limits each result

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

### Evidence

The full evidence is on fw13 at
`evidence/aged-sqlite-matrix-1795831553508973672/`, which Git ignores (836 MB). It includes
`perf.data` for every run, the per-second latency series and the raw mpstat, pidstat and iostat
output. `tools/aged-sqlite/bundle.sh` made this directory from that evidence; those files are in Git history at `6603698`.

## Test setup

Every stack runs on one brd RAM disk (`/dev/ram0`), set up by `tools/aged-sqlite/ram-lvm.sh`.
Each stack gets exactly 9 GiB of raw space: a logical volume in volume group `bench`, a thin pool,
or dm-integrity on a logical volume. A filesystem, a thin pool or dm-integrity pays its own
overhead from those 9 GiB. The host's NVMe disk sees none of the benchmark's writes.

A RAM disk has no device latency, no flash translation layer and no write cache. So these results
measure the software path: our daemon and ublk, the host filesystems, dm-thin and dm-integrity. On
an SSD, every write also waits for the device. The time that our software adds is then a smaller
part of each write, and the gaps between the stacks are likely smaller. This is an expectation;
these runs do not measure it.
