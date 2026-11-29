#!/usr/bin/env python3
"""Writes report.html for one or more aged-workload matrices: tables and charts per benchmark.

Usage:
  report.py <matrix-dir>                                    one matrix, report in that directory
  report.py <out-dir> --matrix LABEL=DIR [--matrix LABEL=DIR ...]

With --matrix, every LABEL is a version of our daemon, such as v2.4. A label may repeat to merge
several matrices of one version. Rows are (stack, version) for our stacks. A baseline stack
(thin*, plain*) doesn't depend on our version: it appears once, from the last matrix that has it.
The first label is vA: every other version's cell shows its change against vA.

A run's value for each measure comes from its last two windows, which the stop rule judged steady
or which ended the run. A cell shows the median over the passing runs and the min-max range; for
a single run, the range is over its steady windows.
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import shlex
import statistics
from dataclasses import dataclass
from pathlib import Path

import timeline

STEADY_WINDOWS = 2
# Matrices from before the client dimension: SQLite YCSB only, named variant-workload-rN.
LEGACY_WRITE_OPERATION = {"a": "UPDATE", "f": "READ_MODIFY_WRITE"}
LEGACY_BENCHMARKS = {"a": "sqlite-a", "f": "sqlite-f"}
COLORS = ["#4269d0", "#efb118", "#ff725c", "#6cc5b0", "#3ca951", "#ff8ab7", "#a463f2", "#97bbf5"]
# Version order -> line dash and bar opacity: vA dashed and pale, the newest solid.
DASHES = ["6 3", "2 2", ""]
FIO_FILL = re.compile(r"^fio-uniform(?:-(\d+))?$")


@dataclass(frozen=True)
class Measure:
    key: str
    title: str
    unit: str
    better: str  # "higher" or "lower"
    whole_run: bool = False  # from the daemon's shutdown totals, not the steady windows


MEASURES = [
    Measure("tps", "Throughput", "units/s", "higher"),
    Measure("tps_wall", "Throughput over each window's wall time (client start, close, latency parsing)", "units/s",
            "higher"),
    Measure("write_p50", "Write latency p50", "µs", "lower"),
    Measure("write_p99", "Write latency p99", "µs", "lower"),
    Measure("write_p999", "Write latency p99.9", "µs", "lower"),
    Measure("read_p99", "Read latency p99", "µs", "lower"),
    Measure("write_amplification", "Write amplification (medium / device)", "×", "lower"),
    Measure("daemon_cpu_us", "Daemon CPU per operation", "µs", "lower"),
    Measure("client_cpu_us", "Client CPU per operation", "µs", "lower"),
    Measure("pressure_steps_per_k", "Reclaim pressure steps per 1,000 user blocks (whole run)", "", "lower", True),
    Measure("checkpoints_per_freed", "Checkpoints per freed segment (whole run)", "", "lower", True),
]


# ---------------------------------------------------------------- per run


def steady_windows(summary: dict) -> list[dict]:
    windows = [phase for phase in summary["phases"] if phase["name"].startswith("window-")]
    return windows[-STEADY_WINDOWS:]


def window_measures(summary: dict, phases: list[dict]) -> dict[str, float | None]:
    """The windowed measures over `phases`: means of rates and latencies, CPU per operation."""
    write = summary["facts"].get("write_operation") or LEGACY_WRITE_OPERATION[summary["config"]["workload"]]

    def mean(values: list[float | None]) -> float | None:
        values = [value for value in values if value is not None]
        return statistics.fmean(values) if values else None

    operations = sum(phase["operations"] for phase in phases)

    def cpu_per_operation(key: str) -> float | None:
        seconds = [phase.get(key) for phase in phases]
        return None if None in seconds or not operations else sum(seconds) / operations * 1e6

    return {
        "tps": mean([phase["operations_per_second"] for phase in phases]),
        "tps_wall": mean([phase["operations"] / phase["wall_seconds"] if phase.get("wall_seconds") else None
                          for phase in phases]),
        "write_p50": mean([phase["latency"].get(write, {}).get("p50") for phase in phases]),
        "write_p99": mean([phase["latency"].get(write, {}).get("p99") for phase in phases]),
        "write_p999": mean([phase["latency"].get(write, {}).get("p999") for phase in phases]),
        "read_p99": mean([phase["latency"].get("READ", {}).get("p99") for phase in phases]),
        "write_amplification": mean([phase["write_amplification"] for phase in phases]),
        "daemon_cpu_us": cpu_per_operation("daemon_cpu_seconds"),
        "client_cpu_us": cpu_per_operation("client_cpu_seconds"),
    }


def daemon_totals(summary: dict) -> dict[str, float | None]:
    """Cleaner totals from the daemon's shutdown records of the aging session (load included)."""
    daemon = summary["facts"].get("daemon_aging") or {}
    reclaim, writes = daemon.get("reclaim_stats") or {}, daemon.get("log_writes") or {}

    def number(record: dict, key: str) -> float | None:
        value = record.get(key)
        return float(value) if value not in (None, "") else None

    steps, user = number(reclaim, "reclaim_pressure_steps"), number(writes, "log_user_payload_blocks")
    publications, freed = number(reclaim, "reclaim_barrier_publications"), number(reclaim, "reclaim_segments_freed")
    return {"pressure_steps_per_k": steps / user * 1000 if steps is not None and user else None,
            "checkpoints_per_freed": publications / freed if publications is not None and freed else None}


