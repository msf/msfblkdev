#!/usr/bin/env bash
# Backticks in single quotes are Markdown for the summary page, not expansions.
# shellcheck disable=SC2016

# Runs every repository test step in order of required access. It continues
# after a failed or skipped step and writes one summary page for the run.
# Exit status: 0 = every step passed, 1 = a step failed, 2 = no failure but
# at least one step was skipped (the run is incomplete).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 2
RUN_ID="test-all-$(date +%Y%m%dT%H%M%S)"
readonly ROOT RUN_ID
readonly RUN_DIR="${ROOT}/evidence/${RUN_ID}"
readonly SUMMARY="${RUN_DIR}/summary.md"
readonly SQLITE_BUILD="${ROOT}/tools/build/sqlite-3.51.3/build"

if [[ "${EUID}" == 0 ]]; then
  echo 'Run as the normal developer user, not root: Cargo and the lab refuse root-owned state.' >&2
  exit 2
fi
# After `scripts/setup.sh` adds the user to plugdev, sessions started earlier lack the group
# until the next login. Re-run once under sg so that /dev/ublk-control is accessible.
if [[ -z "${TEST_ALL_REEXEC:-}" ]] &&
  id -nG "${USER:-$(id -un)}" | tr ' ' '\n' | grep -qx plugdev &&
  ! id -nG | tr ' ' '\n' | grep -qx plugdev; then
  export TEST_ALL_REEXEC=1
  exec sg plugdev -c "$(printf '%q ' bash "${ROOT}/scripts/test-all.sh")"
fi
mkdir -p "${RUN_DIR}"
cd "${ROOT}" || exit 2

declare -a ROWS=() SKIPS=() FAILS=() NA=()
passed=0 failed=0 skipped=0

seconds_text() { printf '%dm%02ds' $(($1 / 60)) $(($1 % 60)); }

# Prints the number of tests a step reported, or "-" if its output has no count.
# The lab prints one "PASS" line per test; Cargo and unittest print totals.
count_tests() {
  local kind="$1" log="$2" n=""
  case "${kind}" in
    lab) n="$(grep -c '^PASS ' "${log}")" ;;
    totals) n="$(awk '/^test result:/ {s += $4} /^Ran [0-9]+ test/ {s += $2} END {print s + 0}' "${log}")" ;;
  esac
  [[ -n "${n}" && "${n}" != 0 ]] && printf '%s' "${n}" || printf -- '-'
}

# Prints the evidence paths a step announced, relative to the repository.
# Lab targets print "evidence: PATH"; the VM probe prints "PASS: PATH".
evidence_paths() {
  sed -n -e 's/^evidence: //p' -e 's|^PASS: \(/.*\)|\1|p' "$1" |
    sed -e "s|^${ROOT}/||" -e 's/.*/`&`/' | paste -sd ' ' -
}

skip_step() {
  local name="$1" rerun="$2" reason="$3"
  printf '%-18s SKIP  %s\n' "${name}" "${reason}"
  ROWS+=("| ${name} | SKIP | - | - | \`${rerun}\` | - |")
  SKIPS+=("- **${name}**: ${reason}")
  skipped=$((skipped + 1))
}

# Records a step that does not apply to this environment — e.g. lint on a cargo-less
# run-only guest, where the host runs it instead. Unlike a SKIP it signals no coverage
# gap, so it is shown (table + Not-applicable section) but does not make the verdict
# INCOMPLETE. A real gap (missing privilege, stale helper, …) still uses skip_step.
na_step() {
  local name="$1" rerun="$2" reason="$3"
  printf '%-18s N/A   %s\n' "${name}" "${reason}"
  ROWS+=("| ${name} | N/A | - | - | \`${rerun}\` | - |")
  NA+=("- **${name}**: ${reason}")
}

