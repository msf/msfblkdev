.PHONY: setup-blockcheck-host setup-sqlite build bin build-rust build-ext4 lint lint-rust test test-acceptance test-ublk-fio test-ext4 check-ext4 test-xfs check-xfs check-sqlite check-sqlite-ext4 test-sqlite test-sqlite-ext4 test-sqlite-ext4-one test-rust

# BIN points at a staged bundle directory (target/vm-bundle), produced on the host
# by scripts/vm-bundle.sh. When set, every test target below runs the staged
# binaries and skips its cargo build step: scripts/vm.sh's guest run never invokes
# cargo (the Rust clean room). Empty (the default) builds and runs as before.
BIN ?=

build: build-rust bin

# Release daemon and inspection tool, linked from ./bin so you don't need to look in rust/target.
bin:
	@cd rust && cargo build --locked --release --bin msfblkd --bin msfblkctl
	@mkdir -p bin
	@for name in msfblkd msfblkctl; do ln -sf ../rust/target/release/$$name bin/$$name; done

build-rust: build-ext4


lint: lint-rust

# The second pass lints code that only builds with test-failpoints (the live crash lab).
lint-rust:
	@cd rust && cargo fmt --check && cargo clippy --all-targets --features lab -- -D warnings
	@cd rust && cargo clippy --all-targets --features test-failpoints,lab -- -D warnings

test:
ifeq ($(BIN),)
	@cd rust && cargo run --quiet --features lab --bin block-storage-lab -- test
else
	@$(BIN)/bin/debug/block-storage-lab test
endif

# One-time native setup for Debian 13 or Ubuntu 24.04+; lists its sudo changes and asks first.
.PHONY: setup vm-setup vm-test vm-shell vm-delete
setup:
	@bash scripts/setup.sh

# The same setup and test-all inside a disposable Lima VM (macOS or Linux).
vm-setup:
	@bash scripts/vm.sh setup

vm-test:
	@bash scripts/vm.sh test

vm-shell:
	@bash scripts/vm.sh shell

vm-delete:
	@bash scripts/vm.sh delete

# Every step below, in order of required access; skips what the host cannot run.
# Writes evidence/test-all-<time>/summary.md. See README "Running every test".
.PHONY: test-all test-blockcheck-checker test-python
test-all:
	@bash scripts/test-all.sh

# The independent raw-device checker is a separate crate. These tests use an
# in-memory target; the planned device suite is not part of this target.
test-blockcheck-checker:
ifeq ($(BIN),)
	@cargo test --locked --manifest-path tools/blockcheck/Cargo.toml
else
	@$(BIN)/testbins/blockcheck
endif

# Workbench report, SQLite baseline and ADR-05 image-checker tools. The checker
# needs the system XXH3 library (libxxhash0 on Debian).
test-python:
	@python3 -m unittest discover -s tools/workbench -p 'test_*.py'
	@python3 -m unittest discover -s tools/sqlite -p 'test_*.py'
	@python3 -B -m unittest discover -s tools/aged-sqlite -p 'test_*.py'
	@cd tools/adr05-fault-lab/checker && python3 -B -m unittest

# Linux, operator-run benchmark: aged SQLite A/F (docs/BENCHMARKING.md). It needs ublk access,
# the protocol-4 mount helper, make setup-go-ycsb and make setup-sqlite. The default backing is an
# 8 GiB tmpfs file. Pass options with BENCH_ARGS, for example BENCH_ARGS="--fs xfs --workload f".
# PROFILE=1 serves a frame-pointer build and records the daemon with perf.
.PHONY: bench-aged-sqlite
BENCH_DAEMON_PROFILE := $(if $(filter 1,$(PROFILE)),profiling,release)
bench-aged-sqlite:
	@cd rust && $(if $(filter 1,$(PROFILE)),RUSTFLAGS="-C force-frame-pointers=yes") \
		cargo build --locked --profile $(BENCH_DAEMON_PROFILE) --bin msfblkd --bin msfblkctl
	@python3 -B tools/aged-sqlite/run.py \
		--daemon rust/target/$(BENCH_DAEMON_PROFILE)/msfblkd \
		--msfblkctl rust/target/$(BENCH_DAEMON_PROFILE)/msfblkctl \
		$(if $(filter 1,$(PROFILE)),--perf) $(BENCH_ARGS)

