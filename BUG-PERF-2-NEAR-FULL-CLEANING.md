# BUG-PERF-2: near a full log, background cleaning stops and every write cleans for itself

Authored by LLM, not yet reviewed. Date: 2026-11-28. Status: open. Versions affected: v2.4 to v2.7.

## What goes wrong?

On a nearly full volume under constant random writes, our background cleaning stops working.
Free space falls to its minimum and stays there. From then on, almost every write must first
clean a segment itself (foreground cleaning) before it can be stored. Foreground cleaning is our
last-resort path: it is synchronous, it frees one victim segment per two checkpoints, and the
waiting write pays for all of it.

With the log about 86% live (fio at 95% fill, see "How do we reproduce it?"), v2.7 does 51.6k
IOPS with a write p99.9 of 107 ms. In one run the writer did foreground cleaning 298,258 times
and background cleaning made almost no progress. v2.4 showed what working background cleaning
gives at moderate fill (about 45% live): 2.2 times the IOPS, and a p99.9 of 8.7 ms instead of
145 ms.

We see two failures that feed each other:
1. **Background cleaning fails.** It gets a small, fixed share of time. Once free space falls
   below the victim floor, it can't start another victim and pauses, and nothing brings it back.
2. **User writes aren't throttled.** Nothing slows writes down when cleaning falls behind.
   Writes run at full speed until there's no free space left, and then each one cleans for
   itself.

## Terms used in this document

The code names are in parentheses where the code uses a different word.