# run_step NAME TIMEOUT COUNT_KIND RERUN -- COMMAND...
# TIMEOUT is a backstop above the lab's own deadlines; it includes compilation.
run_step() {
  local name="$1" limit="$2" kind="$3" rerun="$4"
  shift 5
  local log="${RUN_DIR}/${name}.log" started status result elapsed
  printf '%-18s RUN   %s\n' "${name}" "${rerun}"
  started="$(date +%s)"
  timeout --kill-after=60s "${limit}" "$@" < /dev/null > "${log}" 2>&1
  status=$?
  elapsed=$(($(date +%s) - started))
  result=PASS
  if [[ "${status}" != 0 ]]; then
    result=FAIL
    [[ "${status}" == 124 ]] && result="FAIL (timeout ${limit})"
  fi
  local tests evidence
  tests="$(count_tests "${kind}" "${log}")"
  evidence="$(evidence_paths "${log}")"
  printf '%-18s %-5s %s, tests: %s\n' "${name}" "${result%% *}" "$(seconds_text "${elapsed}")" "${tests}"
  ROWS+=("| ${name} | ${result} | ${tests} | $(seconds_text "${elapsed}") | \`${rerun}\` | [log](${name}.log) ${evidence} |")
  if [[ "${result}" == PASS ]]; then
    passed=$((passed + 1))
    return 0
  fi
  failed=$((failed + 1))
  FAILS+=("### ${name}" "" "Log: \`evidence/${RUN_ID}/${name}.log\`" "" '```text' "$(tail -n 25 "${log}")" '```' "")
  return 1
}

# Runs a make preflight target; prints nothing on success, else its last lines.
preflight() {
  local target="$1" log="${RUN_DIR}/${1}.log"
  if timeout --kill-after=10s 600s make --no-print-directory "${target}" "${BIN_ARG[@]}" < /dev/null > "${log}" 2>&1; then
    return 0
  fi
  printf '`make %s` failed: %s (see %s.log)' "${target}" \
    "$(grep -v -e '^\s*$' -e '^make' "${log}" | tail -n 1)" "${target}"
  return 1
}

ublk_reason() {
  [[ -c /dev/ublk-control ]] || { printf '/dev/ublk-control missing. Fix: `sudo modprobe ublk_drv`'; return; }
  [[ -r /dev/ublk-control && -w /dev/ublk-control ]] || {
    printf 'no read/write access to /dev/ublk-control. Fix: README "Normal-user ublk setup"'; return; }
  command -v fio > /dev/null || printf 'fio not installed'
}

echo "Writing results to evidence/${RUN_ID}/"

# --- Prebuilt (clean-room) mode --------------------------------------------
# BLOCK_STORAGE_PREBUILT=1 (set by scripts/vm.sh for the guest) runs every Rust
# step from the host-built bundle in target/vm-bundle instead of cargo: the guest
# has no Rust toolchain and never invokes cargo or rustc (the Rust clean room).
# The flag is explicit - a leftover bundle directory never turns on prebuilt mode
# by itself, and the bundle must carry a STAMP matching this commit and tree
# state or the run is refused (review 2026-12-10: a native run once tested a
# stale bundle).
BUNDLE="${ROOT}/target/vm-bundle"
PREBUILT=0
if [[ "${BLOCK_STORAGE_PREBUILT:-}" == 1 ]]; then
  if [[ ! -x "${BUNDLE}/bin/debug/block-storage-lab" || ! -d "${BUNDLE}/testbins" ]]; then
    echo "BLOCK_STORAGE_PREBUILT=1 but ${BUNDLE} has no usable bundle; build it with scripts/vm-bundle.sh (make vm-test does)" >&2
    exit 2
  fi
  head_commit="$(git -C "${ROOT}" rev-parse HEAD 2>/dev/null || echo unknown)"
  if [[ -n "$(git -C "${ROOT}" status --porcelain --untracked-files=no 2>/dev/null)" ]]; then
    head_dirty=yes
  else
    head_dirty=no
  fi
  # shellcheck source=/dev/null
  [[ -f "${BUNDLE}/STAMP" ]] && . "${BUNDLE}/STAMP"
  if [[ "${VM_BUNDLE_COMMIT:-}" != "${head_commit}" || "${VM_BUNDLE_DIRTY:-}" != "${head_dirty}" ]]; then
    echo "refusing prebuilt run: bundle STAMP is ${VM_BUNDLE_COMMIT:-<missing>} dirty=${VM_BUNDLE_DIRTY:-<missing>}, tree is ${head_commit} dirty=${head_dirty}; rebuild the bundle (scripts/vm-bundle.sh)" >&2
    exit 2
  fi
  PREBUILT=1
  export BLOCK_STORAGE_TESTBINS_DIR="${BUNDLE}/testbins"
  export BLOCK_STORAGE_REPO="${ROOT}"
  # Integration tests find their sibling binaries (msfblkctl, msfblkd) through the
  # CARGO_BIN_EXE_* names, which cargo sets at compile time to host build paths.
  # The guest has no cargo and no host paths, so point the names at the staged
  # bundle binaries; the tests read them at runtime before the compile-time value.
  export CARGO_BIN_EXE_msfblkctl="${BUNDLE}/bin/debug/msfblkctl"
  export CARGO_BIN_EXE_msfblkd="${BUNDLE}/bin/release/msfblkd"
  echo "Prebuilt mode: running staged tests from ${BUNDLE} (no cargo in this run)"