# Aged SQLite matrix on the RAM-backed LVM layout (sudo tools/aged-sqlite/ram-lvm.sh setup first).
# Runs one at a time and writes report.html. Pass options with MATRIX_ARGS, for example
# MATRIX_ARGS="--variants raw-lv xfs-lv ext4-lv --workloads a --repeats 3".
# PROFILE=1 serves a frame-pointer build and records the daemon with perf in every run.
.PHONY: bench-aged-matrix
bench-aged-matrix:
	@cd rust && $(if $(filter 1,$(PROFILE)),RUSTFLAGS="-C force-frame-pointers=yes") \
		cargo build --locked --profile $(BENCH_DAEMON_PROFILE) --bin msfblkd --bin msfblkctl
	@python3 -B tools/aged-sqlite/matrix.py \
		--daemon $(CURDIR)/rust/target/$(BENCH_DAEMON_PROFILE)/msfblkd \
		--msfblkctl $(CURDIR)/rust/target/$(BENCH_DAEMON_PROFILE)/msfblkctl \
		--daemon-commit "$$(git describe --tags --always --dirty --long)" \
		$(if $(filter 1,$(PROFILE)),--run-arg=--perf) $(MATRIX_ARGS)

# Engine write path under hyperfine: seeded random 4 KiB writes on a fresh tmpfs backing per run,
# pinned to CPUS (default 2,3). Compares git revisions, e.g. make bench-write-path REVS="v2.1 HEAD".
.PHONY: bench-write-path
REVS ?= HEAD
bench-write-path:
	@tools/write-path/compare.sh $(REVS)

# Linux, opt-in: block-device backing on a ublk device that a tmpfs file backs. Needs ublk
# access, not root. See tools/device-backing/nested-ublk.sh.
.PHONY: test-device-backing
test-device-backing:
ifeq ($(BIN),)
	@cd rust && cargo build --locked --release --bin msfblkd --bin msfblkctl
	@timeout --kill-after=10s 300s tools/device-backing/nested-ublk.sh rust/target/release
else
	@timeout --kill-after=10s 300s tools/device-backing/nested-ublk.sh $(BIN)/bin/release
endif

# Linux, opt-in: one disposable regular file. The timeout covers I/O, not compilation.
# msfblkctl then prints the closed backing's state and checks it (ADR-11).
.PHONY: test-compaction-small
test-compaction-small:
ifeq ($(BIN),)
	@cd rust && cargo test --locked --release --test compaction_small --no-run
	@cd rust && cargo build --locked --release --bin msfblkctl
	@set -eu; dir=$$(mktemp -d); trap 'rm -rf -- "$$dir"' EXIT; \
		cd rust && BLOCK_STORAGE_SMALL_FIXTURE="$$dir" timeout --kill-after=5s 120s \
		cargo test --locked --release --test compaction_small -- --ignored --nocapture; \
		timeout --kill-after=5s 60s target/release/msfblkctl info --segments "$$dir/backing.img"; \
		timeout --kill-after=5s 60s target/release/msfblkctl check "$$dir/backing.img"
else
	@set -eu; dir=$$(mktemp -d); trap 'rm -rf -- "$$dir"' EXIT; \
		BLOCK_STORAGE_SMALL_FIXTURE="$$dir" timeout --kill-after=5s 120s \
		$(BIN)/testbins/compaction-small --ignored --nocapture; \
		timeout --kill-after=5s 60s $(BIN)/bin/release/msfblkctl info --segments "$$dir/backing.img"; \
		timeout --kill-after=5s 60s $(BIN)/bin/release/msfblkctl check "$$dir/backing.img"
endif

# Focused format-4 recovery test. No QEMU, ublk or second disk required.
.PHONY: test-fault-model test-dst test-fault
test-fault-model:
	@python3 -B -m unittest discover -v -s tools/adr05-fault-lab/model

test-dst: test-fault-model
ifeq ($(BIN),)
	@cd rust && cargo test --locked --lib descriptor_survival --no-run
	@cd rust && timeout -k 5s 60s cargo test --locked --lib descriptor_survival -- --nocapture
