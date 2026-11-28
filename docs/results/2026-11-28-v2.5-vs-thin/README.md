# v2.5 on a raw LV against LVM thin, with and without dm-integrity (2026-11-28, provisional)

Open `report.html` for the tables, the charts and how each run evolves. The results are
**provisional**: 4 of 27 runs are missing or excluded (see below).

## What ran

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

## Missing and excluded runs

- **Failed, harness bug:** `thin-xfs__sqlite-a__r2` and `thin-integ-xfs__rocksdb-a__r2`. Baseline
  preflight opened a root-owned device and failed with EACCES. Fixed in `9dedc2b`; not rerun yet.
- **Excluded, interference:** another session ran a benchmark on the NVMe (`/dev/dm-8`) at about
  11:30–11:43:
  - `thin-xfs__rocksdb-a__r1` overlapped it: p99 306 µs against 244 and 238 for the other repeats;
  - `thin-raw__fio-uniform__r3` ran at 11:34: 282.8k IOPS against 299k and 284k.

  Their data is in `runs-excluded/`. `report.html` leaves them out of the medians and lists them as
  NOT RUN.

## Results (median of the remaining repeats)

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

## What the numbers show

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

## Evidence

The full evidence is on fw13 at `evidence/aged-sqlite-matrix-1795858963124352499/`, which Git
ignores. `tools/aged-sqlite/bundle.sh` made this directory from it.
