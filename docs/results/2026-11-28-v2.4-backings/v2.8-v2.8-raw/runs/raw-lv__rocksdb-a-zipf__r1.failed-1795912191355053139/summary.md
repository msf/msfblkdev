# ycsb-rocksdb a on our device, xfs

Result: **FAIL**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 165.751, 'device_write_bytes': 23912628224, 'backing_write_bytes': 34226151424, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-12-gf1c17f9', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.35', '1.26', '1.29'], 'mem_available_kib': 49395440, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['2.33', '2.43', '2.17']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 10635.3 | 180 | 429 | 2.3851 | 508 | 135 | 225 | 807 |
| window-01 | 1023068 | 9177.5 | 14595 | 20456 | 1.4015 | 79683 | 146 | 240 | 5617 |
| window-02 | 646004 | 8975.9 | 10147 | 14329 | 1.4121 | 60522 | 147 | 244 | 6568 |
| window-03 | 586696 | 8903.7 | 8814 | 12744 | 1.446 | 51540 | 149 | 239 | 6271 |
| window-04 | 613446 | 8981.7 | 9999 | 14234 | 1.4235 | 61265 | 147 | 251 | 6587 |
| window-05 | 565379 | 8897.7 | 9772 | 13665 | 1.3983 | 61352 | 147 | 254 | 6940 |
| window-06 | 533157 | 8836.7 | 8941 | 12640 | 1.4138 | 55634 | 146 | 256 | 7182 |
| window-07 | 549553 | 8856.1 | 8695 | 12338 | 1.4189 | 51347 | 149 | 256 | 6744 |
| window-08 | 582424 | 8823.0 | 9741 | 13651 | 1.4013 | 60590 | 149 | 252 | 6880 |
| window-09 | 550981 | 8936.2 | 8543 | 12344 | 1.4449 | 51007 | 149 | 249 | 6247 |
| window-10 | 594322 | 8871.1 | 9167 | 13296 | 1.4505 | 50460 | 150 | 250 | 6288 |
| window-11 | 597488 | 8851.4 | 10169 | 14137 | 1.3902 | 66424 | 148 | 249 | 7123 |
| window-12 | 541490 | 8839.8 | 8513 | 12322 | 1.4474 | 51055 | 149 | 257 | 6515 |
| window-13 | 586191 | 8837.9 | 9661 | 13529 | 1.4004 | 59114 | 149 | 256 | 6770 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| consistency_aged | yes |
| record_count_aged | NO |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | msfblkd | 692033 | 28.2% | 1.2% | 70.6% | 37302.4 | 151.6 |
| load | iou-wrk-692033 | 692044 | 4.7% | 0.0% | 95.2% | 12247.1 | 6.2 |
| load | msfblk-cleaner | 692025 | 1.1% | 0.0% | 98.9% | 46.4 | 0.4 |
| calibration | msfblkd | 692033 | 22.3% | 1.0% | 76.8% | 25187.8 | 104.5 |
| calibration | iou-wrk-692033 | 692044 | 3.9% | 0.0% | 96.1% | 8109.5 | 8.9 |
| calibration | msfblk-cleaner | 692025 | 1.9% | 0.0% | 98.1% | 198.9 | 0.0 |
| calibration | iou-wrk-692025 | 696339 | 1.6% | 0.3% | 98.0% | 95.6 | 5.7 |
| window-01 | msfblkd | 692033 | 24.3% | 0.9% | 74.8% | 26855.7 | 124.8 |
| window-01 | iou-wrk-692033 | 692044 | 4.6% | 0.0% | 95.4% | 8740.0 | 2.0 |
| window-02 | msfblkd | 692033 | 25.1% | 0.9% | 74.0% | 26445.9 | 130.5 |
| window-02 | iou-wrk-692033 | 692044 | 4.4% | 0.0% | 95.5% | 8538.9 | 3.2 |
| window-02 | msfblk-cleaner | 692025 | 1.3% | 0.0% | 98.7% | 96.2 | 0.6 |
| window-03 | msfblkd | 692033 | 24.7% | 0.9% | 74.5% | 26218.5 | 126.2 |
| window-03 | iou-wrk-692033 | 692044 | 4.4% | 0.0% | 95.6% | 8458.7 | 2.7 |
| window-03 | msfblk-cleaner | 692025 | 1.3% | 0.0% | 98.7% | 93.8 | 0.5 |
| window-04 | msfblkd | 692033 | 25.4% | 0.9% | 73.7% | 26394.1 | 127.2 |
| window-04 | iou-wrk-692033 | 700975 | 3.0% | 0.0% | 97.0% | 6105.4 | 1.8 |
| window-04 | msfblk-cleaner | 692025 | 1.4% | 0.0% | 98.6% | 105.6 | 0.6 |
| window-04 | iou-wrk-692025 | 696339 | 1.0% | 0.0% | 99.0% | 51.6 | 2.7 |
| window-05 | msfblkd | 692033 | 25.9% | 0.9% | 73.2% | 26338.7 | 140.5 |
| window-05 | iou-wrk-692033 | 700975 | 4.1% | 0.0% | 95.8% | 8453.1 | 2.8 |
| window-05 | msfblk-cleaner | 692025 | 1.5% | 0.0% | 98.5% | 112.8 | 0.8 |
| window-05 | iou-wrk-692025 | 696339 | 1.0% | 0.1% | 98.9% | 55.1 | 4.3 |
| window-06 | msfblkd | 692033 | 25.5% | 1.4% | 73.0% | 26148.4 | 124.9 |
| window-06 | iou-wrk-692033 | 700975 | 4.1% | 0.2% | 95.6% | 8412.3 | 2.6 |
| window-06 | msfblk-cleaner | 692025 | 1.4% | 0.1% | 98.5% | 105.0 | 0.7 |
| window-07 | msfblkd | 692033 | 25.2% | 0.9% | 73.9% | 26198.1 | 124.5 |
| window-07 | iou-wrk-692033 | 700975 | 4.0% | 0.0% | 96.0% | 8420.9 | 3.4 |
| window-07 | msfblk-cleaner | 692025 | 1.4% | 0.0% | 98.6% | 95.1 | 0.3 |
| window-08 | msfblkd | 692033 | 25.5% | 0.9% | 73.7% | 26216.3 | 125.3 |
| window-08 | iou-wrk-692033 | 700975 | 4.0% | 0.0% | 96.0% | 8390.1 | 3.4 |
| window-08 | msfblk-cleaner | 692025 | 1.4% | 0.0% | 98.6% | 104.3 | 0.6 |
| window-09 | msfblkd | 692033 | 25.1% | 0.9% | 74.0% | 26333.0 | 131.1 |
| window-09 | iou-wrk-692033 | 700975 | 4.1% | 0.0% | 95.9% | 8480.6 | 2.7 |
| window-09 | msfblk-cleaner | 692025 | 1.4% | 0.0% | 98.6% | 101.1 | 0.6 |
| window-10 | msfblkd | 692033 | 25.0% | 0.9% | 74.2% | 26136.6 | 124.5 |
| window-10 | iou-wrk-692033 | 700975 | 4.0% | 0.0% | 96.0% | 8421.8 | 3.4 |
| window-10 | msfblk-cleaner | 692025 | 1.5% | 0.0% | 98.5% | 101.5 | 0.8 |
| window-11 | msfblkd | 692033 | 25.7% | 0.9% | 73.4% | 26304.7 | 125.9 |
| window-11 | iou-wrk-692033 | 700975 | 4.1% | 0.0% | 95.9% | 8434.2 | 2.6 |
| window-11 | msfblk-cleaner | 692025 | 1.5% | 0.0% | 98.5% | 108.5 | 0.6 |
| window-12 | msfblkd | 692033 | 25.2% | 0.9% | 73.9% | 26409.9 | 122.4 |
| window-12 | iou-wrk-692033 | 700975 | 4.0% | 0.0% | 95.9% | 8434.8 | 3.2 |
| window-12 | msfblk-cleaner | 692025 | 1.6% | 0.0% | 98.4% | 123.9 | 0.7 |
| window-12 | iou-wrk-692025 | 696339 | 1.2% | 0.0% | 98.8% | 60.6 | 2.7 |
| window-13 | msfblkd | 692033 | 25.2% | 0.9% | 73.9% | 26054.2 | 125.8 |
| window-13 | iou-wrk-692033 | 703086 | 3.1% | 0.0% | 96.9% | 6481.9 | 2.5 |
| window-13 | msfblk-cleaner | 692025 | 1.3% | 0.0% | 98.7% | 98.0 | 0.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 18784.5 | 133.0 | 0.082 | 12230.7 | 0.023 | 39.0% | 1.85 |
| load | dm-10 | 13340.9 | 190.3 | 0.003 | 0.0 | None | 4.6% | 0.05 |
| calibration | ublkb13 | 12318.6 | 73.3 | 0.041 | 8099.3 | 0.024 | 28.5% | 0.71 |
| calibration | dm-10 | 9384.4 | 174.7 | 0.004 | 0.0 | None | 4.5% | 0.05 |
| window-01 | ublkb13 | 13641.0 | 124.3 | 0.119 | 8728.8 | 0.027 | 33.5% | 1.91 |
| window-01 | dm-10 | 10181.8 | 174.2 | 0.003 | 0.0 | None | 3.5% | 0.04 |
| window-02 | ublkb13 | 13426.3 | 134.0 | 0.139 | 8526.6 | 0.027 | 33.7% | 2.16 |
| window-02 | dm-10 | 10259.0 | 189.2 | 0.003 | 0.0 | None | 3.9% | 0.04 |
| window-03 | ublkb13 | 13253.9 | 127.0 | 0.135 | 8446.9 | 0.027 | 33.2% | 2.07 |
| window-03 | dm-10 | 10091.0 | 183.6 | 0.003 | 0.0 | None | 3.8% | 0.04 |
| window-04 | ublkb13 | 13415.1 | 138.9 | 0.144 | 8492.3 | 0.027 | 33.6% | 2.21 |
| window-04 | dm-10 | 10360.0 | 197.7 | 0.003 | 0.0 | None | 4.1% | 0.04 |
| window-05 | ublkb13 | 13393.7 | 145.8 | 0.156 | 8439.8 | 0.028 | 34.1% | 2.38 |
| window-05 | dm-10 | 10423.5 | 203.8 | 0.003 | 0.0 | None | 4.2% | 0.05 |
| window-06 | ublkb13 | 13296.8 | 141.0 | 0.15 | 8399.4 | 0.028 | 34.2% | 2.29 |
| window-06 | dm-10 | 10313.2 | 199.3 | 0.003 | 0.0 | None | 4.2% | 0.05 |
| window-07 | ublkb13 | 13248.9 | 133.3 | 0.142 | 8408.6 | 0.027 | 33.3% | 2.16 |
| window-07 | dm-10 | 10141.9 | 189.1 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-08 | ublkb13 | 13257.9 | 140.1 | 0.15 | 8377.3 | 0.027 | 33.8% | 2.28 |
| window-08 | dm-10 | 10254.7 | 196.3 | 0.003 | 0.0 | None | 4.2% | 0.05 |
| window-09 | ublkb13 | 13320.2 | 131.3 | 0.138 | 8468.2 | 0.027 | 33.1% | 2.11 |
| window-09 | dm-10 | 10208.5 | 189.8 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-10 | ublkb13 | 13223.1 | 129.8 | 0.139 | 8409.7 | 0.027 | 32.7% | 2.11 |
| window-10 | dm-10 | 10077.3 | 188.2 | 0.003 | 0.0 | None | 4.0% | 0.04 |
| window-11 | ublkb13 | 13347.6 | 143.3 | 0.157 | 8421.3 | 0.027 | 33.7% | 2.39 |
| window-11 | dm-10 | 10379.1 | 199.2 | 0.003 | 0.0 | None | 4.4% | 0.05 |
| window-12 | ublkb13 | 13259.5 | 132.1 | 0.14 | 8422.4 | 0.027 | 33.1% | 2.13 |
| window-12 | dm-10 | 10189.4 | 191.2 | 0.003 | 0.0 | None | 4.3% | 0.05 |
| window-13 | ublkb13 | 13266.9 | 138.2 | 0.147 | 8393.4 | 0.027 | 33.5% | 2.23 |
| window-13 | dm-10 | 10219.4 | 193.6 | 0.003 | 0.0 | None | 4.1% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.0% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.9% | 0.0% |
| window-02 | 0.9% | 0.0% |
| window-03 | 0.9% | 0.0% |
| window-04 | 1.0% | 0.0% |
| window-05 | 1.1% | 0.0% |
| window-06 | 1.2% | 0.0% |
| window-07 | 0.9% | 0.0% |
| window-08 | 0.8% | 0.0% |
| window-09 | 0.9% | 0.0% |
| window-10 | 0.9% | 0.0% |
| window-11 | 1.0% | 0.0% |
| window-12 | 1.0% | 0.0% |
| window-13 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
