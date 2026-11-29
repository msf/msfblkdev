# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 100.639, 'device_write_bytes': 13931319296, 'backing_write_bytes': 22104875008, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.79', '1.21', '1.39'], 'mem_available_kib': 50240524, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.60', '1.69', '1.58']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11470.0 | 126 | 305 | 2.4217 | 37 | 74 | 288 | 2694 |
| window-01 | 1459013 | 11171.5 | 9049 | 24473 | 2.7045 | 33 | 75 | 443 | 9163 |
| window-02 | 1485927 | 11147.2 | 9193 | 26092 | 2.838 | 33 | 75 | 454 | 9351 |
| window-03 | 1489504 | 11073.4 | 9225 | 26325 | 2.8534 | 34 | 76 | 457 | 9611 |
| window-04 | 1487922 | 11114.4 | 9206 | 26517 | 2.8801 | 67 | 75 | 450 | 9624 |
| window-05 | 1489393 | 11092.3 | 9238 | 26309 | 2.848 | 0 | 76 | 457 | 9239 |
| window-06 | 1485831 | 11103.9 | 9210 | 26285 | 2.854 | 34 | 75 | 451 | 9584 |
| window-07 | 1486760 | 11107.1 | 9196 | 26207 | 2.8498 | 67 | 75 | 452 | 9754 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| integrity_check_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| integrity_check_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | msfblkd | 742003 | 14.0% | 0.1% | 85.8% | 2532.5 | 17.4 |
| load | iou-wrk-741995 | 742113 | 2.3% | 0.1% | 97.6% | 130.3 | 4.8 |
| load | msfblk-cleaner | 741995 | 1.9% | 0.0% | 98.0% | 266.5 | 0.4 |
| calibration | msfblkd | 742003 | 21.3% | 0.3% | 78.4% | 20482.7 | 84.8 |
| calibration | iou-wrk-742003 | 742041 | 3.1% | 0.0% | 96.8% | 6215.4 | 1.5 |
| calibration | msfblk-cleaner | 741995 | 2.5% | 0.0% | 97.5% | 203.1 | 0.5 |
| calibration | iou-wrk-741995 | 742113 | 1.8% | 0.0% | 98.2% | 97.8 | 2.5 |
| window-01 | msfblkd | 742003 | 22.9% | 0.3% | 76.8% | 19337.5 | 99.4 |
| window-01 | iou-wrk-742003 | 742041 | 3.3% | 0.0% | 96.7% | 6185.2 | 1.2 |
| window-01 | msfblk-cleaner | 741995 | 3.0% | 0.0% | 97.0% | 283.9 | 0.8 |
| window-01 | iou-wrk-741995 | 742113 | 2.8% | 0.2% | 97.0% | 138.8 | 14.9 |
| window-02 | msfblkd | 742003 | 23.6% | 0.3% | 76.1% | 19171.1 | 98.3 |
| window-02 | iou-wrk-742003 | 742041 | 3.3% | 0.0% | 96.7% | 6159.2 | 1.7 |
| window-02 | msfblk-cleaner | 741995 | 3.2% | 0.0% | 96.8% | 292.2 | 1.1 |
| window-02 | iou-wrk-741995 | 742113 | 3.0% | 0.2% | 96.8% | 143.0 | 16.7 |
| window-03 | msfblkd | 742003 | 23.9% | 0.2% | 75.9% | 19034.1 | 97.1 |
| window-03 | msfblk-cleaner | 741995 | 3.3% | 0.0% | 96.7% | 290.6 | 0.8 |
| window-03 | iou-wrk-742003 | 742041 | 3.3% | 0.0% | 96.7% | 6129.0 | 1.3 |
| window-03 | iou-wrk-741995 | 742113 | 3.0% | 0.2% | 96.8% | 142.1 | 17.2 |
| window-04 | msfblkd | 742003 | 24.1% | 0.3% | 75.6% | 19059.0 | 97.4 |
| window-04 | msfblk-cleaner | 741995 | 3.3% | 0.0% | 96.7% | 294.4 | 1.1 |
| window-04 | iou-wrk-741995 | 742113 | 3.1% | 0.3% | 96.6% | 144.1 | 24.4 |
| window-04 | iou-wrk-742003 | 744234 | 2.6% | 0.0% | 97.4% | 5287.1 | 1.1 |
| window-05 | msfblkd | 742003 | 24.1% | 0.3% | 75.6% | 19023.9 | 96.9 |
| window-05 | msfblk-cleaner | 741995 | 3.4% | 0.0% | 96.6% | 291.5 | 1.1 |
| window-05 | iou-wrk-741995 | 742113 | 3.1% | 0.3% | 96.6% | 142.6 | 23.3 |
| window-05 | iou-wrk-742003 | 744234 | 3.1% | 0.0% | 96.9% | 6147.5 | 1.3 |
| window-06 | msfblkd | 742003 | 24.2% | 0.2% | 75.5% | 19038.0 | 95.2 |
| window-06 | msfblk-cleaner | 741995 | 3.4% | 0.0% | 96.5% | 293.0 | 1.0 |
| window-06 | iou-wrk-741995 | 742113 | 3.2% | 0.2% | 96.5% | 143.4 | 21.4 |
| window-06 | iou-wrk-742003 | 744234 | 3.1% | 0.0% | 96.9% | 6146.0 | 1.1 |
| window-07 | msfblkd | 742003 | 24.2% | 0.3% | 75.5% | 19017.3 | 98.6 |
| window-07 | msfblk-cleaner | 741995 | 3.4% | 0.0% | 96.6% | 290.0 | 1.1 |
| window-07 | iou-wrk-741995 | 742113 | 3.2% | 0.3% | 96.5% | 141.8 | 27.1 |
| window-07 | iou-wrk-742003 | 744234 | 3.0% | 0.0% | 96.9% | 6136.3 | 1.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1571.1 | 131.7 | 0.769 | 388.9 | 0.118 | 11.7% | 1.25 |
| load | dm-10 | 2327.3 | 209.0 | 0.019 | 0.0 | None | 6.0% | 0.07 |
| calibration | ublkb13 | 15417.7 | 63.0 | 0.051 | 6202.9 | 0.028 | 22.1% | 0.96 |
| calibration | dm-10 | 7095.2 | 152.7 | 0.004 | 0.0 | None | 4.3% | 0.05 |
| window-01 | ublkb13 | 15843.2 | 65.3 | 0.053 | 6176.7 | 0.03 | 26.0% | 1.03 |
| window-01 | dm-10 | 7349.2 | 176.7 | 0.005 | 0.0 | None | 5.6% | 0.06 |
| window-02 | ublkb13 | 15772.2 | 65.0 | 0.057 | 6150.5 | 0.03 | 26.6% | 1.09 |
| window-02 | dm-10 | 7410.9 | 184.6 | 0.005 | 0.0 | None | 6.3% | 0.07 |
| window-03 | ublkb13 | 15682.4 | 64.7 | 0.06 | 6120.3 | 0.03 | 26.6% | 1.13 |
| window-03 | dm-10 | 7384.1 | 184.6 | 0.006 | 0.0 | None | 6.3% | 0.07 |
| window-04 | ublkb13 | 15729.5 | 64.9 | 0.063 | 6133.4 | 0.03 | 26.6% | 1.17 |
| window-04 | dm-10 | 7417.6 | 186.8 | 0.006 | 0.0 | None | 6.5% | 0.08 |
| window-05 | ublkb13 | 15742.0 | 64.9 | 0.064 | 6138.8 | 0.03 | 26.5% | 1.2 |
| window-05 | dm-10 | 7406.6 | 184.9 | 0.006 | 0.0 | None | 6.5% | 0.08 |
| window-06 | ublkb13 | 15743.2 | 64.9 | 0.067 | 6137.2 | 0.03 | 26.6% | 1.24 |
| window-06 | dm-10 | 7412.2 | 185.3 | 0.006 | 0.0 | None | 6.7% | 0.08 |
| window-07 | ublkb13 | 15717.3 | 64.8 | 0.067 | 6127.6 | 0.03 | 26.5% | 1.24 |
| window-07 | dm-10 | 7393.4 | 184.7 | 0.006 | 0.0 | None | 6.9% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.8% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |
| window-05 | 0.7% | 0.0% |
| window-06 | 0.7% | 0.0% |
| window-07 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
