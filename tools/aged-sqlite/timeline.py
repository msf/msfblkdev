"""How each run evolves: throughput and latency over time, and the backing's msfblkctl state per phase.

Reads only files a run already wrote:
- YCSB clients: <phase>-series.csv, one row per second and operation type (go-ycsb timestamps).
- fio: observe/<phase>/iostat.txt, the 1-second device view of ublkbN (fio keeps no per-second log).
- blkctl.jsonl: the parsed `msfblkctl info --blocks` after the load and after each window.

The time axis starts at the first aging phase (calibration). The load is left out: it inserts
data and is not part of the steady state that the windows measure.
"""

from __future__ import annotations

import csv
import html
import json
import re
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

BUCKET_SECONDS = 10
BLOCK_BYTES = 4096
MIB = 1 << 20
WIDTH, HEIGHT, LEFT, RIGHT, TOP, BOTTOM = 420, 220, 58, 10, 26, 30


@dataclass(frozen=True)
class Series:
    """One run's line: x in seconds since aging started, y in the chart's unit."""

    label: str
    color: str
    points: list[tuple[float, float]]
    dash: str = ""  # SVG stroke-dasharray; empty for a solid line


def aging_phases(run_dir: Path) -> list[str]:
    phases = sorted(path.name.removesuffix("-series.csv") for path in run_dir.glob("window-*-series.csv"))
    if not phases:
        phases = sorted(path.name for path in (run_dir / "observe").glob("window-*"))
    return ["calibration", *phases]


def ycsb_seconds(run_dir: Path, write_operation: str) -> list[tuple[int, float, float | None]]:
    """(second, operations, write p99 µs) per second of the aging phases."""
    rows: dict[int, list[float | None]] = {}
    for phase in aging_phases(run_dir):
        path = run_dir / f"{phase}-series.csv"
        if not path.exists():
            continue
        with open(path, newline="") as source:
            for row in csv.DictReader(source):
                entry = rows.setdefault(int(row["second"]), [0.0, None])
                if row["operation"] == "TOTAL":
                    entry[0] = float(row["count"])
                elif row["operation"] == write_operation:
                    entry[1] = float(row["p99_us"])
    return [(second, ops, p99) for second, (ops, p99) in sorted(rows.items())]


def iostat_seconds(run_dir: Path) -> list[tuple[int, float, float | None]]:
    """(second, writes/s, mean write latency µs) of the ublk device, from iostat -t output."""
    samples = []
    for phase in aging_phases(run_dir):
        path = run_dir / "observe" / phase / "iostat.txt"
        if not path.exists():
            continue
        second, columns = None, []
        for line in path.read_text().splitlines():
            fields = line.split()
            if re.match(r"^\d{4}-\d\d-\d\dT", line):
                second = int(datetime.fromisoformat(line.strip()).timestamp())
            elif fields and fields[0] == "Device":
                columns = fields
            elif fields and fields[0].startswith("ublkb") and second is not None and columns:
                value = dict(zip(columns, fields, strict=True))
                writes = float(value["w/s"].replace(",", "."))
                await_ms = float(value["w_await"].replace(",", "."))
                samples.append((second, writes, await_ms * 1000 if writes else None))
    return samples


