# Known bugs and TODOs

Authored by LLM from a design session on 2026-11-25; findings reviewed by human in that session.
The TODO-1 plan comes from a design session on 2026-11-28; its decisions were reviewed by human.
GitHub issues are disabled on `msf/msfblkdev`, so we track them here.

Each entry names the code sites, what is verified and what is inferred, and a proposed fix.

## BUG-5 The daemon sometimes ignores SIGTERM after a reopen

Found 2026-11-28 during the v2.4–v2.7 validation on a raw NVMe LV. Status: open, not diagnosed.

What happened (verified from the harness logs):

- After the measured phases, `tools/aged-sqlite/run.py` restarts the daemon on the same backing
  (the "daemon restart" check), then sends SIGTERM. In 2 of 8 runs the daemon did not exit:
  v2.4 (`e786f99`) in `evidence/validate2-nvme-1795869657/v24a/run.log` ("daemon did not stop
  after SIGTERM" after 5 minutes) and v2.7 (`9bba4d5`) in
  `evidence/validate3-nvme-v27-1795870919/v27b`. A watcher then sent SIGKILL. The v2.5 and v2.6
  runs (2 each) exited normally.
- The hung v2.4 daemon had six threads, all sleeping (`S`): the two queue threads, the cleaner
  thread (`block-storage-c`) and three `iou-wrk` workers. Nothing was busy.
- The restarted daemon had only opened the volume (recovery, then the open-time summary lines in
  `daemon-restart.stderr`); it served no I/O before SIGTERM.

Inferred, not checked: the shutdown signal does not reach a thread that is blocked waiting for
work, for example the queue thread inside io_uring or the cleaner on its command channel, when
SIGTERM arrives early after open. It is intermittent, so it is probably a race between open and the
signal handler or the stop path.

Next steps: reproduce with a loop of open, then SIGTERM after a short random delay, on a block
device; capture `/proc/<pid>/task/*/stack` (needs root) or a `gdb` backtrace of every thread when it
hangs.

## BUG-PERF-2 Near a full log, background cleaning stops and every write cleans for itself

Found 2026-11-28 in the v2.4–v2.7 aged fio runs. Status: open. Full report:
[BUG-PERF-2-NEAR-FULL-CLEANING.md](BUG-PERF-2-NEAR-FULL-CLEANING.md).

At 95% fill (the log about 86% live), v2.7 does 51.6k IOPS with a write p99.9 of 107 ms, and
the writer does foreground cleaning 298,258 times in one run. Background cleaning can't start a
victim below the victim floor, gets about 4% of the writer's time, and nothing throttles user
writes. The report proposes one cleaner driven by one feedback controller.

## Not yet a bug: segments sit 8 KiB off device alignment

Segments start at block 2, after the two descriptors, so they sit 8 KiB off natural device
alignment (ADR-08 [Persistent layout](ADR-08-SEGMENTED-LOG-AND-SPACE-RECLAMATION.md#persistent-layout)).
A device with a `discard_granularity` above 4 KiB may ignore the unaligned head and tail of each
segment discard. Measure on a real device before changing the layout.

## TODO-1 Make the engine deterministic for a given seed

Found 2026-11-25. Status: open; plan agreed 2026-11-28, work on branch `determinism`.

Goal: given a fixed seed, request sequence and clock trace, the engine and the daemon's event
handling produce a byte-identical backing image. ADR-05 Delivery 1 already requires
byte-identical formatted images for a fixed volume ID.

A live ublk run can't meet this goal. The kernel decides when each request arrives relative to
the real timers, and we don't control that input. The guarantee is for the daemon's event
handler driven from a recorded or scripted trace, and for engine tests.

### Which sources change the image?

Analysed 2026-11-28 by reading each site.

| Source | Effect on the image | Sites |
|---|---|---|
| The cleaner thread. `poll_cleaner` takes events with `try_recv`, so thread scheduling decides when a scan or discard result reaches the writer. A completed discard makes its segment allocatable, which changes where later records go. | Yes. The main source. | `rust/src/format_v4/volume/reclaim.rs` (`poll_cleaner`, `offer_discards`, `wait_for_cleaner`) |
| The daemon's maintenance timers. `Maintenance` arms io_uring timeouts on the kernel clock, and the cleaner's eventfd wake-up also runs `tick`. | Yes, in the daemon. | `rust/src/bin/msfblkd.rs` (`Maintenance::arm_timer_for`, `arm_wakeup`, `run_queue`) |
| The volume ID comes from `/dev/urandom`. `format_with_io` already takes it as a closure, but the public API can't set it. | Yes, through every header and checksum. | `rust/src/lib.rs` (`random_volume_id`), `rust/src/format_v4/storage.rs` (`format_with_io`) |
| `std::hash::RandomState` in the mapping-cache lookup and the write buffer's `slot_of_lba`. No code iterates either map: they only serve `get`, `insert`, `remove` and `clear`. Cache slots fill in order, the CLOCK victim scan walks slot indices, dirty pages come from the `slots` vector and are sorted, and releases follow the sorted `lbas` vector. | No. The keys change bucket layout and timing only. | `rust/src/mapping_cache/sizing.rs` (`new_lookup`), `rust/src/mapping_cache/clock.rs`, `rust/src/lib.rs` (`WriteBackBuffer`) |
| The records retry sleeps with `std::thread::sleep` and times itself with `Instant::now`, outside `Clock`. | No. Timing only. | `rust/src/format_v4/volume/records_retry.rs` |

Not checked yet: whether io_uring completion order matters for a write split into several
requests. On success the writer waits for all of them, so the order should not matter; a
partial failure may differ. Read the `submit_*` paths before closing this TODO.

Inputs that a deterministic run must hold fixed: the SIGUSR1 growth request
(`GROWTH_REQUESTED`) and the block-device queue limits read from sysfs. The queue limits change
how a write splits into requests; we infer, but haven't checked, that they don't change the
bytes.

### Design

Each source gets a seam: a trait or a value that the caller passes in. Production defaults
don't change: the threaded cleaner on `MonotonicClock`.

- `CleanerPort`, a trait over the writer's side of the cleaner: `send`, `try_recv`,
  `recv_timeout`, `outstanding`, `wakeup_fd() -> Option<RawFd>` and `shutdown`. It has two
  implementations:
  - `ThreadedCleaner` is today's `CleanerHandle`, unchanged.
  - `InlineCleaner` runs each command in the writer's thread inside `send`, and keeps the event
    in a `VecDeque` reserved at open for `1 + DISCARD_SLOTS` events. The next poll applies it.
    `wakeup_fd` returns `None`. Nothing allocates after open.
  - Both share one `Cleaner::handle(Command) -> Option<Event>`, the body of today's
    `Cleaner::run` loop.
  - `Reclaim` holds a `Box<dyn CleanerPort + Send>`. The dynamic call is once per window, and
    `Volume` stays non-generic. `VolumeOpenOptions::cleaner: CleanerMode { Thread, Inline }`
    selects it, so the options stay `Copy`.
- The `Volume` owns one `Arc<dyn Clock + Send + Sync>`, set at open. `maintain_for` loses its
  clock parameter, so a caller can't mix clocks. The records retry backoff and the test-only
  cleaner `Delay` use the same clock. The daemon passes the same `Arc` to `Maintenance`.
- `MaintenanceTimer`, a trait over `arm(wait) -> generation` and `arm_wakeup()` in the daemon.
  `UringTimer` submits the SQEs as today. `ManualTimer` records `clock.now() + wait` so a test
  driver knows when the next timer fires. The body of the `wait_and_handle_io` closure becomes
  `on_event(Event, now)`, where an event is a request, a timer or a wake-up. A test drives it
  from a trace with `ManualClock` and no ublk. `serve --deterministic` selects `InlineCleaner`
  and arms no wake-up.
- `Seed(u64)`, a value in `FormatOptions` and `VolumeOpenOptions`. `None` means a fresh seed.
  Every start of `format` and `serve` reads a seed with `getrandom(2)` unless `--seed N` is
  given, and logs it as `info event=seed seed=0x...` so that the run can be replayed. A small
  in-tree generator (xoshiro256** or SplitMix64) expands it; we add no dependency. At format the
  volume ID is the generator's first `u64`. Nothing else draws from it yet. Later random
  choices, such as randomized victim selection, must draw from it.
- The mapping-cache lookup and `slot_of_lba` use a small fixed `BuildHasher` keyed from the
  volume ID, a multiply-xorshift of the `u32` key. hashbrown takes its control byte from the top
  7 bits of the hash, so the mix must spread entropy into the high bits. Streaming `Xxh3` is too
  heavy per lookup: its state is about 576 bytes.

**Decision:** key the hashers from the volume ID, not from the startup seed.
**Rationale:** both keep the cache's decisions deterministic, because the keys never reach a
decision. Volume-ID keys also make memory layout and timing repeat on every start without
recording an input, and they need no plumbing. We give up per-start keys against hash
flooding. That risk is low, because the kernel and the filesystem choose the LBAs.

### Open questions

- Reusing a seed on `format` repeats the volume ID. Stale records from an earlier format of the
  same backing could then pass validation, and recovery could replay them. This is inferred from
  the header and checksum seeding, not traced through recovery. Proposed: `format --seed`
  refuses a backing that holds data, and accepts only a new or all-zero sparse target.
  Alternative: allow `--seed` on `format` only in `test-failpoints` builds.
- Lookup speed of the new hasher against `RandomState`. Measure it after the current bench
  session; don't run benchmarks in parallel with it.

### Steps

1. Add `CleanerPort` with `ThreadedCleaner` and `InlineCleaner`, and `CleanerMode` in the
   open options. Gate: one overwrite-heavy script, run twice with `Inline` and `ManualClock`,
   reaches cleaning, discards and barrier publications, and gives byte-identical backings and
   equal `reclaim_stats` and `log_writes`.
2. Move the clock onto the `Volume`, and route the records retry and the cleaner `Delay`
   through it. Gate: the existing clock and maintenance tests pass with no sleep in the retry
   test.
3. Add `MaintenanceTimer`, `on_event` and `serve --deterministic`. Gate: a trace of requests,
   idle gaps and timer firings, run twice through `on_event`, gives identical backings and an
   identical `Maintenance::summary()`.
4. Add `Seed`, startup seeding and the `format --seed` guard, then the volume-ID hasher. Gate:
   the same seed gives the same volume ID and a byte-identical formatted image. Then update this
   entry and run `make lint test`.

## Checked, not a bug: on-disk format version

Checked 2026-11-25. Every metadata block already carries the format version, and the code rejects
any other version before it trusts a field:

- The checkpoint descriptor stores magic `VBLC` and version byte 4 at offset 4
  (`rust/src/format_v4/descriptor.rs:116-120`).
- Every record header stores magic `VBLF` and version byte 4 at offset 4
  (`rust/src/format_v4.rs:184-192`).
- `validate_block_checksum` rejects a magic or version mismatch (`rust/src/format_v4.rs:224-238`).
  `decode_fields` and the tail probe reject unknown versions and kinds
  (`rust/src/format_v4.rs:195-206`, `220-222`).
- Payload blocks have no header, by design. Their data-record footer carries the version.

The remaining gap is that the version is one byte with no compatible or incompatible feature flags.
ADR-09 leaves that decision open until compressed records need it.
