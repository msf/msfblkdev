#!/usr/bin/env bash
# Runs the version-comparison set of the aged matrix for one daemon build, or for the baseline.
#
#   compare.sh <out dir> <msfblkd> <msfblkctl> <daemon commit>   our daemon on the raw LV
#   compare.sh <out dir> --baseline                              LVM thin on dm-integrity
#
# The set (docs/BENCHMARKING.md#version-comparison-set): sqlite-a, rocksdb-a, pgbench,
# fio-uniform-90 and fio-uniform, one run each with at least 15 minutes of aging. Set BENCHMARKS to
# run a subset. The binaries are copied into <out dir>/bin first, so a rebuild of the worktree can't
# replace them during the matrix. The run can't start while a build or another benchmark runs, and
# the host can't suspend during it. CPU_CHECK, a measured clock check, runs before each run.
set -euo pipefail

readonly HERE="$(cd "$(dirname "$0")" && pwd)"
readonly CORE="sqlite-a rocksdb-a pgbench fio-uniform-90 fio-uniform"
readonly BENCHMARKS="${BENCHMARKS:-${CORE}}"
readonly CPU_CHECK="${CPU_CHECK:-${HOME}/bin/cpu-fixed verify 0 1 2 3 4 5 6 7 12 13 14 15}"
readonly COMMON=(--repeats 1 --run-arg=--perf --run-arg=--min-minutes=15 --run-arg=--max-multiple=40)

usage() { echo "usage: $0 <out dir> <msfblkd> <msfblkctl> <daemon commit> | $0 <out dir> --baseline" >&2; exit 2; }

[[ $# -ge 2 ]] || usage
readonly OUT="$1"
if pgrep -f 'run.py|matrix.py|fio |cargo|ab-dirty' >/dev/null; then
  echo "the host is busy; stop these first:" >&2
  pgrep -af 'run.py|matrix.py|fio |cargo|ab-dirty' >&2
  exit 1
fi
${CPU_CHECK} >/dev/null || { echo "the measured clock check failed: ${CPU_CHECK}" >&2; exit 1; }

if [[ "$2" == --baseline ]]; then
  [[ $# -eq 2 ]] || usage
  target=(--variants thin-integ-xfs thin-integ-raw)
else
  [[ $# -eq 4 ]] || usage
  mkdir -p "${OUT}/bin"
  cp "$2" "${OUT}/bin/msfblkd"
  cp "$3" "${OUT}/bin/msfblkctl"
  target=(--variants raw-lv --daemon "${OUT}/bin/msfblkd" --msfblkctl "${OUT}/bin/msfblkctl" --daemon-commit "$4")
fi

# shellcheck disable=SC2086 # BENCHMARKS is a space-separated list
exec systemd-inhibit --what=sleep:idle:handle-lid-switch --who=msfblk-bench --why="aged matrix ${OUT}" \
  python3 -B "${HERE}/matrix.py" --out "${OUT}" --pre-run "${CPU_CHECK}" "${target[@]}" \
  --benchmarks ${BENCHMARKS} "${COMMON[@]}"
