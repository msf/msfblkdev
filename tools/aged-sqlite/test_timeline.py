import tempfile
import unittest
from pathlib import Path

import timeline

IOSTAT = """Linux 7.0.0-44-generic (fw13) \t2026-11-28 \t_x86_64_\t(24 CPU)

2026-11-28T02:37:36+0000
Device            r/s     w/s  w_await
dm-10            1.00 3679.00     0.06
ublkb0          43.00 30729.00    0.69

2026-11-28T02:37:37+0000
Device            r/s     w/s  w_await
ublkb0           0.00    0.00     0.00
"""


class TimelineTest(unittest.TestCase):
    def test_iostat_gives_ublk_writes_and_latency_per_second(self):
        with tempfile.TemporaryDirectory() as directory:
            run = Path(directory)
            (run / "observe" / "calibration").mkdir(parents=True)
            (run / "observe" / "calibration" / "iostat.txt").write_text(IOSTAT)
            samples = timeline.iostat_seconds(run)
        self.assertEqual(len(samples), 2)
        self.assertEqual(samples[0][1:], (30729.0, 690.0))
        self.assertIsNone(samples[1][2])  # no writes, no latency
        self.assertEqual(samples[1][0] - samples[0][0], 1)

    def test_ycsb_series_takes_total_and_the_write_p99(self):
        with tempfile.TemporaryDirectory() as directory:
            run = Path(directory)
            (run / "calibration-series.csv").write_text(
                "second,operation,count,p50_us,p99_us,max_us\n"
                "100,READ,10,1,2,3\n100,UPDATE,10,4,50,60\n100,TOTAL,20,2,40,60\n")
            (run / "window-01-series.csv").write_text(
                "second,operation,count,p50_us,p99_us,max_us\n101,TOTAL,30,2,40,60\n")
            self.assertEqual(timeline.ycsb_seconds(run, "UPDATE"), [(100, 20.0, 50.0), (101, 30.0, None)])

    def test_buckets_average_rate_and_present_latencies(self):
        samples = [(0, 10.0, 100.0), (5, 20.0, None), (10, 30.0, 300.0)]
        rates, latencies = timeline.bucketed(samples)
        self.assertEqual(rates, [(0.0, 15.0), (timeline.BUCKET_SECONDS / 60, 30.0)])
        self.assertEqual(latencies, [(0.0, 100.0), (timeline.BUCKET_SECONDS / 60, 300.0)])

    def test_line_chart_draws_one_line_per_series_with_two_points(self):
        chart = timeline.line_chart("t", "u", [timeline.Series("a", "#000", [(0, 1), (1, 2)]),
                                               timeline.Series("b", "#111", [(0, 1)])])
        self.assertEqual(chart.count("<polyline"), 1)

    def test_dashed_series_and_explicit_x_ticks(self):
        chart = timeline.line_chart("t", "u", [timeline.Series("a", "#000", [(80, 1), (100, 2)], "6 3")],
                                    "fill %", [80, 90, 100])
        self.assertIn('stroke-dasharray="6 3"', chart)
        self.assertIn(f'points="{timeline.LEFT:.1f},', chart)  # the first tick is the left edge


if __name__ == "__main__":
    unittest.main()