def run_measures(summary: dict) -> dict[str, float | None]:
    """The steady-state value of every measure for one passing run."""
    steady = steady_windows(summary)
    if not steady:
        return {}
    return window_measures(summary, steady) | daemon_totals(summary)


def window_spread(summary: dict) -> dict[str, list[float | None]]:
    """Each windowed measure per steady window: the range of a cell with one run."""
    per_window = [window_measures(summary, [phase]) for phase in steady_windows(summary)]
    return {key: [values[key] for values in per_window] for key in (per_window[0] if per_window else {})}


@dataclass
class Cell:
    median: float
    low: float
    high: float
    count: int


def aggregate(values: list[float | None], spread: list[float | None] | None = None) -> Cell | None:
    """Median and range over runs; with one run, the range comes from `spread`, if given."""
    present = [value for value in values if value is not None]
    if not present:
        return None
    ranged = present
    if len(present) == 1 and spread:
        ranged = [value for value in spread if value is not None] or present
    return Cell(statistics.median(present), min(ranged), max(ranged), len(present))


def parse_name(name: str) -> tuple[str, str]:
    if "__" in name:
        variant, benchmark, _ = name.split("__")
        return variant, benchmark
    variant, workload, _ = name.rsplit("-", 2)
    return variant, LEGACY_BENCHMARKS[workload]


# ---------------------------------------------------------------- sources and rows


@dataclass
class Source:
    label: str
    matrix: Path
    plan: dict


@dataclass(frozen=True)
class Row:
    variant: str
    version: str | None  # None for a baseline

    def title(self, variants: dict[str, str]) -> str:
        name = variants[self.variant]
        return f"{name} ({self.version})" if self.version else name


def load_plan(matrix: Path) -> dict:
    plan = json.loads((matrix / "matrix.json").read_text())
    if "benchmarks" not in plan:
        plan["benchmarks"] = {LEGACY_BENCHMARKS[w]: f"YCSB {w.upper()} on SQLite" for w in plan["workloads"]}
    return plan


def is_baseline(label: str) -> bool:
    return label.startswith("baseline")


