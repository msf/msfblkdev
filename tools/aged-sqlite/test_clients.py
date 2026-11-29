import unittest

import clients
from metrics import GIB, MIB


class FioRegionTest(unittest.TestCase):
    def test_full_fill_covers_the_device(self):
        self.assertEqual(clients.fio_region_bytes(8 * GIB, 1.0), 8 * GIB)

    def test_partial_fill_rounds_down_to_whole_mib(self):
        self.assertEqual(clients.fio_region_bytes(8 * GIB, 0.95), 7782 * MIB)  # 7782.4 MiB

    def test_rejects_fills_outside_zero_to_one(self):
        for fill in (0, -0.5, 1.01):
            with self.subTest(fill), self.assertRaises(ValueError):
                clients.fio_region_bytes(8 * GIB, fill)

    def test_rejects_a_fill_smaller_than_one_mib(self):
        with self.assertRaises(ValueError):
            clients.fio_region_bytes(4 * MIB, 0.1)


class FakeBench:
    def __init__(self, records, properties):
        self.facts = {"records": records}
        self.config = type("Config", (), {"ycsb_properties": properties})()


class YcsbWorkloadTest(unittest.TestCase):
    def test_zipfian_rocksdb_may_hold_one_key_past_the_load(self):
        expected = clients.YcsbRocksdb.expected_keys
        self.assertEqual(expected(FakeBench(100, [])), (100,))
        self.assertEqual(expected(FakeBench(100, ["requestdistribution=zipfian"])), (100, 101))

    def test_read_mostly_b_needs_fewer_device_bytes_per_operation(self):
        a, b = clients.make("ycsb-sqlite", "a"), clients.make("ycsb-rocksdb", "b")
        self.assertEqual((b.write_operation, b.min_device_bytes_per_unit), ("UPDATE", 200))
        self.assertEqual(a.min_device_bytes_per_unit, 2048)
        self.assertTrue((clients.WORKLOADS / "b.properties").exists())


class PgbenchTest(unittest.TestCase):
    def test_scale_fills_the_requested_share_of_the_device(self):
        bench = FakeBench(0, [])
        bench.logical_bytes = 8 * GIB
        bench.config.client_fill = None
        self.assertEqual(clients.make("pgbench", "tpcb-like").scale(bench), 230)  # 45% of 8 GiB / 16 MiB


class PgbenchBalanceTest(unittest.TestCase):
    def test_simple_update_moves_only_accounts_and_history(self):
        self.assertTrue(clients.balances_agree("simple-update", ["-5", "0", "0", "-5"]))
        self.assertFalse(clients.balances_agree("simple-update", ["-5", "0", "0", "-7"]))
        self.assertTrue(clients.balances_agree("tpcb-like", ["3", "3", "3", "3"]))
        self.assertFalse(clients.balances_agree("tpcb-like", ["3", "0", "0", "3"]))


if __name__ == "__main__":
    unittest.main()
