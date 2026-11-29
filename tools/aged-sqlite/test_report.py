import json
import tempfile
import unittest
from pathlib import Path

import report


def phase(name, ops_per_second, p99, wa, daemon_cpu=1.0):
    return {"name": name, "operations": 1000, "operations_per_second": ops_per_second,
            "write_amplification": wa, "daemon_cpu_seconds": daemon_cpu, "client_cpu_seconds": 0.5,
            "latency": {"UPDATE": {"p50": 10, "p99": p99, "p999": p99 * 2}, "READ": {"p99": 5}}}


def summary(result, *phases):
    facts = {"stop_reason": "steady", "write_operation": "UPDATE"}
    return {"result": result, "config": {"workload": "a"}, "facts": facts,
            "phases": list(phases)}


class ReportTest(unittest.TestCase):
    def test_measures_come_from_the_last_two_windows(self):
        run = summary("PASS", phase("calibration", 1, 1, 9), phase("window-01", 100, 50, 3.0),
                      phase("window-02", 200, 100, 2.0), phase("window-03", 400, 300, 1.0))
        measures = report.run_measures(run)
        self.assertEqual(measures["tps"], 300)
        self.assertIsNone(measures["tps_wall"])  # summaries from before wall_seconds
        self.assertEqual(measures["write_p99"], 200)
        self.assertEqual(measures["write_amplification"], 1.5)
        self.assertEqual(measures["daemon_cpu_us"], 1000)
        self.assertEqual(measures["client_cpu_us"], 500)

    def test_baseline_runs_have_no_daemon_cpu(self):
        run = summary("PASS", phase("window-01", 100, 50, 1.0, daemon_cpu=None))
        self.assertIsNone(report.run_measures(run)["daemon_cpu_us"])

    def test_aggregate_is_median_and_range_of_present_values(self):
        cell = report.aggregate([3.0, None, 1.0, 2.0])
        self.assertEqual((cell.median, cell.low, cell.high, cell.count), (2.0, 1.0, 3.0, 3))
        self.assertIsNone(report.aggregate([None]))

    def test_page_has_a_row_per_backing_and_a_chart_per_measure(self):
        with tempfile.TemporaryDirectory() as directory:
            matrix = Path(directory)
            order = ["raw-lv-a-r1", "thin-xfs-a-r1", "raw-lv-a-r2"]
            (matrix / "matrix.json").write_text(json.dumps({
                "variants": {"raw-lv": "ours: raw LV", "thin-xfs": "baseline: XFS on LVM thin"},
                "workloads": ["a"], "repeats": 2, "order": order}))
            for name, result in zip(order, ["PASS", "PASS", "FAIL"], strict=True):
                (matrix / "runs" / name).mkdir(parents=True)
                (matrix / "runs" / name / "summary.json").write_text(json.dumps(
                    summary(result, phase("window-01", 100, 50, 2.0), phase("window-02", 120, 60, 2.0))))
            page = report.write(matrix).read_text()
            self.assertIn("<th>ours: raw LV</th><td>1/2</td>", page)
            self.assertIn("<th>baseline: XFS on LVM thin</th><td>1/1</td>", page)
            # Every measure with data gets a chart; these summaries lack wall time and cleaner totals.
            missing = {"tps_wall", "pressure_steps_per_k", "checkpoints_per_freed"}
            self.assertEqual(page.count('role="img"'), len(report.MEASURES) - len(missing))
            self.assertIn("YCSB A on SQLite", page)


def write_matrix(matrix, variants, order, results, daemon=None, tps=100):
    matrix.mkdir()
    (matrix / "matrix.json").write_text(json.dumps({
        "variants": variants, "benchmarks": {"sqlite-a": "YCSB A on SQLite"}, "repeats": 1, "order": order,
        "daemon": daemon}))
    for name, result in zip(order, results, strict=True):
        (matrix / "runs" / name).mkdir(parents=True)
        (matrix / "runs" / name / "summary.json").write_text(json.dumps(
            summary(result, phase("window-01", tps, 50, 2.0), phase("window-02", tps * 1.2, 60, 2.0))))
        (matrix / "runs" / name / "run.log").write_text(
            "00:00:01 argv: /usr/bin/python3 run.py --client ycsb-sqlite --workload a\n"
            "00:00:02 run load: taskset -c 0,1 go-ycsb load sqlite -P a.properties -p recordcount=10\n")


class VersionsTest(unittest.TestCase):
    def test_rows_per_version_change_against_va_and_one_baseline(self):
        ours = {"raw-lv": "ours: raw LV"}
        both = ours | {"thin-xfs": "baseline: XFS on LVM thin"}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            old, new = root / "old", root / "new"
            write_matrix(old, both, ["raw-lv__sqlite-a__r1", "thin-xfs__sqlite-a__r1"], ["PASS", "PASS"],
                         tps=100)
            write_matrix(new, both, ["raw-lv__sqlite-a__r1", "thin-xfs__sqlite-a__r1"], ["PASS", "PASS"],
                         daemon={"path": "/b/msfblkd", "sha256": "ab" * 32, "commit": "v2.8-0-g717ccf5"}, tps=200)
            out = root / "out"
            out.mkdir()
            sources = [report.parse_source(f"v2.4={old}"), report.parse_source(f"v2.8={new}")]
            page = report.write(out, sources).read_text()
        self.assertIn("<th>ours: raw LV (v2.4)</th>", page)
        self.assertIn("<th>ours: raw LV (v2.8)</th>", page)
        self.assertEqual(page.count("<th>baseline: XFS on LVM thin</th>"), 1)
        self.assertIn('<span class="better">+100.0%</span>', page)  # 220 against 110 units/s
        self.assertIn("v2.8-0-g717ccf5", page)
        self.assertIn('stroke-dasharray="6 3"', page)  # vA in the legend
        self.assertIn("go-ycsb load sqlite \\\n    -P a.properties", page)
        self.assertIn('href="../new/runs/raw-lv__sqlite-a__r1/run.log"', page)
        self.assertIn("replaced by a newer matrix", page)

    def test_one_run_takes_its_range_from_the_steady_windows(self):
        cell = report.aggregate([110.0], [100.0, 120.0])
        self.assertEqual((cell.median, cell.low, cell.high, cell.count), (110.0, 100.0, 120.0, 1))

    def test_cleaner_totals_per_user_block_and_freed_segment(self):
        run = summary("PASS", phase("window-01", 1, 1, 1))
        run["facts"]["daemon_aging"] = {
            "reclaim_stats": {"reclaim_pressure_steps": "50", "reclaim_barrier_publications": "30",
                              "reclaim_segments_freed": "20"},
            "log_writes": {"log_user_payload_blocks": "1000"}}
        measures = report.run_measures(run)
        self.assertEqual((measures["pressure_steps_per_k"], measures["checkpoints_per_freed"]), (50, 1.5))

    def test_readable_command_breaks_before_options(self):
        self.assertEqual(report.readable("taskset -c 0,1 fio --name=aged --bs=4k"),
                         "taskset -c 0,1 fio \\\n    --name=aged \\\n    --bs=4k")
        self.assertEqual(report.readable("taskset -c 2,3 msfblkd serve /dev/x -1"), "taskset -c 2,3 msfblkd serve /dev/x -1")


class NamingTest(unittest.TestCase):
    def test_new_and_legacy_run_names(self):
        self.assertEqual(report.parse_name("thin-raw__fio-uniform__r2"), ("thin-raw", "fio-uniform"))
        self.assertEqual(report.parse_name("raw-lv-a-r1"), ("raw-lv", "sqlite-a"))


if __name__ == "__main__":
    unittest.main()