def collect(sources: list[Source], out: Path) -> tuple[dict, dict, list[dict]]:
    """Every run of every source, and the plan of the whole report: variants, benchmarks, versions."""
    variants: dict[str, str] = {}
    benchmarks: dict[str, str] = {}
    runs = []
    for source in sources:
        variants |= source.plan["variants"]
        benchmarks |= source.plan["benchmarks"]
        for name in source.plan["order"]:
            variant, benchmark = parse_name(name)
            directory = source.matrix / "runs" / name
            summary_path = directory / "summary.json"
            summary = json.loads(summary_path.read_text()) if summary_path.exists() else None
            runs.append({"name": name, "variant": variant, "benchmark": benchmark, "source": source,
                         "dir": directory, "href": os.path.relpath(directory, out),
                         "result": summary["result"] if summary else "NOT RUN",
                         "stop": summary["facts"].get("stop_reason") if summary else None, "summary": summary})
    # A baseline comes from the last source that ran it, so a newer matrix replaces an older one.
    owner: dict[tuple[str, str], str] = {}
    for run in runs:
        if is_baseline(variants[run["variant"]]):
            owner[(run["variant"], run["benchmark"])] = str(run["source"].matrix)
    for run in runs:
        baseline = is_baseline(variants[run["variant"]])
        run["row"] = Row(run["variant"], None if baseline else run["source"].label)
        run["shown"] = not baseline or owner[(run["variant"], run["benchmark"])] == str(run["source"].matrix)
    versions = list(dict.fromkeys(source.label for source in sources))
    plan = {"variants": variants, "benchmarks": order_benchmarks(benchmarks), "versions": versions}
    return plan, cells_of(runs), runs


def order_benchmarks(benchmarks: dict[str, str]) -> dict[str, str]:
    """The matrices' order, with fio uniform sorted by fill after the databases."""
    position = {name: index for index, name in enumerate(benchmarks)}

    def key(name: str) -> tuple:
        match = FIO_FILL.match(name)
        return (1, int(match.group(1) or 100), 0) if match else (0 if not name.startswith("fio") else 2, 0, position[name])
    return dict(sorted(benchmarks.items(), key=lambda item: key(item[0])))


def cells_of(runs: list[dict]) -> dict:
    grouped: dict[tuple[Row, str], list[dict]] = {}
    for run in runs:
        if run["result"] == "PASS" and run["shown"]:
            grouped.setdefault((run["row"], run["benchmark"]), []).append(run["summary"])
    cells = {}
    for key, summaries in grouped.items():
        values = [run_measures(summary) for summary in summaries]
        spread = window_spread(summaries[0]) if len(summaries) == 1 else {}
        cells[key] = {m.key: aggregate([v.get(m.key) for v in values], spread.get(m.key)) for m in MEASURES}
    return cells


def rows_of(plan: dict, runs: list[dict], benchmark: str) -> list[Row]:
    """Rows in the order: stack, then version."""
    present = {run["row"] for run in runs if run["benchmark"] == benchmark and run["shown"]}
    order = list(plan["variants"])
    return sorted(present, key=lambda row: (order.index(row.variant),
                                            plan["versions"].index(row.version) if row.version else 0))


def color(plan: dict, row: Row) -> str:
    return COLORS[list(plan["variants"]).index(row.variant) % len(COLORS)]


def style_index(plan: dict, row: Row) -> int:
    """0 for vA, 2 for the newest version or a baseline, 1 in between."""
    versions = plan["versions"]
    if row.version is None or len(versions) == 1 or row.version == versions[-1]:
        return 2
    return 0 if row.version == versions[0] else 1


def change(plan: dict, cells: dict, row: Row, benchmark: str, measure: Measure) -> float | None:
    """The change of the median against vA, as a fraction, for a non-vA version of our stack."""
    if row.version is None or row.version == plan["versions"][0]:
        return None
    base = cells.get((Row(row.variant, plan["versions"][0]), benchmark), {}).get(measure.key)
    cell = cells.get((row, benchmark), {}).get(measure.key)
    if not base or not cell or not base.median:
        return None
    return cell.median / base.median - 1


# ---------------------------------------------------------------- HTML


def number(value: float) -> str:
    if value >= 100:
        return f"{value:,.0f}"
    if value >= 10:
        return f"{value:.1f}"
    return f"{value:.2f}"


def percent(fraction: float, measure: Measure) -> str:
    better = (fraction > 0) == (measure.better == "higher")
    return f'<span class="{"better" if better else "worse"}">{fraction:+.1%}</span>'


