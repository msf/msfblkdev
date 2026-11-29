# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.291, 'device_write_bytes': 13931417600, 'backing_write_bytes': 22165319680, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-18-g7d7a2ea-dirty', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.72', '1.57', '1.82'], 'mem_available_kib': 50113880, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.73', '1.88', '1.89']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8580.3 | 128 | 313 | 2.4445 | 37 | 128 | 311 | 3215 |
| window-01 | 1390470 | 8817.0 | 8748 | 24876 | 2.8436 | 33 | 119 | 381 | 9286 |
| window-02 | 1417922 | 8283.6 | 8930 | 26995 | 3.0228 | 34 | 124 | 486 | 11318 |
| window-03 | 1416392 | 8216.0 | 8931 | 26668 | 2.9861 | 34 | 125 | 496 | 12520 |
| window-04 | 1414794 | 8181.1 | 8917 | 26356 | 2.9556 | 33 | 126 | 529 | 11785 |
| window-05 | 1415329 | 8068.9 | 8952 | 26364 | 2.9449 | 34 | 126 | 547 | 12522 |
| window-06 | 1410335 | 8067.8 | 8914 | 26669 | 2.9918 | 33 | 126 | 580 | 12364 |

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
| load | msfblkd | 857197 | 8.3% | 0.1% | 91.6% | 2753.7 | 16.5 |
| load | iou-wrk-857197 | 857298 | 7.3% | 0.0% | 92.7% | 1675.1 | 2.5 |
| load | msfblk-cleaner | 857188 | 2.9% | 0.0% | 97.1% | 152.9 | 0.2 |
| calibration | msfblkd | 857197 | 16.5% | 0.3% | 83.2% | 21291.2 | 151.8 |
| calibration | iou-wrk-857197 | 857630 | 10.2% | 0.0% | 89.8% | 11645.5 | 2.3 |
| calibration | iou-wrk-857197 | 857298 | 2.5% | 0.0% | 97.5% | 3812.2 | 0.4 |
| calibration | msfblk-cleaner | 857188 | 2.3% | 0.0% | 97.7% | 90.7 | 0.0 |
| window-01 | msfblkd | 857197 | 17.1% | 0.2% | 82.6% | 21262.1 | 149.7 |
| window-01 | msfblk-cleaner | 857188 | 3.6% | 0.0% | 96.4% | 131.1 | 0.3 |
| window-01 | iou-wrk-857197 | 857298 | 1.2% | 0.0% | 98.8% | 812.4 | 0.8 |
| window-02 | msfblkd | 857197 | 17.4% | 0.3% | 82.3% | 20178.3 | 148.7 |
| window-02 | iou-wrk-857197 | 857996 | 9.8% | 0.0% | 90.2% | 9540.4 | 5.1 |
| window-02 | msfblk-cleaner | 857188 | 4.3% | 0.0% | 95.7% | 131.7 | 0.3 |
| window-03 | msfblkd | 857197 | 17.5% | 0.3% | 82.3% | 20090.9 | 146.8 |
| window-03 | msfblk-cleaner | 857188 | 4.3% | 0.0% | 95.7% | 129.2 | 0.3 |
| window-03 | iou-wrk-857197 | 858831 | 2.6% | 0.0% | 97.4% | 1876.2 | 0.8 |
| window-04 | msfblkd | 857197 | 17.5% | 0.3% | 82.2% | 20027.0 | 145.7 |
| window-04 | iou-wrk-857197 | 858924 | 11.0% | 0.0% | 88.9% | 10534.0 | 3.9 |
| window-04 | msfblk-cleaner | 857188 | 4.4% | 0.0% | 95.6% | 126.4 | 0.2 |
| window-05 | msfblkd | 857197 | 17.5% | 0.3% | 82.2% | 19812.1 | 146.7 |
| window-05 | iou-wrk-857197 | 859346 | 10.0% | 0.0% | 90.0% | 9231.5 | 4.6 |
| window-05 | msfblk-cleaner | 857188 | 4.4% | 0.0% | 95.6% | 125.5 | 0.2 |
| window-06 | msfblkd | 857197 | 17.6% | 0.3% | 82.1% | 19826.6 | 146.8 |
| window-06 | iou-wrk-857197 | 860060 | 5.1% | 0.0% | 94.8% | 4161.1 | 2.9 |
| window-06 | msfblk-cleaner | 857188 | 4.5% | 0.0% | 95.5% | 127.0 | 0.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1548.0 | 129.6 | 0.853 | 383.0 | 0.168 | 14.4% | 1.38 |
| load | dm-12 | 3194.7 | 215.2 | 0.015 | 0.0 | None | 6.7% | 0.07 |
| calibration | ublkb13 | 12086.3 | 50.2 | 0.083 | 5059.9 | 0.067 | 39.0% | 1.34 |
| calibration | dm-12 | 35702.2 | 241.5 | 0.001 | 0.0 | None | 5.5% | 0.06 |
| window-01 | ublkb13 | 12652.4 | 52.9 | 0.087 | 5126.3 | 0.068 | 40.5% | 1.46 |
| window-01 | dm-12 | 36123.0 | 270.2 | 0.001 | 0.0 | None | 7.1% | 0.08 |
| window-02 | ublkb13 | 11884.8 | 49.9 | 0.107 | 4861.8 | 0.072 | 41.4% | 1.62 |
| window-02 | dm-12 | 34237.4 | 264.1 | 0.002 | 0.0 | None | 8.8% | 0.1 |
| window-03 | ublkb13 | 11798.4 | 49.6 | 0.114 | 4833.1 | 0.073 | 41.6% | 1.69 |
| window-03 | dm-12 | 34370.7 | 261.8 | 0.002 | 0.0 | None | 8.9% | 0.1 |
| window-04 | ublkb13 | 11746.1 | 49.3 | 0.114 | 4814.4 | 0.073 | 41.6% | 1.69 |
| window-04 | dm-12 | 34236.8 | 259.1 | 0.002 | 0.0 | None | 9.1% | 0.1 |
| window-05 | ublkb13 | 11614.0 | 48.8 | 0.115 | 4771.5 | 0.073 | 41.9% | 1.68 |
| window-05 | dm-12 | 33917.4 | 256.0 | 0.002 | 0.0 | None | 9.4% | 0.1 |
| window-06 | ublkb13 | 11605.0 | 48.8 | 0.113 | 4765.9 | 0.073 | 41.9% | 1.67 |
| window-06 | dm-12 | 33925.1 | 258.1 | 0.002 | 0.0 | None | 9.4% | 0.1 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.6% | 0.0% |
| window-05 | 0.7% | 0.0% |
| window-06 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
