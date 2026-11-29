import json
import tempfile
import unittest
from pathlib import Path

import matrix


class BenchmarkTest(unittest.TestCase):
    def test_partial_fill_fio_passes_its_fill_to_run_py(self):
        argv = matrix.run_argv("raw-lv", "fio-uniform-95", Path("/e"), ["--perf"])
        self.assertEqual(argv[argv.index("--client-fill") + 1], "0.95")
        self.assertEqual(argv[argv.index("--workload") + 1], "uniform")
        self.assertEqual(argv[-1], "--perf")

    def test_zipfian_ycsb_sets_the_request_distribution(self):
        argv = matrix.run_argv("thin-xfs", "rocksdb-a-zipf", Path("/e"), [])
        self.assertEqual(argv[argv.index("--ycsb") + 1], "requestdistribution=zipfian")

    def test_every_benchmark_applies_to_the_raw_lv(self):
        for benchmark in matrix.BENCHMARKS:
            with self.subTest(benchmark):
                self.assertTrue(matrix.applies("raw-lv", benchmark))


class PgbenchBenchmarkTest(unittest.TestCase):
    def test_server_gets_the_zen5_cores_and_the_daemon_two_zen5c_cores(self):
        argv = matrix.run_argv("raw-lv", "pgbench", Path("/e"), [])

        def last(option):  # the benchmark's value comes after the matrix default, so argparse keeps it
            return argv[len(argv) - argv[::-1].index(option)]
        self.assertEqual((last("--client-cpus"), last("--daemon-cpus")), ("0-3,12-15", "4,5"))
        self.assertEqual(argv[:3], ["taskset", "-c", "8-11"])  # the harness keeps off the daemon's cores
        self.assertFalse(matrix.applies("thin-raw", "pgbench"))


class ProvenanceTest(unittest.TestCase):
    def test_records_hashes_and_the_given_commit(self):
        with tempfile.TemporaryDirectory() as directory:
            daemon, ctl = Path(directory, "msfblkd"), Path(directory, "msfblkctl")
            daemon.write_text("#!/bin/sh\nexit 2\n")
            daemon.chmod(0o755)
            ctl.write_bytes(b"ctl")
            record = matrix.provenance(daemon, ctl, "v2.8")
            self.assertEqual(record["commit"], "v2.8")
            self.assertEqual(record["msfblkctl"]["sha256"], matrix.sha256(ctl))
            self.assertEqual(len(record["sha256"]), 64)
            # Without --daemon-commit the daemon's --version is asked; this one fails.
            self.assertEqual(matrix.provenance(daemon, None, None)["commit"], "unknown")
            json.dumps(record)

    def test_baseline_matrix_has_no_daemon(self):
        self.assertIsNone(matrix.provenance(None, None, None))


if __name__ == "__main__":
    unittest.main()
