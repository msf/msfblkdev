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


if __name__ == "__main__":
    unittest.main()
