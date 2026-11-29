# Our raw LV against LVM thin, with and without dm-integrity: v2.4 and v2.8

Open `report.html` for the tables, the charts, the time plots of every run and the exact commands.
This file records how the runs were made and what they show.

All 12 baseline runs and both versions of our daemon on the raw LV passed. The baselines do not
depend on our version, so each baseline cell has one run. [Test setup](#test-setup) at the end explains the RAM disk
under every stack.

## 2026-11-29: v2.4, v2.8 and the thin baselines

### What ran

- **Our daemon, versions, method and host:** as in the
  [backing comparison](../2026-11-28-v2.4-backings/README.md#2026-11-29-v24-against-v28):
  one run per cell with at least 15 minutes of aging, CPU clock fixed at 2.0 GHz, v2.4 as vA.
- **Stacks:** each has exactly 9 GiB of raw space on one brd RAM disk (`tools/aged-sqlite/ram-lvm.sh`):
  - `raw-lv`: our daemon on a raw LV, 8 GiB logical. Client XFS on top for the databases.
  - `thin-xfs`: XFS on an 8 GiB thin LV in a 9 GiB thin pool (64 KiB chunks, zeroing on).
  - `thin-integ-xfs`: the same, but the thin pool is on dm-integrity (journal mode, crc32c, 4 KiB
    sectors) on a 9 GiB LV. Its checksums survive a crash, like ours.
  - `thin-raw`, `thin-integ-raw`: the bare thin LVs, for fio.
- **WA of a baseline:** the writes of the medium divided by the writes of the client device. The
  medium is the thin pool's data device, or the LV under dm-integrity, so the WA of `thin-integ`
  includes dm-integrity's journal.
- **Baseline runs with fio:** they reached the limit of 40 backing sizes of writes in 5-8 minutes,
  before 15 minutes of aging. Their throughput was steady.
- **Order:** the baselines ran from 06:47 to 10:08 UTC, after both versions of our daemon.

### Failed and excluded runs

- The first v2.8 `rocksdb-a-zipf` run failed a harness gate and passed on rerun; see the
  [backing comparison](../2026-11-28-v2.4-backings/README.md#failed-and-excluded-runs).
- No run was excluded. The 2026-11-28 runs that were missing or excluded are replaced by the new
  baseline runs.

### Results: one run each

The change in brackets is v2.8 against v2.4. Limits: see
[the backing comparison](../2026-11-28-v2.4-backings/README.md#limits-of-these-numbers).

| Benchmark | Stack | ops/s | Write p50 / p99 / p99.9 µs | WA | Daemon CPU/op µs | Pressure steps /1k | Ckpt / freed seg |
|---|---|---:|---|---:|---:|---:|---:|
| sqlite-a | ours, raw LV (v2.4) | 9,577 | 93 / 535 / 10,009 | 3.12 | 43.9 | 0.0 | 1.40 |
|  | ours, raw LV (v2.8) | 11,106 (+16%) | 75 / 452 / 9,669 | 2.85 | 32.8 | 0.0 | 0.33 |
|  | baseline: XFS on LVM thin | 14,720 | 55 / 114 / 3,857 | 1.00 | – | – | – |
|  | baseline: XFS on LVM thin on dm-integrity | 12,082 | 75 / 226 / 4,092 | 19.25 | – | – | – |
| sqlite-b | ours, raw LV (v2.4) | 24,327 | 196 / 910 / 8,711 | 4.60 | 6.8 | 0.0 | 1.66 |
|  | ours, raw LV (v2.8) | 25,282 (+4%) | 160 / 898 / 9,153 | 5.23 | 5.8 | 0.0 | 1.15 |
|  | baseline: XFS on LVM thin | 31,711 | 80 / 177 / 4,256 | 1.00 | – | – | – |
| sqlite-a-zipf | ours, raw LV (v2.4) | 9,728 | 93 / 530 / 8,747 | 2.88 | 42.1 | 0.0 | 1.42 |
|  | ours, raw LV (v2.8) | 11,242 (+16%) | 76 / 454 / 8,442 | 2.56 | 30.5 | 0.0 | 0.32 |
|  | baseline: XFS on LVM thin | 15,013 | 54 / 112 / 3,600 | 1.00 | – | – | – |
| rocksdb-a | ours, raw LV (v2.4) | 6,912 | 193 / 308 / 9,831 | 1.35 | 59.9 | 0.0 | 0.91 |
|  | ours, raw LV (v2.8) | 8,172 (+18%) | 156 / 274 / 8,307 | 1.40 | 41.8 | 0.0 | 0.41 |
|  | baseline: XFS on LVM thin | 9,594 | 127 / 242 / 2,660 | 1.10 | – | – | – |
|  | baseline: XFS on LVM thin on dm-integrity | 7,682 | 164 / 633 / 5,740 | 11.49 | – | – | – |
| rocksdb-b | ours, raw LV (v2.4) | 25,737 | 205 / 805 / 9,766 | 1.68 | 7.3 | 0.0 | 1.29 |
|  | ours, raw LV (v2.8) | 27,770 (+8%) | 164 / 744 / 8,294 | 1.68 | 5.4 | 0.0 | 1.02 |
|  | baseline: XFS on LVM thin | 31,185 | 124 / 255 / 2,910 | 1.10 | – | – | – |
| rocksdb-a-zipf | ours, raw LV (v2.4) | 7,545 | 184 / 283 / 8,064 | 1.43 | 55.1 | 0.0 | 0.91 |
|  | ours, raw LV (v2.8) | 8,831 (+17%) | 150 / 248 / 6,506 | 1.44 | 38.3 | 0.0 | 0.43 |
|  | baseline: XFS on LVM thin | 10,416 | 118 / 237 / 1,778 | 1.12 | – | – | – |
| fio-uniform-90 | ours, raw LV (v2.4) | 58,062 | 82 / 11,207 / 15,008 | 6.88 | 25.9 | 0.0 | 1.39 |
|  | ours, raw LV (v2.8) | 63,865 (+10%) | 152 / 12,321 / 17,302 | 6.17 | 21.7 | 0.0 | 1.25 |
| fio-uniform-95 | ours, raw LV (v2.4) | 48,970 | 80 / 1,214 / 115,868 | 7.34 | 26.9 | 40.3 | 1.34 |
|  | ours, raw LV (v2.8) | 44,567 (-9%) | 178 / 16,187 / 18,743 | 8.53 | 30.0 | 1.4 | 1.48 |
|  | baseline: LVM thin LV | 282,058 | 117 / 187 / 240 | 1.00 | – | – | – |
|  | baseline: LVM thin LV on dm-integrity | 193,433 | 140 / 586 / 4,260 | 2.71 | – | – | – |
| fio-uniform | ours, raw LV (v2.4) | 34,336 | 80 / 831 / 153,092 | 10.98 | 38.9 | 61.5 | 1.42 |
|  | ours, raw LV (v2.8) | 32,552 (-5%) | 110 / 19,136 / 92,799 | 11.93 | 41.5 | 22.0 | 1.40 |
|  | baseline: LVM thin LV | 282,196 | 117 / 190 / 238 | 1.00 | – | – | – |
|  | baseline: LVM thin LV on dm-integrity | 193,633 | 139 / 614 / 4,186 | 2.76 | – | – | – |

### What the numbers show

1. **v2.8 closes part of the gap to plain thin on the databases.** On the 6 database workloads,
   v2.8 has 11-25% less throughput than `thin-xfs`; v2.4 had 17-35% less. The gap is largest on
   SQLite A (25%) and smallest on RocksDB B (11%).
2. **Our tail latency is still longer than thin's.** On the databases, our write p99.9 is 2-4 times
   that of `thin-xfs`, and our write p99 is 1-5 times.
3. **Against thin on dm-integrity, which also keeps checksums, v2.8 is close on the databases.**
   On `rocksdb-a`, v2.8 is 6% faster (8,172 against 7,682 ops/s) and its write p99 is 57% lower
   (274 against 633 µs). On `sqlite-a`, v2.8 is 8% slower. Our write p99.9 is 1.4-2.4 times
   theirs. dm-integrity's WA is 11.5 on RocksDB and 19.3 on SQLite; ours is 1.4 and 2.9.
4. **On fio we are 6-9 times slower than plain thin** and 4.3-5.9 times slower than thin on
   dm-integrity. dm-integrity's WA is 2.7-2.8; ours is 8.5 at 95% fill and 11.9 at 100%.
5. **v2.4 against v2.8:** see
   [the backing comparison](../2026-11-28-v2.4-backings/README.md#what-changed-from-v24-to-v28).

## 2026-11-28: v2.5 against thin (superseded)

These runs used 3 short repeats and a CPU clock that was not pinned. Use the 2026-11-29 numbers.

The results were provisional: 4 of 27 runs were missing or excluded (see below). This run's `report.html`
is in Git history: `git show 6603698:docs/results/2026-11-28-v2.5-vs-thin/report.html`.

### What ran

- **Our daemon:** the `v2.5` tag (`15cf817`), a frame-pointer build (Cargo `profiling` profile), built
  at 09:42 UTC, sha256 `719b88c6…`. The same binary served every `raw-lv` run. The run summaries
  say `v2.5-3-g9dedc2b`: the harness records the worktree `HEAD` at run time, and the three extra
  commits change only the harness and docs.
- **Matrix:** 5 stacks × 3 benchmarks, 3 repeats, where the pair applies. The runs went one at a time
  from 09:43 to 12:40 UTC.
- **Stacks:** each has exactly 9 GiB of raw space on one brd RAM disk (`tools/aged-sqlite/ram-lvm.sh`):
  - `raw-lv`: our daemon on a raw LV, 8 GiB logical. Client XFS on top for the databases.
  - `thin-xfs`: XFS on an 8 GiB thin LV in a 9 GiB thin pool (64 KiB chunks, zeroing on).
  - `thin-integ-xfs`: the same, but the thin pool sits on dm-integrity (journal mode, crc32c, 4 KiB
    sectors) on a 9 GiB LV. Its checksums survive a crash, like ours.
  - `thin-raw`, `thin-integ-raw`: the bare thin LVs, for fio.
- **Benchmarks, host and definitions:** the same as
  [the v2.4 backing comparison](../2026-11-28-v2.4-backings/README.md). WA is backing (medium)
  writes divided by client device writes. For the thin stacks the medium is the thin pool's data
  device, or the LV under dm-integrity, so their WA includes dm-integrity's journal.

### Missing and excluded runs

- **Failed, harness bug:** `thin-xfs__sqlite-a__r2` and `thin-integ-xfs__rocksdb-a__r2`. Baseline
  preflight opened a root-owned device and failed with EACCES. Fixed in `9dedc2b`; not rerun yet.
- **Excluded, interference:** another session ran a benchmark on the NVMe (`/dev/dm-8`) at about
  11:30–11:43:
  - `thin-xfs__rocksdb-a__r1` overlapped it: p99 306 µs against 244 and 238 for the other repeats;
  - `thin-raw__fio-uniform__r3` ran at 11:34: 282.8k IOPS against 299k and 284k.

  Their data is in `runs-excluded/`. `report.html` leaves them out of the medians and lists them as
  NOT RUN.

### Results (median of the remaining repeats)

| Benchmark | Stack | n | ops/s | WA | Write p50 / p99 / p99.9 µs | Daemon CPU/op |
|---|---|---:|---:|---:|---|---:|
| sqlite-a | ours, raw LV | 3 | 9,794 | 2.89 | 95 / 503 / 8,471 | 43 µs |
| | thin LV + XFS | 2 | 15,179 | 1.00 | 51 / 125 / 4,201 | — |
| | thin on dm-integrity + XFS | 3 | 12,049 | 19.26 | 75 / 242 / 4,453 | — |
| rocksdb-a | ours, raw LV | 3 | 7,037 | 1.31 | 190 / 320 / 9,444 | 59 µs |
| | thin LV + XFS | 2 | 9,908 | 1.10 | 121 / 241 / 2,485 | — |
| | thin on dm-integrity + XFS | 2 | 7,561 | 11.56 | 165 / 641 / 4,750 | — |
| fio-uniform | ours, raw LV | 3 | 35,764 | 10.89 | 84 / 872 / 146,801 | 37 µs |
| | bare thin LV | 2 | 291,653 | 1.00 | 114 / 182 / 234 | — |
| | thin on dm-integrity | 3 | 192,424 | 2.75 | 140 / 558 / 4,202 | — |

### What the numbers show

1. **Against plain thin, we are 1.4–1.6 times slower on the databases and 8 times slower on fio.**
2. **Against thin with checksums, the gap is smaller.** RocksDB is close (7,037 against 7,561 ops/s),
   and our write p99 is better (320 against 641 µs). Our p99.9 is about twice theirs.
3. **dm-integrity's write amplification is very high under fsync-heavy small writes:** 19.3 for
   SQLite and 11.6 for RocksDB, against our 2.9 and 1.3.
4. **On the databases we are bound by round-trips, not CPU.** The daemon's main thread is about 30%
   on-CPU. Each write through our device takes about 50 µs, against 7 µs on dm-thin. Each flush also
   takes about 50 µs, although brd has no write cache: our `IORING_OP_FSYNC` always goes to an io-wq
   worker and back.
5. **On fio we are bound by cleaning CPU at 100% fill.** Our WA is 10.9. Per user block we write 4.6
   copy blocks and 2.7 checkpoint metadata blocks. The cleaner frees one victim per two
   checkpoints (1.43 checkpoints per freed segment), and each checkpoint writes about 7.4 MiB of
   mapping pages.
6. **v2.5 against v2.4 on the raw LV:** throughput +1–3%; SQLite p99 and p99.9 −13%; RocksDB p99.9
   −4%; fio unchanged. See the v2.4 comparison for the v2.4 numbers.
7. **`release_records` is 22–25% of daemon CPU on the databases (BUG-PERF-1).** This is fixed on
   `main` after v2.5.

### Evidence

The full evidence is on fw13 at `evidence/aged-sqlite-matrix-1795858963124352499/`, which Git
ignores. `tools/aged-sqlite/bundle.sh` made this directory from it; those files are in Git history at `6603698`.

## Test setup

Every stack runs on one brd RAM disk (`/dev/ram0`), set up by `tools/aged-sqlite/ram-lvm.sh`.
Each stack gets exactly 9 GiB of raw space: a logical volume in volume group `bench`, a thin pool,
or dm-integrity on a logical volume. A filesystem, a thin pool or dm-integrity pays its own
overhead from those 9 GiB. The host's NVMe disk sees none of the benchmark's writes.

A RAM disk has no device latency, no flash translation layer and no write cache. So these results
measure the software path: our daemon and ublk, dm-thin and dm-integrity. On an SSD, every write
also waits for the device. The time that each stack's software adds is then a smaller part of each
write, and the gaps between the stacks are likely smaller. This is an expectation; these runs do
not measure it.