def bar_chart(measure: Measure, benchmark: str, plan: dict, cells: dict, rows: list[Row]) -> str:
    """One SVG for one benchmark: a bar per (stack, version) with a whisker from min to max."""
    shown = [row for row in rows if cells.get((row, benchmark), {}).get(measure.key)]
    if not shown:
        return ""
    width, height, left, bottom, top = 420, 220, 58, 16, 26
    top_value = max(cells[(row, benchmark)][measure.key].high for row in shown) * 1.15 or 1
    slot = (width - left - 10) / len(rows)
    bar_width = min(56, slot * 0.7)
    plot_height = height - bottom - top
    scale = plot_height / top_value
    parts = [f'<svg viewBox="0 0 {width} {height}" role="img" aria-label="{html.escape(measure.title)}">',
             f'<text x="{left}" y="18" class="title">{html.escape(measure.title)} '
             f'({f"{measure.unit}, " if measure.unit else ""}{measure.better} is better)</text>']
    for tick in range(5):
        value = top_value * tick / 4
        y = top + plot_height * (1 - tick / 4)
        parts.append(f'<line x1="{left}" x2="{width - 10}" y1="{y:.1f}" y2="{y:.1f}" class="grid"/>'
                     f'<text x="{left - 6}" y="{y + 4:.1f}" class="tick" text-anchor="end">{number(value)}</text>')
    for index, row in enumerate(rows):
        cell = cells.get((row, benchmark), {}).get(measure.key)
        if not cell:
            continue
        x = left + index * slot + (slot - bar_width) / 2
        y, low, high = (top + plot_height - v * scale for v in (cell.median, cell.low, cell.high))
        opacity = (0.4, 0.7, 1.0)[style_index(plan, row)]
        label = f"{row.title(plan['variants'])}: {number(cell.median)} {measure.unit} (n={cell.count})"
        parts.append(
            f'<rect x="{x:.1f}" y="{y:.1f}" width="{bar_width:.1f}" height="{top + plot_height - y:.1f}" '
            f'fill="{color(plan, row)}" fill-opacity="{opacity}" stroke="{color(plan, row)}">'
            f'<title>{html.escape(label)}</title></rect>'
            f'<line x1="{x + bar_width / 2:.1f}" x2="{x + bar_width / 2:.1f}" y1="{low:.1f}" y2="{high:.1f}" '
            f'class="whisker"/>'
            f'<text x="{x + bar_width / 2:.1f}" y="{min(y, high) - 4:.1f}" class="value" '
            f'text-anchor="middle">{number(cell.median)}</text>')
    parts.append("</svg>")
    return "".join(parts)


def legend(plan: dict, rows: list[Row]) -> str:
    items = []
    for row in rows:
        dash = DASHES[style_index(plan, row)]
        opacity = (0.4, 0.7, 1.0)[style_index(plan, row)]
        line = (f'<svg class=key viewBox="0 0 28 12"><line x1="0" x2="28" y1="6" y2="6" stroke="{color(plan, row)}" '
                f'stroke-width="2.5"{f" stroke-dasharray={chr(34)}{dash}{chr(34)}" if dash else ""}/></svg>')
        items.append(f'<span><i style="background:{color(plan, row)};opacity:{opacity}"></i>{line}'
                     f'{html.escape(row.title(plan["variants"]))}</span>')
    return f'<div class="legend">{"".join(items)}</div>'


