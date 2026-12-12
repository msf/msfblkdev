#!/usr/bin/env bash
# Runs the setup and the full test suite inside a disposable Lima VM (Debian 13).
# Works on macOS (VZ) and Linux (QEMU with KVM). Usage: scripts/vm.sh setup|test|shell|delete
# VM_NAME selects the instance (default msfblkdev).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 2
readonly ROOT
readonly NAME="${VM_NAME:-msfblkdev}"
readonly TEMPLATE="${ROOT}/tools/vm/lima-debian13.yaml"
# Repository path inside the guest, on the guest's own disk. The guest shell expands the tilde.
# shellcheck disable=SC2088
readonly GUEST_REPO='~/msfblkdev'

fail() { printf 'vm: %s\n' "$*" >&2; exit 1; }

command -v limactl > /dev/null ||
  fail 'limactl not found. Install Lima: https://lima-vm.io/docs/installation/ (macOS: brew install lima)'

guest() { limactl shell --workdir / "${NAME}" -- bash -lc "$1"; }

vm_status() { limactl list --format '{{.Status}}' "${NAME}" 2> /dev/null || true; }

ensure_running() {
  case "$(vm_status)" in
    Running) ;;
    Stopped) limactl start --tty=false "${NAME}" ;;
    '') limactl start --tty=false --name="${NAME}" "${TEMPLATE}" ;;
    *) fail "instance ${NAME} is $(vm_status); inspect it with limactl list" ;;
  esac
}

# Sends the history as a bundle (the lab records the commit in its evidence), then copies
# tracked and untracked, non-ignored files over it, so uncommitted changes are tested too.
# Ignored build output (rust/target, tools/build, ublksrv) stays on the host.
sync_repo() {
  echo "Copying the repository to ${NAME}:${GUEST_REPO}"
  git -C "${ROOT}" bundle create - HEAD 2> /dev/null |
    guest "cat > /tmp/repo.bundle && mkdir -p ${GUEST_REPO} && cd ${GUEST_REPO} &&
      { [ -d .git ] || git init --quiet; } && git fetch --quiet /tmp/repo.bundle HEAD &&
      git reset --quiet --hard FETCH_HEAD && rm /tmp/repo.bundle"
  (
    cd "${ROOT}"
    git ls-files -z --cached --others --exclude-standard |
      while IFS= read -r -d '' path; do [[ -e "${path}" ]] && printf '%s\0' "${path}"; done |
      tar --null -T - -czf -
  ) | guest "mkdir -p ${GUEST_REPO} && tar -xzf - -C ${GUEST_REPO}"
}

# Builds every test binary and test executable on the host — the only build
# environment — and stages them under target/vm-bundle for the guest. The guest
# has no Rust toolchain: it never invokes cargo or rustc (the Rust clean room).
build_bundle() {
  echo "Building the test bundle on the host"
  bash "${ROOT}/scripts/vm-bundle.sh" > /dev/null || fail 'scripts/vm-bundle.sh failed'
}

# lint is the host's job: the run-only guest has no cargo by design. Run fmt/clippy
# here (the build environment) so `make vm-test` still covers it, fail fast before
# any VM work, and record the result in the run's evidence directory — the guest
# summary alone would mark lint N/A with no host proof (review 2026-12-10).
lint_host() {
  local log="$1"
  echo "Linting on the host (fmt + clippy)"
  printf '# Host lint: make lint (cargo fmt --check + clippy -D warnings, both feature sets)\n\n' > "${log}"
  make --no-print-directory -C "${ROOT}" lint >> "${log}" 2>&1 ||
    fail "make lint failed on the host (see ${log#"${ROOT}"/})"
}

# Doc tests need rustdoc, which compiles documentation examples on the fly — they
# cannot ship as prebuilt binaries, so the run-only guest skips them (the suite
# prints "[doc] skipped"). Run them here on the host so `make vm-test` covers them
# too, and record the result in the run's evidence directory.
doc_tests_host() {
  local log="$1"
  echo "Running doc tests on the host"
  printf '# Host doc tests: cargo test --quiet --doc --features lab\n\n' > "${log}"
  (cd "${ROOT}/rust" && cargo test --quiet --doc --features lab) >> "${log}" 2>&1 ||
    fail "host doc tests failed (see ${log#"${ROOT}"/})"
}