fi

# BIN selects the Makefile's staged-bundle mode: empty = cargo build-and-run (a
# normal host checkout); the bundle path = the staged binaries (prebuilt mode).
# Every step below is one make invocation; the Makefile owns both modes.
BIN_VALUE=""
declare -a BIN_ARG=(BIN=)
if [[ "${PREBUILT}" == 1 ]]; then
  BIN_VALUE="${BUNDLE}"
  BIN_ARG=(BIN="${BUNDLE}")
fi

# 1. Unprivileged: no device, no mount, no sudo.
if [[ "${PREBUILT}" == 1 ]]; then
  na_step lint 'make lint (host)' 'lint is a host cargo step (fmt/clippy); `make vm-test` runs it on the host and records the result in the run evidence directory (host-lint.log, host-summary.md); the guest runs prebuilt tests only'
else
  run_step lint 30m none 'make lint' -- make --no-print-directory lint
fi
# make test keeps 15-second per-test and 55-second suite deadlines for the edit loop; slower
# hosts and VMs need a longer suite deadline. The sigkill checkpoint test honours the smoke
# plan's boundary selection (~7.4s), so the 15-second per-test deadline stays.
run_step unit 10m lab 'TEST_SUITE_SECONDS=300 make test' -- env TEST_SUITE_SECONDS=300 make --no-print-directory test "${BIN_ARG[@]}"
run_step blockcheck 10m totals 'make test-blockcheck-checker' -- make --no-print-directory test-blockcheck-checker "${BIN_ARG[@]}"
run_step python-tools 5m totals 'make test-python' -- make --no-print-directory test-python
run_step compaction-small 20m totals 'make test-compaction-small' -- make --no-print-directory test-compaction-small "${BIN_ARG[@]}"
# ADR-05 backing faults on regular files: model controls, descriptor survival,
# lost writeback (FSYNC-01), and a seeded fault plan that must replay to the same trace.
run_step fault-dst 10m totals 'make test-dst' -- make --no-print-directory test-dst "${BIN_ARG[@]}"
run_step fsync01 10m totals 'make test-fsync01' -- make --no-print-directory test-fsync01 "${BIN_ARG[@]}"
readonly SEED_DIR="${RUN_DIR}/fault-seed"
run_step fault-seed 10m totals 'make test-fault-seed SEED=42' -- bash -c '
  set -eu
  seed_dir="$1"; bin="$2"
  mkdir -p "${seed_dir}"
  make --no-print-directory test-fault-seed SEED=42 OUT="${seed_dir}/generated" BIN="${bin}"
  make --no-print-directory test-fault-seed PLAN="${seed_dir}/generated/plan.txt" OUT="${seed_dir}/replayed" BIN="${bin}"
  cmp "${seed_dir}/generated/trace.txt" "${seed_dir}/replayed/trace.txt" && echo "seed 42 replay: identical trace"' _ "${SEED_DIR}" "${BIN_VALUE}"