def table(benchmark: str, plan: dict, cells: dict, runs: list[dict], rows: list[Row]) -> str:
    versions = plan["versions"]
    vs = f"<th>Throughput<br><small>vs {html.escape(versions[0])}</small></th>" if len(versions) > 1 else ""
    head = "".join(f"<th>{html.escape(m.title)}<br><small>{m.unit}</small></th>" for m in MEASURES)
    lines = []
    for row in rows:
        total = sum(1 for run in runs if run["row"] == row and run["benchmark"] == benchmark and run["shown"])
        cell_row = cells.get((row, benchmark), {})
        passed = next((cell.count for cell in cell_row.values() if cell), 0)
        values = []
        for m in MEASURES:
            cell = cell_row.get(m.key)
            if not cell:
                values.append("<td>–</td>")
                continue
            delta = change(plan, cells, row, benchmark, m)
            values.append(f"<td>{number(cell.median)}<br><small>{number(cell.low)}–{number(cell.high)}</small>"
                          f"{'<br>' + percent(delta, m) if delta is not None else ''}</td>")
        throughput = change(plan, cells, row, benchmark, MEASURES[0])
        delta = f"<td>{percent(throughput, MEASURES[0]) if throughput is not None else ''}</td>" if vs else ""
        lines.append(f"<tr><th>{html.escape(row.title(plan['variants']))}</th><td>{passed}/{total}</td>"
                     f"{delta}{''.join(values)}</tr>")
    return (f"<table><tr><th>Stack</th><th>Passed</th>{vs}{head}</tr>{''.join(lines)}</table>")


def section(benchmark: str, plan: dict, cells: dict, runs: list[dict]) -> str:
    rows = rows_of(plan, runs, benchmark)
    if not rows:
        return ""
    charts = "".join(f"<div>{chart}</div>" for m in MEASURES
                     if (chart := bar_chart(m, benchmark, plan, cells, rows)))
    anchor = html.escape(benchmark)
    return (f'<h2 id="{anchor}">{html.escape(plan["benchmarks"][benchmark])} <small>{anchor}</small></h2>'
            f"{table(benchmark, plan, cells, runs, rows)}{legend(plan, rows)}<div class=charts>{charts}</div>"
            f"{evolution(benchmark, plan, runs)}{commands(benchmark, plan, runs, rows)}")


def evolution(benchmark: str, plan: dict, runs: list[dict]) -> str:
    """Per-run time series and msfblkctl snapshots for one benchmark (timeline.py)."""
    passed = [run for run in runs if run["benchmark"] == benchmark and run["result"] == "PASS" and run["shown"]]
    if not passed:
        return ""
    lines = [{"dir": run["dir"], "href": run["href"], "color": color(plan, run["row"]),
              "dash": DASHES[style_index(plan, run["row"])],
              "label": f'{run["row"].version or "baseline"}: {run["name"]}',
              "write_operation": run["summary"]["facts"].get("write_operation", "UPDATE")} for run in passed]
    client = passed[0]["summary"]["config"].get("client", "ycsb-sqlite")
    return timeline.section(lines, client)


# ---------------------------------------------------------------- commands


COMMAND_LINE = re.compile(r"^\d\d:\d\d:\d\d (?:run (?P<label>[\w.-]+)|start daemon (?P<daemon>[\w-]+)|"
                          r"(?P<kind>argv|perf)): (?P<command>.+)$")
# Steps worth reading, in run order. Later windows repeat window-01 with another operation count
# and seed.
SHOWN_STEPS = ["argv", "format", "daemon aging", "helper-bench-format-xfs", "mkfs-ext4", "helper-bench-mount-xfs",
               "helper-bench-mount", "load", "perf", "calibration", "window-01"]


def logged_commands(run_dir: Path) -> dict[str, str]:
    """The commands run.py logged in run.log, by step; the first of each step."""
    path = run_dir / "run.log"
    found: dict[str, str] = {}
    if not path.exists():
        return found
    for line in path.read_text(errors="replace").splitlines():
        match = COMMAND_LINE.match(line)
        if not match:
            continue
        step = match["label"] or (f"daemon {match['daemon']}" if match["daemon"] else match["kind"])
        found.setdefault(step, match["command"])
    return found


def readable(command: str) -> str:
    """One option per line, as a shell command that still runs when pasted."""
    try:
        words = shlex.split(command)
    except ValueError:
        return command
    lines, current = [], []
    for word in words:
        # Long options and go-ycsb's -P/-p files and properties; "-1" or "-n" stay inline.
        if current and ((word.startswith("--") and len(word) > 2) or word in ("-P", "-p")):
            lines.append(shlex.join(current))
            current = []
        current.append(word)
    lines.append(shlex.join(current))
    return " \\\n    ".join(lines)


