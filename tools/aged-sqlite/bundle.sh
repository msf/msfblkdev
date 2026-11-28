#!/usr/bin/env bash
# Copies the small, reviewable part of one or more matrices' evidence into a directory you can
# commit, and writes one report.html there that compares them (report.py --matrix). Per run it
# copies run.log, summary.{json,md}, perf-report.out, blkctl-info-final.out, blkctl.jsonl,
# blkctl/<phase>.txt, the per-second latency series and observe/<phase>/summary.json, plus
# observe/<phase>/iostat.txt for fio. perf.data and the other raw tool output stay in evidence/,
# which Git ignores.
#
# usage: tools/aged-sqlite/bundle.sh <destination dir> LABEL=<matrix evidence dir> [LABEL=DIR ...]
#
# LABEL is the daemon version, such as v2.4; the first is vA. A label may repeat to merge several
# matrices of one version. Each matrix lands in <destination>/<label>-<matrix dir name>/.
set -euo pipefail

usage() { echo "usage: $0 <destination dir> LABEL=<matrix evidence dir> [LABEL=DIR ...]" >&2; exit 2; }
[[ $# -ge 2 ]] || usage
readonly DEST="$1"
shift
[[ ! -e "${DEST}" ]] || { echo "${DEST} exists; choose a new directory" >&2; exit 1; }
for source in "$@"; do
  [[ "${source}" == *=* && -f "${source#*=}/matrix.json" ]] || { echo "${source}: not LABEL=<matrix dir>" >&2; usage; }
done

copy_run() {
  local run="$1" target="$2"
  mkdir -p "${target}"
  for file in run.log summary.json summary.md perf-report.out blkctl-info-final.out blkctl.jsonl "${run}"/*-series.csv; do
    file="$(basename "${file}")"
    if [[ -f "${run}/${file}" ]]; then cp "${run}/${file}" "${target}/"; fi
  done
  if [[ -d "${run}/blkctl" ]]; then cp -r "${run}/blkctl" "${target}/"; fi
  for phase_dir in "${run}"/observe/*/; do
    [[ -d "${phase_dir}" ]] || continue
    phase="$(basename "${phase_dir}")"
    mkdir -p "${target}/observe/${phase}"
    cp "${phase_dir}/summary.json" "${target}/observe/${phase}/" 2>/dev/null || true
    # The report reads iostat only for clients without a per-second series (fio).
    if ! compgen -G "${run}/*-series.csv" >/dev/null && [[ -f "${phase_dir}/iostat.txt" ]]; then
      cp "${phase_dir}/iostat.txt" "${target}/observe/${phase}/"
    fi
  done
}

report_args=()
for source in "$@"; do
  label="${source%%=*}" matrix="${source#*=}"
  copy="${DEST}/${label}-$(basename "${matrix}")"
  mkdir -p "${copy}/runs"
  cp "${matrix}/matrix.json" "${copy}/"
  for run in "${matrix}"/runs/*/; do
    copy_run "${run%/}" "${copy}/runs/$(basename "${run}")"
  done
  report_args+=(--matrix "${label}=${copy}")
done
python3 -B "$(dirname "$0")/report.py" "${DEST}" "${report_args[@]}" >/dev/null
du -sh "${DEST}"