# ADR-05 fault lab: guest probe + engine checkpoint against ext4 on a dedicated second
# disk (qsd check_scratch rejects the root disk, so loopback-on-root cannot stand in).
# FAULT_LAB_DEVICE must be set explicitly (scripts/vm.sh sets it for the guest): this
# script never auto-detects a disk and never formats one. Lima formats its managed
# disks; on a native host, choosing a scratch filesystem is the operator's call
# (the Makefile test-fault rule).
fault_lab_skip=""
command -v fusermount3 > /dev/null || fault_lab_skip="fuse3 missing (no fusermount3); install fuse3"
command -v qemu-storage-daemon > /dev/null ||
  fault_lab_skip="${fault_lab_skip:+${fault_lab_skip}; }qemu-utils missing (no qemu-storage-daemon); install qemu-utils"
fault_lab_device="${FAULT_LAB_DEVICE:-}"
if [[ -n "${fault_lab_skip}" ]]; then
  skip_step fault-lab 'make test-fault' "${fault_lab_skip}"
elif [[ -z "${fault_lab_device}" ]]; then
  skip_step fault-lab 'make test-fault' 'FAULT_LAB_DEVICE not set; this script never picks or formats a disk - attach one (template additionalDisks) or set FAULT_LAB_DEVICE to your ext4 device'
elif ! sudo blkid "${fault_lab_device}" 2>/dev/null | grep -q 'TYPE="ext4"'; then
  skip_step fault-lab 'make test-fault' "${fault_lab_device} is not an ext4 device (or does not exist); format it yourself - this script does not mkfs - or point FAULT_LAB_DEVICE at an ext4 device"
else
  fl_mount="$(findmnt -rn -S "${fault_lab_device}" -o TARGET 2>/dev/null | head -1)"
  fl_unmount=0
  if [[ -z "${fl_mount}" ]]; then
    fl_mount=/mnt/msfblkdev-fault-scratch
    sudo mkdir -p "${fl_mount}"
    sudo mount "${fault_lab_device}" "${fl_mount}"
    fl_unmount=1
  fi
  readonly FL_SCRATCH="${fl_mount}/probe"
  sudo mkdir -p "${FL_SCRATCH}"
  sudo chown "$(id -u):$(id -g)" "${FL_SCRATCH}"
  run_step fault-lab 10m totals 'make test-fault SCRATCH=... DEVICE=...' -- \
    env SCRATCH="${FL_SCRATCH}" DEVICE="${fault_lab_device}" make --no-print-directory test-fault "${BIN_ARG[@]}"
  [[ "${fl_unmount}" == 1 ]] && sudo umount "${fl_mount}" 2> /dev/null || true
fi
run_step acceptance 75m lab 'make test-acceptance' -- make --no-print-directory test-acceptance "${BIN_ARG[@]}"

# 2. Live ublk devices.
reason="$(ublk_reason)"
if [[ -n "${reason}" ]]; then
  skip_step ublk-fio 'make test-ublk-fio' "${reason}"
  skip_step device-backing 'make test-device-backing' "${reason}"
else
  # Nested-ublk field test (BUG-1/BUG-4 regressions): the outer daemon serves a tmpfs file
  # as /dev/ublkbN and the inner daemon serves that; format refusal, blkdiscard segment
  # release, and msfblkctl check on the device. No root, no second disk.
  run_step ublk-fio 15m none 'make test-ublk-fio' -- make --no-print-directory test-ublk-fio "${BIN_ARG[@]}"
  run_step device-backing 15m none 'make test-device-backing' -- make --no-print-directory test-device-backing "${BIN_ARG[@]}"
fi

# 3. Live mounts through the installed sudo helper. Each preflight creates nothing.
ext4_reason="${reason}"; xfs_reason="${reason}"
[[ -z "${reason}" ]] && { ext4_reason="$(preflight check-ext4)"; xfs_reason="$(preflight check-xfs)"; }
if [[ -n "${ext4_reason}" ]]; then skip_step ext4 'make test-ext4' "${ext4_reason}"
else run_step ext4 15m none 'make test-ext4' -- make --no-print-directory test-ext4 "${BIN_ARG[@]}"; fi
if [[ -n "${xfs_reason}" ]]; then skip_step xfs 'make test-xfs' "${xfs_reason}"
else run_step xfs 15m none 'make test-xfs' -- make --no-print-directory test-xfs "${BIN_ARG[@]}"; fi