def commands(benchmark: str, plan: dict, runs: list[dict], rows: list[Row]) -> str:
    """The exact commands of one run per row: run.py's own line and what it ran."""
    blocks = []
    for row in rows:
        run = next((r for r in runs if r["row"] == row and r["benchmark"] == benchmark and r["shown"]
                    and r["result"] == "PASS"), None)
        if not run:
            continue
        found = logged_commands(run["dir"])
        steps = [(step, found[step]) for step in SHOWN_STEPS if step in found]
        if "argv" not in found:
            steps.insert(0, ("argv", "not recorded: run.py logged its own command line only from 2026-11-29"))
        text = "\n\n".join(f"# {step}\n{readable(command) if step != 'argv' or 'not recorded' not in command else command}"
                           for step, command in steps)
        blocks.append(f'<details><summary>{html.escape(row.title(plan["variants"]))}: '
                      f'<a href="{html.escape(run["href"])}/run.log">{html.escape(run["name"])}/run.log</a></summary>'
                      f"<pre>{html.escape(text)}</pre></details>")
    if not blocks:
        return ""
    return ("<h3>Exact commands</h3><p>From each row's first passing run, as run.py logged them. "
            "Later windows repeat window-01 with another operation count and seed.</p>" + "".join(blocks))


# ---------------------------------------------------------------- fill curve


def fill_curve(plan: dict, cells: dict, runs: list[dict]) -> str:
    """fio uniform at each fill: one line per (stack, version) for the main measures."""
    fills = {name: int(match.group(1) or 100) for name in plan["benchmarks"] if (match := FIO_FILL.match(name))}
    if len(fills) < 2:
        return ""
    rows = list(dict.fromkeys(row for name in fills for row in rows_of(plan, runs, name)))
    order = list(plan["variants"])
    rows.sort(key=lambda row: (order.index(row.variant), plan["versions"].index(row.version) if row.version else 0))
    ticks = sorted(fills.values())
    charts = []
    for key in ("tps", "write_p99", "write_p999", "write_amplification", "daemon_cpu_us", "pressure_steps_per_k"):
        measure = next(m for m in MEASURES if m.key == key)
        series = []
        for row in rows:
            points = sorted((fill, cell.median) for name, fill in fills.items()
                            if (cell := cells.get((row, name), {}).get(key)))
            series.append(timeline.Series(row.title(plan["variants"]), color(plan, row), points,
                                          DASHES[style_index(plan, row)]))
        chart = timeline.line_chart(f"{measure.title}, {measure.better} is better", measure.unit or "ratio",
                                    series, "fill %", ticks)
        if chart:
            charts.append(f"<div>{chart}</div>")
    return (f'<h2 id="fio-fill">fio 4 KiB uniform random writes by fill</h2><p>Medians of the fio-uniform '
            f'benchmarks at {", ".join(f"{t}%" for t in ticks)} of the device filled and overwritten. '
            f"Lines need two fills.</p>{legend(plan, rows)}<div class=charts>{''.join(charts)}</div>")


# ---------------------------------------------------------------- header and run list


def provenance(sources: list[Source], runs: list[dict]) -> str:
    """What built each source's daemon. Older matrices recorded only the binary's hash per run."""
    items = []
    for source in sources:
        daemon = source.plan.get("daemon")
        own = [run for run in runs if run["source"] is source and run["summary"]]
        if daemon:
            detail = (f"daemon commit <b>{html.escape(daemon['commit'])}</b>, sha256 "
                      f"<code>{daemon['sha256'][:16]}…</code> <small>{html.escape(daemon['path'])}</small>")
        else:
            hashes = sorted({digest[:16] for run in own
                             for path, digest in run["summary"]["facts"].get("environment_start", {})
                             .get("sha256", {}).items() if re.search(r"(block-storage-ublk|msfblkd)$", path)})
            detail = ("no daemon (baselines only)" if not hashes else
                      f"daemon sha256 <code>{'…, '.join(hashes)}…</code>; the commit was not recorded "
                      "(the run summaries' commit is the worktree HEAD at run time, not the build)")
        items.append(f"<li><b>{html.escape(source.label or 'daemon')}</b>: <code>{html.escape(source.matrix.name)}</code>, "
                     f"{len(own)} runs. {detail}</li>")
    return f"<ul class=env>{''.join(items)}</ul>"


