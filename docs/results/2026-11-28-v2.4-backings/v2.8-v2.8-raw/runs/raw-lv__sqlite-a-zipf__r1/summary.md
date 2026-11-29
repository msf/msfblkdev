# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 100.95, 'device_write_bytes': 13931356160, 'backing_write_bytes': 22073180160, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.98', '1.66', '1.68'], 'mem_available_kib': 50412360, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.31', '1.42', '1.48']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11511.1 | 120 | 285 | 2.3729 | 37 | 74 | 275 | 2747 |
| window-01 | 1531762 | 11380.9 | 9032 | 22830 | 2.5275 | 67 | 75 | 428 | 8000 |
| window-02 | 1562824 | 11328.8 | 9191 | 21893 | 2.3819 | 34 | 75 | 446 | 8301 |
| window-03 | 1566950 | 11305.5 | 9231 | 25122 | 2.7214 | 0 | 75 | 449 | 8075 |
| window-04 | 1564351 | 11394.0 | 9203 | 21510 | 2.3372 | 34 | 75 | 442 | 7888 |
| window-05 | 1566532 | 11272.3 | 9238 | 25064 | 2.7132 | 33 | 75 | 446 | 8401 |
| window-06 | 1562762 | 11317.3 | 9208 | 22493 | 2.4428 | 34 | 74 | 437 | 8518 |
| window-07 | 1564068 | 11226.8 | 9201 | 24845 | 2.7001 | 33 | 75 | 454 | 8525 |
| window-08 | 1566476 | 11223.0 | 9222 | 23125 | 2.5075 | 68 | 76 | 458 | 8403 |
| window-09 | 1565337 | 11260.2 | 9214 | 24004 | 2.6051 | 34 | 75 | 450 | 8480 |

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
| load | msfblkd | 730009 | 14.0% | 0.1% | 85.9% | 2544.0 | 17.5 |
| load | iou-wrk-730001 | 730112 | 2.3% | 0.1% | 97.6% | 129.7 | 4.1 |
| load | msfblk-cleaner | 730001 | 1.9% | 0.0% | 98.0% | 265.3 | 0.4 |
| calibration | msfblkd | 730009 | 20.2% | 0.4% | 79.4% | 20283.4 | 98.3 |
| calibration | iou-wrk-730009 | 730020 | 3.1% | 0.0% | 96.9% | 6219.8 | 1.0 |
| calibration | msfblk-cleaner | 730001 | 2.1% | 0.0% | 97.9% | 206.1 | 0.0 |
| calibration | iou-wrk-730001 | 730112 | 1.9% | 0.1% | 98.0% | 99.8 | 6.5 |
| window-01 | msfblkd | 730009 | 22.0% | 0.3% | 77.7% | 19588.9 | 88.5 |
| window-01 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6289.0 | 1.5 |
| window-01 | msfblk-cleaner | 730001 | 2.7% | 0.0% | 97.3% | 258.8 | 0.6 |
| window-01 | iou-wrk-730001 | 730112 | 2.5% | 0.1% | 97.4% | 126.4 | 11.9 |
| window-02 | msfblkd | 730009 | 21.9% | 0.3% | 77.9% | 19331.5 | 88.2 |
| window-02 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6246.9 | 1.5 |
| window-02 | msfblk-cleaner | 730001 | 2.5% | 0.0% | 97.5% | 233.0 | 0.4 |
| window-02 | iou-wrk-730001 | 730112 | 2.4% | 0.2% | 97.4% | 113.9 | 13.8 |
| window-03 | msfblkd | 730009 | 23.0% | 0.3% | 76.8% | 19379.3 | 88.8 |
| window-03 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6247.5 | 1.4 |
| window-03 | msfblk-cleaner | 730001 | 3.0% | 0.0% | 97.0% | 278.5 | 0.9 |
| window-03 | iou-wrk-730001 | 730112 | 2.9% | 0.2% | 96.9% | 136.4 | 18.4 |
| window-04 | msfblkd | 730009 | 21.8% | 0.3% | 78.0% | 19409.5 | 89.4 |
| window-04 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6281.1 | 1.2 |
| window-04 | msfblk-cleaner | 730001 | 2.6% | 0.0% | 97.4% | 230.2 | 0.7 |
| window-04 | iou-wrk-730001 | 730112 | 2.4% | 0.2% | 97.4% | 112.4 | 17.4 |
| window-05 | msfblkd | 730009 | 23.2% | 0.3% | 76.6% | 19339.5 | 89.0 |
| window-05 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6236.1 | 1.3 |
| window-05 | msfblk-cleaner | 730001 | 3.1% | 0.0% | 96.9% | 275.6 | 1.1 |
| window-05 | iou-wrk-730001 | 730112 | 3.0% | 0.2% | 96.8% | 135.0 | 20.3 |
| window-06 | msfblkd | 730009 | 22.5% | 0.3% | 77.3% | 19310.7 | 88.2 |
| window-06 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6247.1 | 1.0 |
| window-06 | msfblk-cleaner | 730001 | 2.8% | 0.0% | 97.2% | 240.6 | 0.5 |
| window-06 | iou-wrk-730001 | 730112 | 2.6% | 0.2% | 97.2% | 117.6 | 14.9 |
| window-07 | msfblkd | 730009 | 23.2% | 0.3% | 76.5% | 19251.8 | 88.9 |
| window-07 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6202.5 | 1.4 |
| window-07 | msfblk-cleaner | 730001 | 3.1% | 0.0% | 96.9% | 271.0 | 0.8 |
| window-07 | iou-wrk-730001 | 730112 | 3.0% | 0.2% | 96.8% | 132.8 | 15.2 |
| window-08 | msfblkd | 730009 | 22.5% | 0.3% | 77.2% | 19238.1 | 87.5 |
| window-08 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6204.4 | 1.2 |
| window-08 | msfblk-cleaner | 730001 | 2.8% | 0.0% | 97.2% | 244.2 | 0.6 |
| window-08 | iou-wrk-730001 | 730112 | 2.7% | 0.1% | 97.2% | 119.6 | 12.8 |
| window-09 | msfblkd | 730009 | 23.1% | 0.3% | 76.6% | 19230.5 | 88.9 |
| window-09 | iou-wrk-730009 | 730020 | 3.4% | 0.0% | 96.6% | 6217.5 | 1.4 |
| window-09 | msfblk-cleaner | 730001 | 3.0% | 0.0% | 97.0% | 261.1 | 0.7 |
| window-09 | iou-wrk-730001 | 730112 | 2.9% | 0.2% | 96.9% | 127.6 | 16.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1566.1 | 131.3 | 0.792 | 387.8 | 0.115 | 11.5% | 1.29 |
| load | dm-10 | 2316.3 | 208.0 | 0.018 | 0.0 | None | 6.0% | 0.07 |
| calibration | ublkb13 | 14655.0 | 60.1 | 0.046 | 6206.3 | 0.027 | 21.5% | 0.85 |
| calibration | dm-10 | 7001.8 | 142.5 | 0.002 | 0.0 | None | 3.3% | 0.03 |
| window-01 | ublkb13 | 15293.2 | 63.2 | 0.045 | 6281.2 | 0.03 | 25.6% | 0.88 |
| window-01 | dm-10 | 7254.6 | 159.8 | 0.005 | 0.0 | None | 5.0% | 0.06 |
| window-02 | ublkb13 | 15184.7 | 62.8 | 0.052 | 6239.9 | 0.03 | 26.0% | 0.98 |
| window-02 | dm-10 | 7092.5 | 149.5 | 0.005 | 0.0 | None | 5.1% | 0.06 |
| window-03 | ublkb13 | 15186.1 | 62.8 | 0.049 | 6239.4 | 0.03 | 26.2% | 0.93 |
| window-03 | dm-10 | 7336.6 | 170.9 | 0.005 | 0.0 | None | 6.1% | 0.07 |
| window-04 | ublkb13 | 15282.4 | 63.2 | 0.056 | 6274.2 | 0.03 | 26.2% | 1.04 |
| window-04 | dm-10 | 7104.5 | 147.6 | 0.005 | 0.0 | None | 5.2% | 0.06 |
| window-05 | ublkb13 | 15157.5 | 62.7 | 0.054 | 6228.0 | 0.03 | 26.4% | 1.0 |
| window-05 | dm-10 | 7315.0 | 170.0 | 0.006 | 0.0 | None | 6.3% | 0.07 |
| window-06 | ublkb13 | 15188.5 | 62.8 | 0.06 | 6239.9 | 0.03 | 26.4% | 1.09 |
| window-06 | dm-10 | 7135.5 | 153.4 | 0.005 | 0.0 | None | 5.7% | 0.07 |
| window-07 | ublkb13 | 15066.0 | 62.3 | 0.059 | 6194.5 | 0.03 | 26.6% | 1.07 |
| window-07 | dm-10 | 7264.9 | 168.2 | 0.006 | 0.0 | None | 6.4% | 0.07 |
| window-08 | ublkb13 | 15058.4 | 62.3 | 0.056 | 6197.1 | 0.03 | 26.1% | 1.02 |
| window-08 | dm-10 | 7126.2 | 156.2 | 0.005 | 0.0 | None | 5.8% | 0.07 |
| window-09 | ublkb13 | 15110.7 | 62.5 | 0.062 | 6209.8 | 0.03 | 26.7% | 1.13 |
| window-09 | dm-10 | 7216.8 | 162.8 | 0.006 | 0.0 | None | 6.1% | 0.07 |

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
| window-08 | 0.7% | 0.0% |
| window-09 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
