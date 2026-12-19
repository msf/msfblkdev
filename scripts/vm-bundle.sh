#!/usr/bin/env bash
# Builds the run-only test bundle on the HOST: every binary and test executable
# the guest needs, so the VM never invokes cargo. Staged under target/vm-bundle/.
#
# Layout:
#   bin/debug/      msfblkd msfblkctl block-storage-mount block-storage-lab(lab) adr05-engine
#   bin/release/    msfblkd msfblkctl
#   bin/failpoints/ msfblkd block-storage-lab   (test-failpoints,lab)
#   testbins/       library binary lab mount-helper msfblkctl msfblkctl-cli compaction-small blockcheck
#   STAMP           source commit + dirty flag, so test-all.sh can refuse stale binaries
#
# The doc-test group is intentionally absent: rustdoc compiles examples on the fly
# and cannot ship as a binary, so doc tests run on the host (see test-all.sh lint step).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUNDLE="${ROOT}/target/vm-bundle"
cd "${ROOT}/rust"

rm -rf "${BUNDLE}"
mkdir -p "${BUNDLE}/bin/debug" "${BUNDLE}/bin/release" "${BUNDLE}/bin/failpoints" "${BUNDLE}/testbins"

# Collect the executable path a `cargo test --no-run` invocation produced.
# cargo prints `Executable <kind> <src> (<path>)`; grab the path in parentheses.
collect_testbin() {
  local label="$1"; shift
  local out path
  out="$("$@" 2>&1)" || { echo "  !! $label: build failed" >&2; echo "$out" | tail -5 >&2; return 1; }
  path="$(printf '%s\n' "${out}" | grep -m1 'Executable' | sed -E 's/.*\(([^)]*)\).*/\1/')"
  if [[ -z "${path}" || ! -f "${path}" ]]; then
    echo "  !! $label: no executable found in output" >&2; return 1
  fi
  cp "${path}" "${BUNDLE}/testbins/${label}"
  echo "  testbins/${label} <- ${path}"
}

echo "== app binaries =="
cargo build --quiet --locked --bin msfblkd --bin msfblkctl --bin block-storage-mount
cargo build --quiet --locked --features lab --bin block-storage-lab
cargo build --quiet --locked --example adr05-engine
cp target/debug/msfblkd             "${BUNDLE}/bin/debug/"
cp target/debug/msfblkctl           "${BUNDLE}/bin/debug/"
cp target/debug/block-storage-mount "${BUNDLE}/bin/debug/"
cp target/debug/block-storage-lab   "${BUNDLE}/bin/debug/"
cp target/debug/examples/adr05-engine "${BUNDLE}/bin/debug/"

cargo build --quiet --locked --release --bin msfblkd --bin msfblkctl
cp target/release/msfblkd   "${BUNDLE}/bin/release/"
cp target/release/msfblkctl "${BUNDLE}/bin/release/"

# Separate target-dir so the failpoints variant does not clobber target/debug/.
cargo build --quiet --locked --features test-failpoints,lab --target-dir target/failpoints \
  --bin msfblkd --bin block-storage-lab
cp target/failpoints/debug/msfblkd         "${BUNDLE}/bin/failpoints/msfblkd"
cp target/failpoints/debug/block-storage-lab "${BUNDLE}/bin/failpoints/block-storage-lab"

echo "== test executables (6 suite groups + compaction-small + blockcheck; doc excluded) =="
collect_testbin library         cargo test --locked --no-run --lib
collect_testbin binary          cargo test --locked --no-run --bin=msfblkd
collect_testbin lab             cargo test --locked --no-run --features lab --bin=block-storage-lab
collect_testbin mount-helper    cargo test --locked --no-run --bin=block-storage-mount
collect_testbin msfblkctl       cargo test --locked --no-run --bin=msfblkctl
collect_testbin msfblkctl-cli   cargo test --locked --no-run --test=msfblkctl
collect_testbin compaction-small cargo test --locked --no-run --release --test=compaction_small
collect_testbin blockcheck      cargo test --locked --no-run --manifest-path "${ROOT}/tools/blockcheck/Cargo.toml"

echo "== suite-group coverage (rust/src/bin/block-storage-lab/suite.rs GROUPS) =="
# The guest's suite.rs runs testbins/<label> for every group it enumerates (doc
# excepted: rustdoc compiles on the fly and runs on the host). Fail here when a
# group has no testbin, so the two lists cannot drift silently (review 2026-12-10).
while IFS= read -r label; do
  if [[ -f "${BUNDLE}/testbins/${label}" ]]; then
    echo "  ${label}"
  else
    echo "  !! suite.rs group '${label}' has no testbin in the bundle" >&2
    exit 1
  fi
done < <(sed -nE 's/^[[:space:]]*label:[[:space:]]*"([a-z0-9-]+)".*/\1/p' \
  "${ROOT}/rust/src/bin/block-storage-lab/suite.rs" | grep -vx doc)

echo "== strip debug symbols (test names live in harness metadata, not dwarf) =="
# Failures are visible, not swallowed (review 2026-12-10). Strip is an
# optimization: a failure is reported but does not kill the bundle.
find "${BUNDLE}/bin" "${BUNDLE}/testbins" -type f -exec strip -s {} + ||
  echo "  !! strip failed (see above); bundle binaries keep their debug symbols" >&2

echo "== freshness stamp =="
# Record the tree state this bundle was built from so test-all.sh can refuse to
# run binaries whose commit differs from HEAD (review 2026-12-10: a leftover
# bundle silently tested stale code).
vm_bundle_commit="$(git -C "${ROOT}" rev-parse HEAD 2> /dev/null || echo unknown)"
if [[ -n "$(git -C "${ROOT}" status --porcelain --untracked-files=no 2> /dev/null)" ]]; then
  vm_bundle_dirty=yes
else
  vm_bundle_dirty=no
fi
{
  echo "# Generated by scripts/vm-bundle.sh — source this to check bundle freshness."
  echo "VM_BUNDLE_COMMIT='${vm_bundle_commit}'"
  echo "VM_BUNDLE_DIRTY='${vm_bundle_dirty}'"
  echo "VM_BUNDLE_BUILT='$(date -u +%Y-%m-%dT%H:%M:%SZ)'"
} > "${BUNDLE}/STAMP"
echo "  STAMP ${vm_bundle_commit:0:9} dirty=${vm_bundle_dirty}"

echo
echo "bundle staged at ${BUNDLE}"
du -sh "${BUNDLE}"
echo "testbins: $(ls "${BUNDLE}/testbins" | tr '\n' ' ')"
echo "bin/debug: $(ls "${BUNDLE}/bin/debug" | tr '\n' ' ')"