# 4. SQLite: standalone adapter probes, then the live filesystem matrices.
sqlite_reason=""
[[ -x "${SQLITE_BUILD}/sqlite3" ]] || sqlite_reason='SQLite tools not built. Fix: `make setup-sqlite`'
if [[ -n "${sqlite_reason}" ]]; then
  skip_step sqlite-standalone 'bash tools/sqlite/test-standalone.sh' "${sqlite_reason}"
else
  run_step sqlite-standalone 10m none 'bash tools/sqlite/test-standalone.sh' -- \
    bash tools/sqlite/test-standalone.sh "${RUN_DIR}/sqlite-standalone-detail.log"
fi
[[ -z "${sqlite_reason}" ]] && sqlite_reason="$(preflight check-sqlite)"
for step in sqlite-probe:test-sqlite:ext4 sqlite-ext4:test-sqlite-ext4:ext4 sqlite-xfs:test-sqlite-xfs:xfs; do
  IFS=: read -r name target filesystem <<< "${step}"
  reason="${sqlite_reason}"
  [[ -z "${reason}" && "${filesystem}" == ext4 ]] && reason="${ext4_reason}"
  [[ -z "${reason}" && "${filesystem}" == xfs ]] && reason="${xfs_reason}"
  if [[ -n "${reason}" ]]; then skip_step "${name}" "make ${target}" "${reason}"
  else run_step "${name}" 30m none "make ${target}" -- make --no-print-directory "${target}" "${BIN_ARG[@]}"; fi
done

# Disabled: the KVM guest boot probe (bash tools/vm/boot-probe.sh, ADR-10). It boots a tiny
# memory-bounded guest and checks that ublk_drv, ext4 and XFS load with swap off. It does not test
# this repository's code. It prepares the deferred comparison of this device against LVM thin
# provisioning (and LVM-VDO) inside memory-bounded VMs. Re-enable it with that comparison: today
# its image recipe accepts only host kernel 7.0.0-31-generic, so it skips on almost every host.

verdict=PASS
[[ "${skipped}" != 0 ]] && verdict=INCOMPLETE
[[ "${failed}" != 0 ]] && verdict=FAIL
dirty=no
[[ -n "$(git status --porcelain --untracked-files=no 2> /dev/null)" ]] && dirty=yes
{
  printf '# Test run %s\n\n' "${RUN_ID#test-all-}"
  printf -- '- Result: **%s**: %d passed, %d failed, %d skipped\n' "${verdict}" "${passed}" "${failed}" "${skipped}"
  printf -- '- Commit: `%s` (uncommitted changes: %s)\n' "$(git rev-parse --short HEAD 2> /dev/null)" "${dirty}"
  printf -- '- Host: %s, kernel %s, %s\n\n' "$(hostname)" "$(uname -r)" "$(uname -m)"
  printf '| Step | Result | Tests | Time | Rerun | Output |\n|---|---|---|---|---|---|\n'
  printf '%s\n' "${ROWS[@]}"
  if [[ "${#SKIPS[@]}" != 0 ]]; then printf '\n## Skipped\n\n'; printf '%s\n' "${SKIPS[@]}"; fi
  if [[ "${#NA[@]}" != 0 ]]; then printf '\n## Not applicable\n\n'; printf '%s\n' "${NA[@]}"; fi
  if [[ "${#FAILS[@]}" != 0 ]]; then printf '\n## Failed\n\n'; printf '%s\n' "${FAILS[@]}"; fi
} > "${SUMMARY}"

ln -sfn "${RUN_ID}" "${ROOT}/evidence/test-all-latest"
printf '\n%s: %d passed, %d failed, %d skipped\nSummary: %s\n' \
  "${verdict}" "${passed}" "${failed}" "${skipped}" "${SUMMARY#"${ROOT}"/}"
[[ "${verdict}" == PASS ]] && exit 0
[[ "${verdict}" == FAIL ]] && exit 1
exit 2