def environment(runs: list[dict]) -> str:
    for run in runs:
        host = run["summary"] and run["summary"]["facts"].get("environment_start")
        if host:
            fields = {key: host.get(key) for key in ("kernel", "cpu", "governors", "boost",
                                                     "daemon_cpus", "client_cpus")}
            return "<p class=env>" + " · ".join(f"<b>{k}</b> {html.escape(str(v))}" for k, v in fields.items()) + "</p>"
    return ""


def clock(run: dict) -> str:
    """The daemon's measured clock (run.py, from perf.data); runs before 2026-11-29 lack it."""
    mhz = run["summary"] and run["summary"]["facts"].get("daemon_clock_mhz")
    return f"{mhz:,} MHz" if mhz else ""


def run_list(sources: list[Source], runs: list[dict]) -> str:
    parts = []
    for source in sources:
        own = [run for run in runs if run["source"] is source]
        rows = "".join(
            f'<tr><td>{i}</td><td><a href="{html.escape(run["href"])}/summary.md">{run["name"]}</a></td>'
            f'<td class="{run["result"].replace(" ", "-")}">{run["result"]}</td><td>{run["stop"] or ""}</td>'
            f'<td>{clock(run)}</td><td>{"" if run["shown"] else "replaced by a newer matrix"}</td></tr>'
            for i, run in enumerate(own, 1))
        parts.append(f"<h3>{html.escape(source.label)}: {html.escape(source.matrix.name)}</h3><table>"
                     f"<tr><th>#</th><th>Run</th><th>Result</th><th>Stop</th><th>Daemon clock</th><th>Note</th></tr>"
                     f"{rows}</table>")
    return "<h2>Runs in execution order</h2>" + "".join(parts)


SETUP = """<h2 id="setup">Test setup: logical volumes on a RAM disk</h2>
<p>Every stack runs on one brd RAM disk (<code>/dev/ram0</code>), set up by
<code>tools/aged-sqlite/ram-lvm.sh</code>. Each stack gets exactly 9 GiB of raw space: a logical volume
in volume group <code>bench</code>, or a thin pool, or dm-integrity on a logical volume. A filesystem, a
thin pool or dm-integrity pays its own overhead from those 9 GiB. The NVMe disk of the host sees none
of the benchmark's writes.</p>
<ul>
<li><b>ours: raw LV</b>: our daemon formats <code>/dev/bench/raw</code> and serves an 8 GiB device.</li>
<li><b>ours: file on XFS or ext4 LV</b>: our daemon's backing is a file that fills XFS
(<code>rmapbt=0,reflink=0</code> from 2026-11-29) or ext4 (<code>-m 0</code>) on its own LV.</li>
<li><b>baseline: LVM thin</b>: an 8 GiB thin LV in a 9 GiB thin pool; <b>on dm-integrity</b>: the same
pool on dm-integrity (journal mode, crc32c, 4 KiB sectors).</li>
<li>Databases run on XFS, mounted with <code>discard</code>, on the device under test. fio writes the
block device itself.</li>
<li>CPUs: the daemon on 2-3 and the client on 0-1 (PostgreSQL on 0-1 and their SMT siblings 12-13),
all Zen 5 cores; the harness on 4-11 (Zen 5c, another L3 cache).</li>
</ul>
<p><b>What this means for the numbers:</b> a RAM disk has no device latency, no flash translation layer
and no write cache. So these results measure the software path: our daemon and ublk, dm-thin,
dm-integrity and the filesystems. On an SSD, every write also waits for the device, so the time our
software adds is a smaller part of each write, and the gaps between the stacks are likely smaller.
This is an expectation; these runs do not measure it.</p>
"""

