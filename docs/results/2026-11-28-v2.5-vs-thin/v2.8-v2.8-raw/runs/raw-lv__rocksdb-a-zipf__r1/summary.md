# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 166.438, 'device_write_bytes': 23912476672, 'backing_write_bytes': 34204049408, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.28', '2.00', '2.24'], 'mem_available_kib': 50002556, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.77', '1.99', '2.07']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 10408.4 | 180 | 487 | 2.7067 | 508 | 138 | 228 | 775 |
| window-01 | 1023024 | 9034.7 | 14594 | 20473 | 1.4028 | 79683 | 148 | 246 | 5621 |
| window-02 | 645989 | 8852.6 | 10147 | 14315 | 1.4107 | 60520 | 150 | 251 | 6209 |
| window-03 | 586697 | 8824.2 | 8814 | 12657 | 1.4361 | 51538 | 151 | 249 | 5933 |
| window-04 | 613453 | 8839.8 | 9999 | 14298 | 1.43 | 61265 | 150 | 254 | 6984 |
| window-05 | 565395 | 8738.5 | 9739 | 13576 | 1.3939 | 59471 | 150 | 255 | 7102 |
| window-06 | 534995 | 8848.4 | 8951 | 12726 | 1.4217 | 57250 | 149 | 251 | 7032 |
| window-07 | 550793 | 8895.6 | 8712 | 12255 | 1.4066 | 51446 | 149 | 247 | 6302 |
| window-08 | 582595 | 8796.5 | 9749 | 13711 | 1.4063 | 60677 | 150 | 247 | 6883 |
| window-09 | 550698 | 8858.4 | 8543 | 12319 | 1.442 | 51021 | 150 | 251 | 6281 |
| window-10 | 594062 | 8899.9 | 9163 | 13282 | 1.4496 | 50451 | 149 | 248 | 5933 |
| window-11 | 597484 | 8846.2 | 10167 | 14194 | 1.3961 | 66401 | 148 | 246 | 7273 |
| window-12 | 541560 | 8796.3 | 8513 | 12533 | 1.4722 | 51054 | 150 | 251 | 6344 |
| window-13 | 586249 | 8865.8 | 9662 | 13587 | 1.4062 | 59117 | 149 | 244 | 6669 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| consistency_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| consistency_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | msfblkd | 710366 | 28.0% | 1.2% | 70.8% | 37116.5 | 147.9 |
| load | iou-wrk-710366 | 710481 | 3.9% | 0.0% | 96.1% | 10048.7 | 5.3 |
| load | msfblk-cleaner | 710358 | 1.1% | 0.0% | 98.9% | 45.6 | 0.3 |
| calibration | msfblkd | 710366 | 23.7% | 0.7% | 75.5% | 25149.6 | 99.9 |
| calibration | iou-wrk-710366 | 710481 | 3.8% | 0.0% | 96.2% | 7968.5 | 2.8 |
| calibration | msfblk-cleaner | 710358 | 2.7% | 0.0% | 97.3% | 258.9 | 0.4 |
| calibration | iou-wrk-710358 | 710601 | 2.3% | 0.0% | 97.6% | 127.4 | 2.0 |
| window-01 | msfblkd | 710366 | 24.2% | 0.9% | 74.9% | 26434.6 | 126.2 |
| window-01 | iou-wrk-710366 | 710481 | 4.4% | 0.0% | 95.5% | 8610.7 | 3.1 |
| window-01 | msfblk-cleaner | 710358 | 1.1% | 0.0% | 98.9% | 74.2 | 0.4 |
| window-02 | msfblkd | 710366 | 24.8% | 0.9% | 74.4% | 26192.9 | 125.5 |
| window-02 | iou-wrk-710366 | 710481 | 4.4% | 0.0% | 95.6% | 8424.1 | 2.7 |
| window-02 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.7% | 95.2 | 0.7 |
| window-03 | msfblkd | 710366 | 24.4% | 0.9% | 74.7% | 25970.5 | 122.2 |
| window-03 | iou-wrk-710366 | 710481 | 4.4% | 0.0% | 95.6% | 8379.9 | 2.4 |
| window-03 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.7% | 95.6 | 0.5 |
| window-04 | msfblkd | 710366 | 25.1% | 0.9% | 74.0% | 25952.7 | 124.1 |
| window-04 | iou-wrk-710366 | 710481 | 4.3% | 0.0% | 95.7% | 8375.1 | 3.0 |
| window-04 | msfblk-cleaner | 710358 | 1.4% | 0.0% | 98.6% | 99.8 | 0.6 |
| window-05 | msfblkd | 710366 | 25.5% | 0.9% | 73.6% | 25830.8 | 128.7 |
| window-05 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.6% | 102.2 | 0.8 |
| window-06 | msfblkd | 710366 | 25.6% | 0.9% | 73.5% | 26230.6 | 125.0 |
| window-06 | iou-wrk-710366 | 711953 | 4.0% | 0.0% | 96.0% | 8420.5 | 2.5 |
| window-06 | msfblk-cleaner | 710358 | 1.5% | 0.0% | 98.5% | 114.5 | 0.8 |
| window-06 | iou-wrk-710358 | 710601 | 1.0% | 0.0% | 98.9% | 56.1 | 2.9 |
| window-07 | msfblkd | 710366 | 25.0% | 0.9% | 74.2% | 26228.6 | 124.8 |
| window-07 | iou-wrk-710366 | 711953 | 4.1% | 0.0% | 95.9% | 8449.6 | 2.6 |
| window-07 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.7% | 93.5 | 0.6 |
| window-08 | msfblkd | 710366 | 25.2% | 0.9% | 73.9% | 26015.3 | 125.1 |
| window-08 | iou-wrk-710366 | 712358 | 4.0% | 0.0% | 96.0% | 8269.4 | 2.2 |
| window-08 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.7% | 102.4 | 0.4 |
| window-09 | msfblkd | 710366 | 25.1% | 0.9% | 74.1% | 26161.2 | 123.3 |
| window-09 | iou-wrk-710366 | 712358 | 4.1% | 0.0% | 95.9% | 8413.0 | 2.6 |
| window-09 | msfblk-cleaner | 710358 | 1.5% | 0.0% | 98.5% | 101.0 | 0.7 |
| window-10 | msfblkd | 710366 | 24.7% | 0.9% | 74.4% | 26194.0 | 123.6 |
| window-10 | iou-wrk-710366 | 712358 | 4.1% | 0.0% | 95.9% | 8444.3 | 2.1 |
| window-10 | msfblk-cleaner | 710358 | 1.3% | 0.0% | 98.7% | 102.5 | 0.7 |
| window-11 | msfblkd | 710366 | 25.5% | 0.9% | 73.6% | 26258.6 | 125.9 |
| window-11 | iou-wrk-710366 | 712358 | 4.0% | 0.0% | 96.0% | 8434.8 | 2.1 |
| window-11 | msfblk-cleaner | 710358 | 1.4% | 0.0% | 98.6% | 108.8 | 0.5 |
| window-11 | iou-wrk-710358 | 710601 | 1.0% | 0.0% | 99.0% | 53.2 | 2.9 |
| window-12 | msfblkd | 710366 | 25.1% | 0.9% | 74.0% | 26221.6 | 124.8 |
| window-12 | iou-wrk-710366 | 712358 | 4.0% | 0.0% | 96.0% | 8400.5 | 2.1 |
| window-12 | msfblk-cleaner | 710358 | 1.5% | 0.0% | 98.5% | 121.2 | 1.6 |
| window-12 | iou-wrk-710358 | 710601 | 1.1% | 0.1% | 98.8% | 59.3 | 4.7 |
| window-13 | msfblkd | 710366 | 25.3% | 0.9% | 73.9% | 26240.3 | 125.7 |
| window-13 | iou-wrk-710366 | 712358 | 4.0% | 0.0% | 95.9% | 8439.6 | 2.3 |
| window-13 | msfblk-cleaner | 710358 | 1.4% | 0.0% | 98.6% | 102.1 | 0.5 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 18715.2 | 132.5 | 0.085 | 12185.4 | 0.023 | 39.1% | 1.9 |
| load | dm-10 | 13289.8 | 189.5 | 0.003 | 0.0 | None | 4.7% | 0.05 |
| calibration | ublkb13 | 12102.8 | 72.0 | 0.042 | 7956.9 | 0.025 | 28.2% | 0.71 |
| calibration | dm-10 | 9489.9 | 194.0 | 0.004 | 0.0 | None | 5.5% | 0.06 |
| window-01 | ublkb13 | 13439.9 | 122.5 | 0.125 | 8599.7 | 0.027 | 33.1% | 1.96 |
| window-01 | dm-10 | 10033.1 | 171.8 | 0.003 | 0.0 | None | 3.8% | 0.04 |
| window-02 | ublkb13 | 13246.5 | 132.2 | 0.146 | 8412.1 | 0.028 | 33.1% | 2.21 |
| window-02 | dm-10 | 10119.9 | 186.5 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-03 | ublkb13 | 13131.2 | 125.8 | 0.138 | 8368.2 | 0.027 | 32.6% | 2.08 |
| window-03 | dm-10 | 9983.0 | 180.6 | 0.003 | 0.0 | None | 4.1% | 0.04 |
| window-04 | ublkb13 | 13210.6 | 136.7 | 0.153 | 8362.7 | 0.027 | 33.3% | 2.31 |
| window-04 | dm-10 | 10212.0 | 195.5 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-05 | ublkb13 | 13174.2 | 142.9 | 0.16 | 8303.5 | 0.028 | 33.5% | 2.4 |
| window-05 | dm-10 | 10215.5 | 199.2 | 0.003 | 0.0 | None | 4.4% | 0.05 |
| window-06 | ublkb13 | 13307.5 | 140.8 | 0.156 | 8407.5 | 0.027 | 33.4% | 2.37 |
| window-06 | dm-10 | 10353.7 | 200.1 | 0.003 | 0.0 | None | 4.4% | 0.05 |
| window-07 | ublkb13 | 13294.5 | 133.7 | 0.144 | 8437.4 | 0.027 | 32.6% | 2.2 |
| window-07 | dm-10 | 10156.1 | 188.0 | 0.003 | 0.0 | None | 4.0% | 0.04 |
| window-08 | ublkb13 | 13227.8 | 139.8 | 0.156 | 8357.5 | 0.027 | 33.0% | 2.35 |
| window-08 | dm-10 | 10239.9 | 196.6 | 0.003 | 0.0 | None | 4.3% | 0.05 |
| window-09 | ublkb13 | 13215.0 | 130.4 | 0.145 | 8400.7 | 0.027 | 32.7% | 2.2 |
| window-09 | dm-10 | 10124.4 | 188.0 | 0.003 | 0.0 | None | 4.2% | 0.05 |
| window-10 | ublkb13 | 13258.2 | 130.1 | 0.14 | 8432.1 | 0.027 | 32.7% | 2.13 |
| window-10 | dm-10 | 10102.6 | 188.6 | 0.003 | 0.0 | None | 4.1% | 0.04 |
| window-11 | ublkb13 | 13348.4 | 143.3 | 0.159 | 8421.7 | 0.027 | 33.3% | 2.41 |
| window-11 | dm-10 | 10389.7 | 200.0 | 0.003 | 0.0 | None | 4.3% | 0.05 |
| window-12 | ublkb13 | 13205.4 | 131.5 | 0.144 | 8388.0 | 0.027 | 32.7% | 2.18 |
| window-12 | dm-10 | 10186.4 | 193.6 | 0.003 | 0.0 | None | 4.4% | 0.05 |
| window-13 | ublkb13 | 13320.4 | 138.8 | 0.155 | 8426.9 | 0.027 | 33.1% | 2.34 |
| window-13 | dm-10 | 10270.4 | 195.2 | 0.003 | 0.0 | None | 4.2% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.9% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.8% | 0.0% |
| window-02 | 0.8% | 0.0% |
| window-03 | 0.8% | 0.0% |
| window-04 | 0.9% | 0.0% |
| window-05 | 1.0% | 0.0% |
| window-06 | 1.0% | 0.0% |
| window-07 | 0.9% | 0.0% |
| window-08 | 1.0% | 0.0% |
| window-09 | 1.0% | 0.0% |
| window-10 | 0.9% | 0.0% |
| window-11 | 0.9% | 0.0% |
| window-12 | 0.9% | 0.0% |
| window-13 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
