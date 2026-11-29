# Prompt: measure format 5 against v2.8

Status: ready, 2026-11-29. Authored by LLM.

## Task

Measure the format-5 engine against v2.8 with the aged-workload matrix on the RAM disk, and report
whether each expected effect of [ADR-12](../ADR-12-FORMAT-5-32-BIT-CHECKSUMS-AND-16-TIB.md) holds.

Work in a new worktree: `~/play/_worktrees/msfblkdev-format-5-bench`, detached at tag `v3.0`. Do
not push. Do not change `main` or other worktrees. Commit only the report and its evidence, on a
new branch `bench/format-5`.

Read first: `AGENTS.md`, `README.md`, ADR-12, [BENCHMARKING](BENCHMARKING.md), and the v2.4
against v2.8 report in [docs/results/2026-11-28-v2.4-backings/](results/2026-11-28-v2.4-backings/README.md).
Use the same harness (`make bench-aged-matrix`, `tools/aged-sqlite/matrix.py`), host setup, clock
pinning and run method as that report, so that the v2.8 numbers there stay comparable.

## Versions

| Name | Build | Notes |
|---|---|---|
| vA: v2.8 | `msfblkd` and `msfblkctl` from tag `v2.8` | Format 4. Its engine code equals `main` at `4110077`. |
| vB: v3.0 | `msfblkd` and `msfblkctl` from tag `v3.0` | Format 5. Reads format 5 only. |

Each version formats its own backing and needs its own `msfblkctl`: neither reads the other's
format. Record the commit and the sha256 of each binary in the evidence.

v3.0 also fixes a bug that v2.8 has: a checkpoint could free a segment without rewriting its
segment table page (commit `7d3f360`). On v2.8, `msfblkctl check` after a clean stop can report
`record chain breaks: no record follows` at the first block of a pending-free segment. Treat that
finding as the known v2.8 bug, not as a harness failure, and count how often it occurs.

## Cells

Run on `raw-lv`: `fio-uniform-90`, `fio-uniform-95`, `fio-uniform`, `sqlite-a`, `sqlite-a-zipf`,
`sqlite-b`, `rocksdb-a`, `rocksdb-a-zipf`, `rocksdb-b`. If time allows, add `xfs-lv` and `ext4-lv`
for `sqlite-a`, `rocksdb-a` and `fio-uniform`.

## What the engine benchmark already showed

`tools/write-path/compare.sh` and `write_path_bench` on tmpfs, 2026-11-29, v2.8 engine (`4110077`)
against v3.0. These runs use no ublk device, no filesystem and no fio:

| Workload | v2.8 | v3.0 |
|---|---|---|
| 262,144 random writes, write-through, 4 GiB on 6 GiB, 10 runs | 4.38 ± 0.41 s | 4.39 ± 0.49 s |
| 1,048,576 random writes, 4 MiB buffer, 4 GiB on 6 GiB, 10 runs | 3.44 ± 0.12 s | 3.25 ± 0.24 s |
| 2,097,152 random writes, 4 MiB buffer, 1 GiB on 1300 MiB (near full), 2 runs | 41.2, 40.9 s | 41.7, 41.9 s |
| Same near-full run: metadata blocks / relocated payloads | 1,150,546 / 11,624,386 | 786,344 / 11,793,865 |

The 4 GiB rows ran at `76cd7c0`, before the cleaner-buffer change; the near-full rows at `85aad10`.
With interval-driven checkpoints (the 4 GiB runs), metadata per user block stayed the same, as
ADR-12 expects. In the near-full run, metadata fell by 32%. v3.0 needs at least three cleaner
window buffers to match v2.8's time there (ADR-12, "Cleaner window").

## Expected effects (hypotheses from ADR-12; measure each)

1. **Mapping pages:** 1.5 times fewer for the same volume (8 GiB logical: 6,242 in format 4, 4,162
   in format 5).
2. **Checkpoint metadata:** when cleaning forces the checkpoints (near-full fio), metadata blocks
   per user block should fall by about one third. When the adaptive interval drives them,
   metadata per log block should stay about the same, and checkpoints should come about 1.5 times
   more often.
3. **Mapping cache:** 1.5 times more LBAs per byte, so fewer misses and evictions at the same
   `--mapping-cache-bytes`.
4. **Recovery:** less log to replay. Measure the time of `open_live` after a `SIGKILL` at 95% fill.
5. **Data footers:** small gain, footer overhead from 1/339 to 1/508 of a full record.
6. **Cleaner:** windows of 508 blocks instead of 339; two proposal buffers in the default share.

## Result to hand back

- The matrix report (same layout as the v2.4 against v2.8 report): IOPS or ops/s, write p50, p99
  and p99.9, WA, metadata blocks per user block, checkpoints per freed segment, mapping-cache misses
  and evictions, daemon CPU per operation, and the recovery time after a kill at 95% fill.
- For each expected effect: confirmed, rejected or inconclusive, with the numbers and the
  run-to-run spread.
- Stop and ask when a measurement contradicts an expected effect by more than its spread, or when
  a format-5 run fails a correctness gate (`msfblkctl check`, record counts, `ldb checkconsistency`).