STYLE = """
body{font:14px/1.4 system-ui,sans-serif;margin:24px;color:#222;max-width:1500px}
table{border-collapse:collapse;margin:8px 0 24px}th,td{border:1px solid #ddd;padding:6px 10px;text-align:right}
th:first-child{text-align:left}small{color:#777}.env{color:#555}
.charts{display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:12px}
svg{width:100%;background:#fafafa;border:1px solid #eee}.title{font-weight:600;font-size:13px}
svg.key{width:28px;height:12px;border:0;background:none;vertical-align:-1px;margin-right:6px}
.grid{stroke:#e5e5e5}.tick,.axis{font-size:11px;fill:#555}.value{font-size:11px;fill:#222}
.whisker{stroke:#222;stroke-width:1.5}.legend span{margin-right:18px;white-space:nowrap}
.legend i{display:inline-block;width:12px;height:12px;margin-right:4px;vertical-align:-1px}
.PASS{color:#1a7f37}.FAIL{color:#cf222e}.NOT-RUN{color:#777}.better{color:#1a7f37}.worse{color:#cf222e}
pre{background:#f6f8fa;padding:10px;overflow-x:auto;font-size:12px}details{margin:4px 0}
"""


def write(out: Path, sources: list[Source] | None = None) -> Path:
    """Writes out/report.html. Without sources, `out` is a single matrix directory."""
    if sources is None:
        sources = [Source("", out, load_plan(out))]  # one version: rows need no version label
    plan, cells, runs = collect(sources, out)
    versions = plan["versions"]
    compared = (f"<p>Versions: {', '.join(html.escape(v) for v in versions)}. Changes are against "
                f"<b>{html.escape(versions[0])}</b> (vA): green is better, red is worse. In charts, "
                f"{html.escape(versions[0])} is the dashed line and the pale bar.</p>") if len(versions) > 1 else ""
    toc = " · ".join([*(f'<a href="#{html.escape(b)}">{html.escape(b)}</a>' for b in plan["benchmarks"]),
                      '<a href="#setup">test setup</a>'])
    page = (f"<!doctype html><meta charset=utf-8><title>Aged workload matrix</title><style>{STYLE}</style>"
            f"<h1>Aged workload matrix</h1>{provenance(sources, runs)}{environment(runs)}{compared}"
            f"<p>Each cell: median of the passing runs, min–max below; for one run, min–max of its "
            f"{STEADY_WINDOWS} steady windows. Measures come from the last {STEADY_WINDOWS} windows of each "
            f"run, except the whole-run cleaner totals. A unit is a YCSB operation or a 4 KiB fio write. "
            f"Write latency is UPDATE (YCSB A, B), READ_MODIFY_WRITE (YCSB F) or the write completion "
            f"(fio).</p><p>{toc}</p>{fill_curve(plan, cells, runs)}"
            + "".join(section(b, plan, cells, runs) for b in plan["benchmarks"]) + run_list(sources, runs) + SETUP)
    target = out / "report.html"
    target.write_text(page)
    return target


def parse_source(text: str) -> Source:
    label, separator, directory = text.partition("=")
    if not separator or not label or not directory:
        raise argparse.ArgumentTypeError(f"expected LABEL=DIR, got {text!r}")
    matrix = Path(directory)
    return Source(label, matrix, load_plan(matrix))


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out", type=Path, help="a matrix directory, or with --matrix the report's directory")
    parser.add_argument("--matrix", dest="sources", action="append", type=parse_source,
                        help="LABEL=DIR, repeatable; the first label is vA")
    args = parser.parse_args(argv)
    if args.sources:
        args.out.mkdir(parents=True, exist_ok=True)
    print(write(args.out, args.sources))


if __name__ == "__main__":
    main()