def bucketed(samples: list[tuple[int, float, float | None]]) -> tuple[list, list]:
    """Mean throughput and mean latency per BUCKET_SECONDS, with x relative to the first sample."""
    if not samples:
        return [], []
    start = samples[0][0]
    buckets: dict[int, list[tuple[float, float | None]]] = {}
    for second, rate, latency in samples:
        buckets.setdefault((second - start) // BUCKET_SECONDS, []).append((rate, latency))
    rates, latencies = [], []
    for index, values in sorted(buckets.items()):
        x = index * BUCKET_SECONDS / 60
        rates.append((x, sum(v[0] for v in values) / len(values)))
        present = [v[1] for v in values if v[1] is not None]
        if present:
            latencies.append((x, sum(present) / len(present)))
    return rates, latencies


def axis_number(value: float) -> str:
    return f"{value:,.0f}" if value >= 100 else f"{value:.1f}"


def line_chart(title: str, unit: str, series: list[Series], x_unit: str = "min",
               x_ticks: list[float] | None = None) -> str:
    """Lines over a time axis (x_unit "min"), a phase axis, or the given x_ticks."""
    points = [p for s in series for p in s.points]
    if not points:
        return ""
    x_min = min(x_ticks) if x_ticks else 0
    x_max = (max(x_ticks) if x_ticks else max(x for x, _ in points)) or 1
    x_span = (x_max - x_min) or 1
    y_max = max(y for _, y in points) * 1.1 or 1
    plot_w, plot_h = WIDTH - LEFT - RIGHT, HEIGHT - TOP - BOTTOM

    def xy(x: float, y: float) -> str:
        return f"{LEFT + plot_w * (x - x_min) / x_span:.1f},{TOP + plot_h * (1 - y / y_max):.1f}"

    parts = [f'<svg viewBox="0 0 {WIDTH} {HEIGHT}" role="img" aria-label="{html.escape(title)}">',
             f'<text x="{LEFT}" y="16" class="title">{html.escape(title)} ({html.escape(unit)})</text>']
    for tick in range(5):
        y = TOP + plot_h * (1 - tick / 4)
        parts.append(f'<line x1="{LEFT}" x2="{WIDTH - RIGHT}" y1="{y:.1f}" y2="{y:.1f}" class="grid"/>'
                     f'<text x="{LEFT - 5}" y="{y + 4:.1f}" class="tick" text-anchor="end">'
                     f'{axis_number(y_max * tick / 4)}</text>')
    # Phase axes (x_unit names phases) get one tick per phase; time axes get five.
    if not x_ticks:
        x_ticks = range(int(x_max) + 1) if x_unit != "min" else [x_max * tick / 4 for tick in range(5)]
    for value in x_ticks:
        x = LEFT + plot_w * (value - x_min) / x_span
        parts.append(f'<text x="{x:.1f}" y="{HEIGHT - 12}" class="tick" text-anchor="middle">'
                     f'{axis_number(value) if x_unit == "min" else value}</text>')
    parts.append(f'<text x="{WIDTH - RIGHT}" y="{HEIGHT - 1}" class="tick" text-anchor="end">{x_unit}</text>')
    for line in series:
        if len(line.points) < 2:
            continue
        path = " ".join(xy(x, y) for x, y in line.points)
        dash = f' stroke-dasharray="{line.dash}"' if line.dash else ""
        parts.append(f'<polyline points="{path}" fill="none" stroke="{line.color}" stroke-width="1.4" '
                     f'stroke-opacity="0.8"{dash}><title>{html.escape(line.label)}</title></polyline>')
    parts.append("</svg>")
    return "".join(parts)


def blkctl_snapshots(run_dir: Path) -> list[dict]:
    path = run_dir / "blkctl.jsonl"
    if not path.exists():
        return []
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def run_lines(run: dict, client: str) -> tuple[Series, Series, Series, Series]:
    """One run's four lines. `run` has dir, label, color, dash and write_operation."""
    run_dir, label, color, dash = run["dir"], run["label"], run["color"], run.get("dash", "")
    if client == "fio":
        rates, latencies = bucketed(iostat_seconds(run_dir))
    else:
        rates, latencies = bucketed(ycsb_seconds(run_dir, run["write_operation"]))
    snapshots = [s for s in blkctl_snapshots(run_dir) if s.get("blkctl")]
    dead = [(i, s["blkctl"]["dead"] * BLOCK_BYTES / MIB) for i, s in enumerate(snapshots)]
    free = [(i, s["blkctl"]["free"] * BLOCK_BYTES / MIB) for i, s in enumerate(snapshots)]
    return (Series(label, color, rates, dash), Series(label, color, latencies, dash),
            Series(label, color, dead, dash), Series(label, color, free, dash))


def section(runs: list[dict], client: str) -> str:
    """Charts for one benchmark: one line per run; the caller picks its color and dash."""
    lines = [run_lines(run, client) for run in runs]
    if client == "fio":
        titles = ("Device writes/s over time, ublkb0 (iostat)", "writes/s",
                  "Mean device write latency over time (iostat w_await)", "µs")
    else:
        titles = ("Throughput over time", "ops/s", "Write p99 over time (mean of per-second p99)", "µs")
    charts = [line_chart(titles[0], f"{titles[1]}, {BUCKET_SECONDS} s mean", [run[0] for run in lines]),
              line_chart(titles[2], titles[3], [run[1] for run in lines]),
              line_chart("Dead space after each phase (msfblkctl)", "MiB", [run[2] for run in lines],
                         "phase: 0 load, 1 calibration, 2+ windows"),
              line_chart("Free space after each phase (msfblkctl)", "MiB", [run[3] for run in lines],
                         "phase: 0 load, 1 calibration, 2+ windows")]
    links = "".join(blkctl_links(run) for run in runs)
    return (f'<h3>How the runs evolve</h3><div class=charts>{"".join(f"<div>{c}</div>" for c in charts if c)}'
            f"</div><details><summary>msfblkctl snapshots per run</summary><table>"
            f"<tr><th>Run</th><th>After each phase</th><th>Closed backing</th></tr>{links}</table></details>")


def blkctl_links(run: dict) -> str:
    base = run["href"]
    phases = [path.stem for path in sorted((run["dir"] / "blkctl").glob("*.txt"))]
    order = {name: i for i, name in enumerate(["load", "calibration"])}
    phases.sort(key=lambda name: (order.get(name, 2), name))
    snapshots = " · ".join(f'<a href="{base}/blkctl/{p}.txt">{p}</a>' for p in phases)
    final = f'<a href="{base}/blkctl-info-final.out">info --segments</a>'
    return f"<tr><th>{html.escape(run['label'])}</th><td>{snapshots}</td><td>{final}</td></tr>"
