# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 108.924, 'device_write_bytes': 13931958272, 'backing_write_bytes': 22135603200, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-19-g6acca31', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.12', '1.72', '1.84'], 'mem_available_kib': 50303484, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['2.16', '2.35', '2.21']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7440.9 | 129 | 351 | 2.7169 | 37 | 147 | 415 | 3613 |
| window-01 | 1382164 | 7193.0 | 8825 | 25132 | 2.8478 | 33 | 153 | 447 | 11727 |
| window-02 | 1401089 | 6890.3 | 8956 | 26933 | 3.007 | 34 | 161 | 477 | 12429 |
| window-03 | 1399383 | 6681.9 | 8971 | 27507 | 3.0662 | 34 | 165 | 505 | 12793 |
| window-04 | 1395460 | 6665.4 | 8937 | 26850 | 3.0041 | 34 | 163 | 534 | 12821 |
| window-05 | 1396722 | 6761.1 | 8961 | 26602 | 2.9686 | 34 | 162 | 506 | 12731 |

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
| load | msfblkd | 861713 | 9.4% | 0.1% | 90.5% | 3066.9 | 27.0 |
| load | iou-wrk-861713 | 861724 | 8.6% | 0.1% | 91.3% | 1848.4 | 4.5 |
| load | msfblk-cleaner | 861704 | 3.9% | 0.0% | 96.1% | 136.8 | 0.3 |
| calibration | msfblkd | 861713 | 17.5% | 0.3% | 82.2% | 19441.1 | 140.7 |
| calibration | iou-wrk-861713 | 862028 | 12.0% | 0.2% | 87.7% | 9950.0 | 6.1 |
| calibration | iou-wrk-861713 | 861724 | 7.9% | 0.2% | 91.9% | 8190.6 | 4.4 |
| calibration | msfblk-cleaner | 861704 | 3.1% | 0.0% | 96.9% | 96.7 | 0.0 |
| window-01 | msfblkd | 861713 | 16.4% | 0.3% | 83.3% | 18323.1 | 145.8 |
| window-01 | msfblk-cleaner | 861704 | 3.9% | 0.0% | 96.1% | 114.5 | 0.8 |
| window-01 | iou-wrk-861713 | 862449 | 2.8% | 0.0% | 97.2% | 1650.4 | 1.6 |
| window-02 | msfblkd | 861713 | 16.2% | 0.3% | 83.5% | 17659.5 | 149.5 |
| window-02 | iou-wrk-861713 | 862966 | 7.7% | 0.1% | 92.2% | 4874.1 | 4.8 |
| window-02 | msfblk-cleaner | 861704 | 3.9% | 0.0% | 96.1% | 120.0 | 1.0 |
| window-03 | msfblkd | 861713 | 16.5% | 0.3% | 83.2% | 17284.0 | 148.8 |
| window-03 | msfblk-cleaner | 861704 | 4.0% | 0.0% | 96.0% | 121.8 | 1.1 |
| window-03 | iou-wrk-861713 | 864206 | 1.9% | 0.0% | 98.1% | 970.4 | 1.1 |
| window-04 | msfblkd | 861713 | 16.8% | 0.4% | 82.9% | 17246.7 | 153.4 |
| window-04 | msfblk-cleaner | 861704 | 4.0% | 0.0% | 95.9% | 121.1 | 1.6 |
| window-04 | iou-wrk-861713 | 866950 | 1.1% | 0.0% | 98.9% | 407.7 | 0.8 |
| window-05 | msfblkd | 861713 | 16.9% | 0.3% | 82.9% | 17469.4 | 149.3 |
| window-05 | iou-wrk-861713 | 867208 | 7.1% | 0.1% | 92.8% | 4630.9 | 4.7 |
| window-05 | msfblk-cleaner | 861704 | 4.0% | 0.0% | 96.0% | 122.7 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1454.2 | 121.7 | 0.955 | 360.9 | 0.275 | 18.4% | 1.49 |
| load | dm-11 | 1172.4 | 195.8 | 0.039 | 0.0 | None | 7.1% | 0.08 |
| calibration | ublkb13 | 10449.4 | 43.8 | 0.084 | 4472.7 | 0.085 | 42.4% | 1.26 |
| calibration | dm-11 | 9196.3 | 154.0 | 0.004 | 0.0 | None | 5.9% | 0.06 |
| window-01 | ublkb13 | 10397.2 | 44.1 | 0.1 | 4378.7 | 0.097 | 47.1% | 1.46 |
| window-01 | dm-11 | 9037.0 | 166.7 | 0.005 | 0.0 | None | 6.3% | 0.07 |
| window-02 | ublkb13 | 9954.0 | 42.4 | 0.114 | 4229.9 | 0.104 | 48.4% | 1.58 |
| window-02 | dm-11 | 8713.2 | 178.2 | 0.005 | 0.0 | None | 6.8% | 0.07 |
| window-03 | ublkb13 | 9668.1 | 41.3 | 0.122 | 4131.8 | 0.106 | 48.7% | 1.62 |
| window-03 | dm-11 | 8530.5 | 178.7 | 0.005 | 0.0 | None | 7.2% | 0.08 |
| window-04 | ublkb13 | 9639.6 | 41.2 | 0.122 | 4121.4 | 0.104 | 48.1% | 1.61 |
| window-04 | dm-11 | 8512.6 | 177.6 | 0.005 | 0.0 | None | 7.3% | 0.08 |
| window-05 | ublkb13 | 9796.0 | 41.8 | 0.121 | 4173.7 | 0.103 | 48.2% | 1.61 |
| window-05 | dm-11 | 8607.3 | 177.1 | 0.006 | 0.0 | None | 7.5% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.8% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.6% | 0.0% |
| window-04 | 0.9% | 0.0% |
| window-05 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