| Term | Meaning |
|---|---|
| **segment** | The unit of space in our log. The engine writes each segment from start to end and reuses it only after it is cleaned. 32 MiB here, which is 8,192 blocks of 4 KiB. |
| **live block** | A block that still holds the current version of some LBA. A **dead** block holds an old version that a later write replaced. |
| **live fraction, u** | The share of a segment's blocks that are live: u = live blocks / blocks in the segment. Log-structured storage papers call this the segment's utilization. Cleaning a segment costs about u / (1 − u) copied blocks per block of free space gained. |
| **log live fraction** | Live data divided by the space the log can use. fio at 100% fill gives about 91% here; at 95% fill, about 86%. |
| **fill** | How much of the device the benchmark client writes to. "95% fill" means fio writes and overwrites only the first 95% of the LBAs (`--client-fill 0.95`); the last 5% are never written and hold no live data. |
| **cleaning** | Making a segment reusable. The engine copies its live blocks to the head of the log, and the segment then holds only dead blocks. Also called garbage collection. |
| **victim segment, victim** | The segment the cleaner picked to clean. It's a standard term from log-structured file systems. The cleaner picks the victim with the most dead blocks (greedy selection). |
| **cleaner thread** | A separate thread that only reads victim segments and finds their live blocks. It never changes the map; the writer thread applies its results. |
| **writer thread** | The single daemon thread that serves requests and changes all engine state, including applying the cleaner's copies. |
| **scan window** | The part of a victim the cleaner thread reads and checks in one go: 339 blocks (about 1.3 MiB). The writer then applies the window: it copies that window's live blocks. |
| **checkpoint** (code: **publication**) | Writing the current map (which LBA lives where) and the segment table to the log, then pointing the descriptor at it. The engine keeps two checkpoints, so recovery can fall back to the older one. Each checkpoint writes every map page changed since the previous checkpoint. |
| **freeing a victim** (code: **barrier publication**) | A cleaned victim becomes reusable only after **two** more checkpoints, so that neither checkpoint can still point into it. The code calls a checkpoint taken for this reason a barrier publication. |
| **metadata blocks** | Blocks the checkpoints write: map pages, index pages and segment-table pages. |
| **free segments** | Segments the engine can write to now (code: allocatable segments). |
| **reserve** | Free segments that only cleaning may use: room for one victim's copies plus two checkpoints. It guarantees that a victim already started can always be freed. 4 segments here. |
| **victim floor** (code: `victim_floor`) | The free segments the background cleaner needs before it starts another victim: the reserve, plus one victim's copies, plus two checkpoints. About 8 segments here. Below it, background cleaning starts no victim. |
| **start and stop watermarks** (code: the active latch) | Background cleaning switches on when free segments fall below the start watermark (5% of the log: 15 segments here) and off when they reach the stop watermark (6%: 18 segments here). |
| **background cleaning** (code: **Idle** and **Active** modes) | Cleaning that runs between requests, without a write waiting for it. Idle cleaning runs when the queue is idle. Active cleaning runs while free segments are between the watermarks, even under load. |
| **foreground cleaning** (code: **Pressure** mode) | Cleaning that a write does for itself, because it doesn't fit in the free space. The write waits until the cleaning frees enough space for it, then stops cleaning. |
| **maintenance tick** | A timer in the daemon's request loop. It fires 2 ms after the last request completed, or at least every 100 ms. Each tick runs background cleaning for one time slice. |
| **time slice** | How long one tick may run maintenance: 2 ms (the daemon's `idle_wait`). |
| **pause** (counter `reclaim_active_pauses`) | When an active-cleaning tick can't start a victim, active cleaning stops for one segment's worth of user writes (32 MiB) before it tries again. |
| **cleaner pacing** (v2.5, `reclaim/pace.rs`) | A limit on how fast active cleaning copies: each user block written earns the copies that would keep free space level. It slows the cleaner down; it never slows the writes. |
| **write throttling** (also called backpressure or admission control) | Slowing user writes down when the system falls behind. Linux does this for dirty pages (`balance_dirty_pages`), RocksDB for compaction debt (write slowdown and stop). We don't do it today. |
| **cleaning debt** | How far cleaning is behind: the free space it must recover, measured against the watermarks and the victim floor. RocksDB uses "compaction debt" in the same sense. |
| **write amplification (WA)** | Bytes we write to the backing device divided by bytes the client wrote. It includes copies, metadata blocks and record footers. |

## How do we reproduce it?

Prerequisites, all as in `docs/BENCHMARKING.md`:
- the RAM layout is set up (`sudo tools/aged-sqlite/ram-lvm.sh setup`);
- the CPU clock is fixed (2.0 GHz here);
- no other benchmark is running.

Steps:
1. Build: `cd ~/play/msfblkdev/rust && cargo build --locked --release --bin msfblkd --bin msfblkctl`.
2. Run one fio test at 95% fill on the raw LV (about 3 minutes):
   ```sh
   cd ~/play/msfblkdev
   taskset -c 4-11 python3 -B tools/aged-sqlite/run.py --daemon rust/target/release/msfblkd \
     --msfblkctl rust/target/release/msfblkctl --client fio --workload uniform --client-fill 0.95 \
     --daemon-cpus 2,3 --client-cpus 0,1 --sampler-cpus 4-11 \
     --backing /dev/bench/raw --erase-backing-device --evidence evidence/bug-perf-2-<name>
   ```
3. Repeat with `--client-fill 0.90` and `--client-fill 0.80`.

The workload is fio 4 KiB random writes, uniform over the filled part of an 8 GiB device, at
queue depth 32, with an fsync every 256 writes. The device sits on a 9 GiB raw LV on a brd RAM
disk.

Read these results:
- from `summary.json`: IOPS, write amplification, write p99 and p99.9 of the last two windows;
- from `daemon-aging.stderr`, the last value of each counter:
  - `reclaim_pressure_steps` (foreground cleaning steps) and `reclaim_pressure_waits`;
  - `reclaim_active_pauses`, `reclaim_active_paced` and `maintenance_active_ticks`;
  - `reclaim_barrier_publications` divided by `reclaim_segments_freed`;
  - `log_metadata_blocks` divided by `log_user_payload_blocks`;
- from `blkctl.jsonl`: `free_segments` after each window.

## What did we measure?

v2.7, single runs, CPU clock fixed at 2.0 GHz:

| | 95% fill (log 86% live) | 100% fill (log 91% live) |
|---|---:|---:|
| IOPS | 51.6k | 36.3k |
| write amplification | 7.3 | 10.9 |
| write p99 / p99.9 | 0.81 ms / 107 ms | 0.66–0.82 ms / 144–151 ms |
| foreground cleaning steps | **298,258** | 445k |
| writer waits for a cleaner read | 86,123 | 146k |
| active-cleaning ticks | 2,680 | not recorded |
| active-cleaning pauses | **822** | not recorded |
| windows held back by cleaner pacing | 929 | 415 |
| free segments after each window | **4–5** (victim floor is about 8) | not recorded |
| checkpoints per freed segment | 1.35 | 1.43 |
| metadata blocks per user block | 1.70 | 2.69 |

For comparison, an LVM thin LV on the same RAM disk does 292k IOPS with a write p99.9 of
0.23 ms. It doesn't clean.

At 100% fill, each freed 32 MiB segment (8,191 writable blocks) is used for:
- about 4,680 blocks of copies;
- about 2,720 blocks of metadata (checkpoints);
- about 1,010 blocks of new user writes, so only 12% of what each cleaned segment gives back.

## Why does background cleaning stop?

Each finding says whether it's verified (from code or counters) or inferred.

### It can't start a victim below the victim floor, and nothing brings it back (code verified, dynamics inferred)

- `can_start_victim` (`rust/src/format_v4/volume/reclaim.rs`) lets background cleaning start a
  victim only if the victim's copies plus two checkpoints fit **and the reserve stays untouched**.
  Foreground cleaning doesn't keep the reserve.
- When an active-cleaning tick can't start a victim, active cleaning pauses for one segment of
  user writes (`92b0ca1`). We counted **822 pauses** at 95% fill.
- Foreground cleaning stops as soon as the waiting write fits (ADR-08 decision 19). So it keeps
  free space at the bare minimum: **4–5 free segments** after each window, below the victim
  floor of about 8.
- So once free space falls below the victim floor, only foreground cleaning runs, and it never
  lifts free space back above the floor. Background cleaning stays off for the rest of the run.
- A cross-check from the counts: 822 pauses times 32 MiB of user writes each is about 26 GiB,
  about all that fio writes in the steady windows. So active cleaning was paused most of the
  time. This is inferred from counts; we haven't timed it.

### It gets a small, fixed share of the writer's time (code verified, share estimated)

- The daemon runs background cleaning only on a maintenance tick (`tick` in
  `rust/src/bin/msfblkd.rs`), for one 2 ms time slice per tick.
- Under constant writes a tick fires about once per 2 ms at most. We counted **2,680
  active-cleaning ticks** in the 95% run. At 2 ms each that's at most about 5.4 s of background
  cleaning in a run of about 150 s, about 4% of the writer's time. This is an estimate: a slice
  can end early, and the run length is approximate.
- Near full, cleaning is most of the work: each user block costs about 4–5 copied blocks plus
  1.7 metadata blocks. About 4% of the time can't keep up, so free space falls to the victim
  floor, and the previous finding takes over.
- History: `16412f4` (v2.3) added active cleaning because cleaning only on the 100 ms tick wasn't
  enough. It made every tick run cleaning, but kept the 2 ms slice.

### Nothing slows user writes down (code verified)

- v2.5's cleaner pacing (`7a05ced`, `reclaim/pace.rs`) limits **the cleaner** to the rate of user
  writes, to spread copies out so they don't block requests in bursts.
- There is no write throttling in the other direction. The engine accepts every write at full
  speed until `ensure_user_space` fails. Then that write does foreground cleaning
  (`reclaim_for_space`). Nothing happens in between to slow writes down gradually.
- Near full, cleaning capacity is the limit, not the client's write rate. Without write
  throttling, cleaning falls behind until free space runs out, and the first finding then keeps
  background cleaning off.

### Why foreground cleaning costs more than background cleaning (counters verified, cause inferred)

- Foreground cleaning is synchronous, on the writer thread, for one waiting write at a time:
  - it waits for cleaner reads that background cleaning would have started ahead of time
    (86,123 waits at 95% fill);
  - it frees each victim with its own two checkpoints (1.35 checkpoints per freed segment);
  - it stops as soon as one write fits, so the next write starts the same work again.
- One stall is a request that waits for a whole victim plus its checkpoints. That's the 107 ms
  write p99.9.
- Background cleaning overlaps its reads with serving requests, and it could free several
  victims with one pair of checkpoints. v2.4 measured working background cleaning at moderate fill
  (`95a38d1`; a 4 GiB device on a 9 GiB backing, about 45% live): IOPS 51–53k → 112–115k, write
  p99.9 145 ms → 8.7 ms, foreground cleaning steps 43k → 0.

## What should happen instead?

Under fio at 95% fill, and at lower fills:
- once free segments fall below the start watermark, background cleaning runs **without stopping**
  and keeps free space above the victim floor;
- user writes slow down gradually as free space nears the victim floor, so that cleaning keeps up;
- the steady windows show about zero foreground cleaning steps;
- foreground cleaning stays the safety net, for sudden bursts and for 100% fill.

**Acceptance at 95% fill:**
- foreground cleaning steps about 0 in the steady windows;
- free segments stay above the victim floor;
- IOPS clearly above 51.6k;
- write p99.9 under about 10 ms;
- write amplification no higher than 7.3;
- no regression at 100% fill (foreground cleaning is acceptable there) or on the SQLite and
  RocksDB matrices.

## Proposal: one cleaner driven by one feedback rule

I think the fix is one cleaning procedure that a single feedback controller drives, instead of
three modes with hard switches between them. Today we have:

| Mode | When it runs | How |
|---|---|---|
| Idle | the queue is idle | in the background, reads overlapped |
| Active | free segments between the watermarks, one 2 ms slice per tick | in the background, paced to the writes, can't start a victim below the victim floor |
| Pressure (foreground) | a write doesn't fit | synchronously on the writer, one victim at a time, the write waits |

Most failures in this report happen where one mode hands over to another. The controller would
take one input, the cleaning debt (free segments against the watermarks and the victim floor,
plus the measured cost of the current victims), and set two outputs together:
1. **How much cleaning the writer does per user block admitted.** None at or above the stop
   watermark. Below it, the rate rises from the level rate (enough to keep free space level)
   toward a catch-up rate. The work is always the same pipelined background procedure: the
   cleaner thread reads ahead, the writer applies windows, and checkpoints free several victims
   together when there's room.
2. **How fast user writes are admitted.** No delay while cleaning keeps up. As free space nears
   the victim floor, admission slows in proportion to the shortfall, so clients see short, frequent
   delays instead of rare 100 ms stalls. At the victim floor, admission waits until cleaning frees
   space. That's what foreground cleaning does today, except that the write waits on the same
   pipelined cleaner instead of running a separate synchronous procedure.

In other words, foreground cleaning stops being a separate cleaning mode. It becomes the strongest
level of write throttling. Linux `balance_dirty_pages`, the ZFS write throttle and the RocksDB
write controller use the same shape. F2FS keeps separate background and foreground garbage
collection, and it has our problem near full. We cite these from general knowledge; we haven't
re-read their sources for this report.

These must still hold:
- **A started victim can always be freed.** The reserve keeps guaranteeing its two checkpoints.
- **The writer thread stays the only thread that changes engine state.** "Background" means
  between requests, overlapped with the cleaner thread's reads.
- **The controller is stable.** It must not swing between cleaning victims that are too full and
  falling behind. Its inputs are free segments, the measured cost per freed segment (copies plus
  metadata) and the user write rate.

This changes ADR-08's cleaning policy (decisions 17 to 19 and 24). It needs a short design note or
an ADR-08 addendum before code.

## Plan

1. **Instrument.** Record the time the writer spends in background and in foreground cleaning,
   the minimum free segments, and why each pause happened (below the victim floor, or no room for
   a checkpoint). Measure at 95%, 90% and 80% fill.
2. **Let background cleaning start victims below the victim floor**, under the same safety rule
   as foreground cleaning (copies plus two checkpoints fit), instead of pausing. Measure.
3. **Make the cleaning rate follow the cleaning debt**, per user block admitted, instead of a
   fixed 2 ms per tick. Measure.
4. **Add write throttling** between the start watermark and the victim floor. Measure against the
   acceptance criteria above.

## What did we already try?

1. **Freeing several victims with one pair of checkpoints, in background cleaning.**
   - Where: commit `1ff58c7` on branch `cleaner/batch-victims`, worktree
     `~/play/_worktrees/msfblkdev-batch-victims`. It's based on `e027fe4`, from before the msfblk
     rename, so it needs a rebase.
   - What: it cleans up to `min(start watermark − victim floor, 8)` victims, then frees them with
     one pair of checkpoints. Small logs keep one victim at a time. Tests and lint pass.
   - Result: **no effect** at 100% and 95% fill (3 + 1 runs each against v2.7, all within noise).
     Background cleaning barely runs, so there was nothing to batch.
   - It should help once background cleaning runs, as planned in the proposal. We'll measure it
     again then.
2. **The same batching in foreground cleaning.**
   - Where: uncommitted, in the same worktree.
   - Result: **rejected.** Checkpoints per freed segment fell from 1.35 to 0.83, but metadata per
     user block barely moved (1.70 → 1.66), because each checkpoint grew. The write p99.9 got
     much worse (107 → 181 ms), because a waiting write now paid for several victims. It also goes
     against this report's goal: foreground cleaning should become rare, not more elaborate.

## Open questions

- Is the 86% live fraction at 95% fill typical of the near-full volumes we want to serve, or
  should 90% and 80% fill be the main targets?
- How much write throttling is acceptable to clients before throughput loss beats the gain in
  tail latency?
- Does metadata per user block fall once background cleaning batches victims, or does each
  checkpoint grow, as it did with foreground batching? Map pages dirtied by random writes may set
  this cost more than the number of checkpoints.

## Evidence

On fw13; Git ignores `evidence/`.
- `evidence/aged-sqlite-ab-batch-1795871881/`: v2.7 against attempt 1, 100% fill, 3 + 3 runs.
- `evidence/aged-sqlite-ab-batch-fill95-1795873375/`: v2.7 against attempt 1, 95% fill.
- `evidence/aged-sqlite-ab-pressure-batch-1795873878/`: v2.7 against attempt 2, 95% fill.
- The matrices: `docs/results/2026-11-28-v2.4-backings/` and
  `docs/results/2026-11-28-v2.5-vs-thin/` (the 100% fill fio rows).

Each A/B directory has `run-ab.sh`, `ab.log`, the binaries it ran in `bin/`, and per run
`summary.json`, `daemon-aging.stderr` and `blkctl.jsonl`.