# Copies the host-built bundle into the guest repo so test-all.sh runs it in
# prebuilt mode. target/ is git-ignored, so sync_repo never carries it.
sync_bundle() {
  [[ -d "${ROOT}/target/vm-bundle" ]] || fail 'target/vm-bundle missing; build it first'
  echo "Copying the test bundle to ${NAME}:${GUEST_REPO}/target/vm-bundle"
  tar czf - -C "${ROOT}/target" vm-bundle |
    guest "mkdir -p ${GUEST_REPO}/target && rm -rf ${GUEST_REPO}/target/vm-bundle && tar xzf - -C ${GUEST_REPO}/target"
}

vm_setup() {
  ensure_running
  sync_repo
  guest "cd ${GUEST_REPO} && YES=1 bash scripts/setup.sh"
}

# Copies every evidence file the run created into evidence/vm-test-<name>-<time>/ on the host.
vm_test() {
  local stamp results status=0
  stamp="$(date +%Y%m%dT%H%M%S)"
  results="${ROOT}/evidence/vm-test-${NAME}-${stamp}"
  mkdir -p "${results}"
  lint_host "${results}/host-lint.log"
  doc_tests_host "${results}/host-doc-tests.log"
  ensure_running
  build_bundle
  sync_repo
  sync_bundle
  # Keep the privileged mount helper byte-identical to the bundle the tests run, so
  # the ext4/xfs/sqlite preflight gate matches in the run-only guest. Use the
  # guest-expanded $PWD (absolute) because the tilde in GUEST_REPO would not expand
  # inside the quoted env assignment.
  guest "cd ${GUEST_REPO} && sudo BLOCK_STORAGE_HELPER_BINARY=\"\$PWD/target/vm-bundle/bin/debug/block-storage-mount\" bash scripts/install-ext4-helper.sh"
  guest "touch /tmp/vm-test-start" > /dev/null
  # BLOCK_STORAGE_PREBUILT=1: the guest runs the staged bundle, never cargo.
  # FAULT_LAB_DEVICE: /dev/vdb1 in the guest is the template's own fault-scratch
  # disk (Lima formats and mounts it); test-all.sh never auto-detects a disk.
  guest "cd ${GUEST_REPO} && BLOCK_STORAGE_PREBUILT=1 FAULT_LAB_DEVICE=/dev/vdb1 make --no-print-directory test-all" || status=$?
  guest "cd ${GUEST_REPO}/evidence && find . -newer /tmp/vm-test-start \\( -type f -o -type l \\) -print0 |
    tar --null -T - -czf -" | tar -xzf - -C "${results}"
  ln -sfn "vm-test-${NAME}-${stamp}" "${ROOT}/evidence/vm-latest"
  # Record the host-side results next to the guest evidence, so the evidence
  # directory shows the lint/doc coverage the guest summary cannot (review 2026-12-10).
  {
    printf '# VM test run %s\n\n' "${stamp}"
    printf -- '- Host lint: **pass** (`make lint`; log: `host-lint.log`)\n'
    printf -- '- Host doc tests: **pass** (`cargo test --doc --features lab`; log: `host-doc-tests.log`)\n'
    printf -- '- Toolchain: %s (pinned by rust/rust-toolchain.toml)\n' \
      "$(cd "${ROOT}/rust" && rustc -V 2>/dev/null || echo unknown)"
    printf -- '- Guest suite exit: %d (`test-all-latest/summary.md`)\n' "${status}"
  } > "${results}/host-summary.md"
  printf '\nVM results: %s\nSummary:    evidence/vm-latest/test-all-latest/summary.md\n' "${results#"${ROOT}"/}"
  return "${status}"
}

case "${1:-}" in
  setup) vm_setup ;;
  test) vm_test ;;
  shell) ensure_running && limactl shell "${NAME}" ;;
  delete) limactl delete --force "${NAME}" ;;
  *) fail 'usage: scripts/vm.sh setup|test|shell|delete' ;;
esac