else
	@timeout -k 5s 60s $(BIN)/testbins/library descriptor_survival --nocapture
endif

# Guest only: never choose a scratch filesystem on behalf of the operator.
# probe-io.c is always compiled here — the guest template provides liburing-dev —
# so the only C source the fault lab needs is this one file. The Rust clean room
# means no cargo or rustc in the guest: in staged-bundle mode ENGINE points at the
# bundle's prebuilt adr05-engine (scripts/vm.sh sets BIN).
ifeq ($(BIN),)
ENGINE ?= rust/target/debug/examples/adr05-engine
else
ENGINE ?= $(BIN)/bin/debug/adr05-engine
endif
test-fault:
	@: "$${SCRATCH:?set SCRATCH to the writable disposable guest directory}" "$${DEVICE:?set DEVICE to its ext4 device}"
	@cd tools/adr05-fault-lab && $(CC) -std=c11 -Wall -Wextra -Werror -O2 -o probe-io probe-io.c -luring
	@timeout -k 5s 90s python3 -B -u tools/adr05-fault-lab/guest-probe.py "$$SCRATCH" "$$DEVICE"
ifeq ($(BIN),)
	@cargo build --locked --manifest-path rust/Cargo.toml --target-dir rust/target --example adr05-engine
endif
	@timeout -k 5s 90s python3 -B -u tools/adr05-fault-lab/engine-checkpoint.py "$$SCRATCH" "$$DEVICE" "$(ENGINE)"

test-acceptance:
ifeq ($(BIN),)
	@cd rust && cargo run --quiet --features lab --bin block-storage-lab -- engine-crash
else
	@$(BIN)/bin/debug/block-storage-lab engine-crash
endif

# Privileged and opt-in: preflight refuses to create resources without ublk access.
test-ublk-fio:
ifeq ($(BIN),)
	@cd rust && cargo build --quiet --features test-failpoints,lab --bin msfblkd --bin block-storage-lab
	@cd rust && cargo run --quiet --features test-failpoints,lab --bin block-storage-lab -- ublk-fio
else
	@$(BIN)/bin/failpoints/block-storage-lab ublk-fio
endif

# Build as the normal user. The operator installs only the separate mount helper.
# A no-op in staged-bundle mode: the bundle already carries every binary, and the
# guest never invokes cargo.
build-ext4:
ifeq ($(BIN),)
	@cd rust && cargo build --quiet --bin msfblkd --bin block-storage-mount --bin msfblkctl
	@cd rust && cargo build --quiet --features lab --bin block-storage-lab
endif

# Checks prerequisites without creating a backing image, device, or mount.
check-ext4: build-ext4
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab ext4-preflight
else
	@$(BIN)/bin/debug/block-storage-lab ext4-preflight
endif

# Explicit operator opt-in; the lab itself stays unprivileged.
test-ext4: build-ext4
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab ext4
else
	@$(BIN)/bin/debug/block-storage-lab ext4
endif

# Explicit operator opt-in after each boot: loads ublk_drv and verifies the one-time setup.
setup-blockcheck-host:
	@sudo bash scripts/setup-blockcheck-host.sh

# Optional SQLite tooling is deliberately outside the normal setup/test path.
setup-sqlite:
	@timeout --kill-after=5s 300s bash tools/sqlite/setup.sh

.PHONY: setup-native setup-rocksdb setup-go-ycsb
setup-native:
	@timeout --kill-after=5s 600s bash tools/native/setup.sh

setup-rocksdb:
	@timeout --kill-after=10s 1000s bash tools/rocksdb/setup.sh

setup-go-ycsb: setup-native setup-sqlite
	@timeout --kill-after=5s 300s bash tools/go-ycsb/setup.sh

check-sqlite: build-ext4
	@timeout --kill-after=5s 30s python3 tools/sqlite/check-build.py
	@tools/build/sqlite-3.51.3/build/sqlite3 --version

# Explicit operator opt-in; runs one fresh ext4 WAL/FULL probe, not acceptance.
test-sqlite: check-sqlite
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab sqlite-probe
else
	@$(BIN)/bin/debug/block-storage-lab sqlite-probe
