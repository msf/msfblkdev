#!/usr/bin/env bash
# Copies the small, reviewable part of a matrix's evidence into a directory you can commit, and
# writes its report.html there. Per run it copies summary.{json,md}, perf-report.out,
# blkctl-info-final.out, blkctl.jsonl, blkctl/<phase>.txt, the per-second latency series and
# observe/<phase>/summary.json, plus observe/<phase>/iostat.txt for fio. perf.data and the other
# raw tool output stay in evidence/, which Git ignores.
#
# usage: tools/aged-sqlite/bundle.sh <matrix evidence dir> <destination dir>
set -euo pipefail

[[ $# -eq 2 ]] || { echo "usage: $0 <matrix evidence dir> <destination dir>" >&2; exit 2; }
readonly SOURCE="$1" DEST="$2"
[[ -f "${SOURCE}/matrix.json" && -f "${SOURCE}/report.html" ]] ||
  { echo "${SOURCE} has no matrix.json and report.html" >&2; exit 1; }
[[ ! -e "${DEST}" ]] || { echo "${DEST} exists; choose a new directory" >&2; exit 1; }

mkdir -p "${DEST}/runs"
cp "${SOURCE}/matrix.json" "${DEST}/"
for run in "${SOURCE}"/runs/*/; do
  name="$(basename "${run}")"
  mkdir -p "${DEST}/runs/${name}"
  for file in summary.json summary.md perf-report.out blkctl-info-final.out blkctl.jsonl "${run}"/*-series.csv; do
    file="$(basename "${file}")"
    if [[ -f "${run}/${file}" ]]; then cp "${run}/${file}" "${DEST}/runs/${name}/"; fi
  done
  if [[ -d "${run}/blkctl" ]]; then cp -r "${run}/blkctl" "${DEST}/runs/${name}/"; fi
  for phase_dir in "${run}"/observe/*/; do
    [[ -d "${phase_dir}" ]] || continue
    phase="$(basename "${phase_dir}")"
    mkdir -p "${DEST}/runs/${name}/observe/${phase}"
    cp "${phase_dir}/summary.json" "${DEST}/runs/${name}/observe/${phase}/" 2>/dev/null || true
    # The report reads iostat only for clients without a per-second series (fio).
    if ! compgen -G "${run}/*-series.csv" >/dev/null && [[ -f "${phase_dir}/iostat.txt" ]]; then
      cp "${phase_dir}/iostat.txt" "${DEST}/runs/${name}/observe/${phase}/"
    fi
  done
done
python3 -B "$(dirname "$0")/report.py" "${DEST}" >/dev/null
du -sh "${DEST}"