endif

# Checks tools and ext4 prerequisites without creating a device or mount.
check-sqlite-ext4: check-sqlite check-ext4

# Explicit operator opt-in; fail-fast 29-profile/case x 3-repetition ext4 matrix (87 fresh images).
test-sqlite-ext4: check-sqlite-ext4
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab sqlite-ext4
else
	@$(BIN)/bin/debug/block-storage-lab sqlite-ext4
endif

# Focused operator run. The lab accepts only a whitelisted matrix member and repetition 1..3.
test-sqlite-ext4-one: check-sqlite-ext4
	@test -n "$(SQLITE_CASE)" -a -n "$(SQLITE_PROFILE)" -a -n "$(SQLITE_REPETITION)" || \
		{ echo "set SQLITE_CASE, SQLITE_PROFILE, and SQLITE_REPETITION"; exit 2; }
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab sqlite-ext4 \
		"$(SQLITE_CASE)" "$(SQLITE_PROFILE)" "$(SQLITE_REPETITION)"
else
	@$(BIN)/bin/debug/block-storage-lab sqlite-ext4 \
		"$(SQLITE_CASE)" "$(SQLITE_PROFILE)" "$(SQLITE_REPETITION)"
endif

.PHONY: check-sqlite-xfs test-sqlite-xfs test-sqlite-xfs-one
check-sqlite-xfs: check-sqlite check-xfs

test-sqlite-xfs: check-sqlite-xfs
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab sqlite-xfs
else
	@$(BIN)/bin/debug/block-storage-lab sqlite-xfs
endif

test-sqlite-xfs-one: check-sqlite-xfs
	@test -n "$(SQLITE_CASE)" -a -n "$(SQLITE_PROFILE)" -a -n "$(SQLITE_REPETITION)" || \
		{ echo "set SQLITE_CASE, SQLITE_PROFILE, and SQLITE_REPETITION"; exit 2; }
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab sqlite-xfs \
		"$(SQLITE_CASE)" "$(SQLITE_PROFILE)" "$(SQLITE_REPETITION)"
else
	@$(BIN)/bin/debug/block-storage-lab sqlite-xfs \
		"$(SQLITE_CASE)" "$(SQLITE_PROFILE)" "$(SQLITE_REPETITION)"
endif

# Checks XFS prerequisites and capacity without creating a backing image, device, or mount.
check-xfs: build-ext4
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab xfs-preflight
else
	@$(BIN)/bin/debug/block-storage-lab xfs-preflight
endif

# Explicit operator opt-in; the lab itself stays unprivileged.
test-xfs: build-ext4
ifeq ($(BIN),)
	@rust/target/debug/block-storage-lab xfs
else
	@$(BIN)/bin/debug/block-storage-lab xfs
endif

test-rust:
ifeq ($(BIN),)
	@cd rust && cargo run --quiet --features lab --bin block-storage-lab -- test
else
	@$(BIN)/bin/debug/block-storage-lab test
endif

# Run just the FSYNC-01 controls and explicit-FLUSH regression on Linux.
.PHONY: test-fsync01
test-fsync01:
ifeq ($(BIN),)
	@cd rust && cargo test --locked --lib fsync01 --no-run
	@cd rust && timeout -k 5s 60s cargo test --locked --lib fsync01 -- --nocapture --test-threads=1
else
	@timeout -k 5s 60s $(BIN)/testbins/library fsync01 --nocapture --test-threads=1
endif

# Linux: generated or saved serial backing-fault schedule (SEED or PLAN, optional OUT).
.PHONY: test-fault-seed
test-fault-seed: export DST_ROOT := $(CURDIR)
test-fault-seed:
ifeq ($(BIN),)
	@cd rust && cargo test --locked --lib --no-run
	@cd rust && timeout -k 5s 60s cargo test --locked --lib tests::seeded_dst::replay_from_environment -- --exact --ignored --nocapture
else
	@timeout -k 5s 60s $(BIN)/testbins/library tests::seeded_dst::replay_from_environment --exact --ignored --nocapture
endif
