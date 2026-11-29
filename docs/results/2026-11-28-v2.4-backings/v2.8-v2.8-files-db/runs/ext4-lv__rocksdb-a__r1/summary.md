# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 223.072, 'device_write_bytes': 23912615936, 'backing_write_bytes': 33802186752, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-18-g7d7a2ea', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.91', '1.48', '1.64'], 'mem_available_kib': 50418660, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.86', '2.04', '1.92']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7319.2 | 180 | 461 | 2.5614 | 508 | 216 | 334 | 1002 |
| window-01 | 990299 | 6785.4 | 18055 | 23669 | 1.3109 | 104658 | 218 | 335 | 8237 |
| window-02 | 489307 | 6596.7 | 9311 | 12621 | 1.3555 | 61360 | 224 | 345 | 8304 |
| window-03 | 468806 | 6567.4 | 10052 | 13310 | 1.3241 | 67071 | 221 | 358 | 9343 |
| window-04 | 416037 | 6517.0 | 7764 | 10674 | 1.3749 | 48173 | 226 | 359 | 8749 |
| window-05 | 478032 | 6647.2 | 10421 | 13632 | 1.308 | 69507 | 218 | 353 | 8972 |
| window-06 | 409192 | 6564.0 | 7898 | 10891 | 1.379 | 49946 | 224 | 360 | 8783 |
| window-07 | 462176 | 6593.0 | 9359 | 12369 | 1.3216 | 61147 | 221 | 354 | 9117 |
| window-08 | 440518 | 6616.7 | 9230 | 12314 | 1.334 | 59865 | 220 | 351 | 9170 |
| window-09 | 425730 | 6650.9 | 8120 | 11056 | 1.3616 | 51787 | 223 | 348 | 9045 |
| window-10 | 467704 | 6434.0 | 9912 | 12971 | 1.3086 | 63088 | 227 | 363 | 9375 |
| window-11 | 420922 | 6628.2 | 8874 | 11910 | 1.342 | 59939 | 220 | 350 | 9205 |
| window-12 | 423114 | 6639.0 | 7940 | 11045 | 1.3911 | 49710 | 223 | 348 | 8381 |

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
| load | msfblkd | 845703 | 20.1% | 0.9% | 79.0% | 34979.0 | 223.5 |
| load | iou-wrk-845703 | 847116 | 2.1% | 0.0% | 97.9% | 3364.8 | 1.5 |
| calibration | msfblkd | 845703 | 16.3% | 0.6% | 83.1% | 25068.1 | 190.6 |
| calibration | iou-wrk-845703 | 847230 | 12.0% | 0.1% | 87.9% | 15194.6 | 6.1 |
| calibration | msfblk-cleaner | 845694 | 3.1% | 0.0% | 96.9% | 106.2 | 0.0 |
| calibration | iou-wrk-845703 | 847116 | 3.0% | 0.0% | 97.0% | 3465.5 | 0.9 |
| window-01 | msfblkd | 845703 | 19.4% | 0.7% | 79.9% | 24535.4 | 183.4 |
| window-01 | iou-wrk-845703 | 847481 | 2.9% | 0.0% | 97.1% | 3165.2 | 1.6 |
| window-02 | msfblkd | 845703 | 19.3% | 0.7% | 80.0% | 24483.0 | 192.3 |
| window-02 | iou-wrk-845703 | 847576 | 9.9% | 0.0% | 90.1% | 12859.7 | 5.3 |
| window-02 | iou-wrk-845703 | 847481 | 2.6% | 0.0% | 97.4% | 2881.6 | 2.0 |
| window-02 | msfblk-cleaner | 845694 | 1.2% | 0.0% | 98.8% | 47.5 | 0.1 |
| window-03 | msfblkd | 845703 | 19.9% | 0.7% | 79.4% | 24258.8 | 188.4 |
| window-03 | iou-wrk-845703 | 847576 | 4.3% | 0.0% | 95.7% | 5411.8 | 2.2 |
| window-03 | iou-wrk-845703 | 847914 | 1.8% | 0.0% | 98.2% | 1773.9 | 1.3 |
| window-03 | msfblk-cleaner | 845694 | 1.3% | 0.0% | 98.7% | 53.2 | 0.2 |
| window-04 | msfblkd | 845703 | 19.1% | 0.7% | 80.2% | 24559.1 | 189.5 |
| window-04 | iou-wrk-845703 | 847999 | 9.0% | 0.0% | 90.9% | 10999.4 | 5.8 |
| window-04 | iou-wrk-845703 | 847914 | 3.9% | 0.0% | 96.1% | 5022.7 | 1.6 |
| window-04 | msfblk-cleaner | 845694 | 1.4% | 0.0% | 98.6% | 52.7 | 0.3 |
| window-05 | msfblkd | 845703 | 20.3% | 0.7% | 79.0% | 24432.8 | 185.2 |
| window-05 | iou-wrk-845703 | 848447 | 3.6% | 0.0% | 96.4% | 4028.7 | 1.5 |
| window-05 | iou-wrk-845703 | 848408 | 2.8% | 0.0% | 97.2% | 3791.6 | 1.2 |
| window-05 | msfblk-cleaner | 845694 | 1.4% | 0.0% | 98.6% | 49.2 | 0.1 |
| window-06 | msfblkd | 845703 | 19.4% | 0.7% | 79.9% | 24301.8 | 186.6 |
| window-06 | iou-wrk-845703 | 848447 | 11.1% | 0.0% | 88.9% | 14203.9 | 4.2 |
| window-06 | msfblk-cleaner | 845694 | 1.4% | 0.0% | 98.6% | 51.2 | 0.1 |
| window-07 | msfblkd | 845703 | 19.7% | 0.7% | 79.6% | 24297.8 | 186.4 |
| window-07 | iou-wrk-845703 | 848641 | 6.3% | 0.0% | 93.7% | 7883.9 | 2.5 |
| window-07 | iou-wrk-845703 | 848738 | 6.3% | 0.0% | 93.7% | 7404.0 | 3.9 |
| window-07 | msfblk-cleaner | 845694 | 1.2% | 0.0% | 98.8% | 47.8 | 0.2 |
| window-08 | msfblkd | 845703 | 20.0% | 0.7% | 79.2% | 24457.2 | 182.2 |
| window-08 | iou-wrk-845703 | 848892 | 6.3% | 0.0% | 93.7% | 7571.1 | 3.1 |
| window-08 | msfblk-cleaner | 845694 | 1.4% | 0.0% | 98.6% | 57.1 | 0.5 |
| window-09 | msfblkd | 845703 | 19.5% | 0.7% | 79.8% | 24462.8 | 183.7 |
| window-09 | iou-wrk-845703 | 849065 | 4.3% | 0.0% | 95.7% | 5588.2 | 2.4 |
| window-09 | msfblk-cleaner | 845694 | 1.3% | 0.0% | 98.7% | 46.3 | 0.1 |
| window-09 | iou-wrk-845703 | 849107 | 1.0% | 0.0% | 99.0% | 693.4 | 0.2 |
| window-10 | msfblkd | 845703 | 19.3% | 0.7% | 80.0% | 24033.0 | 185.7 |
| window-10 | iou-wrk-845703 | 849170 | 7.6% | 0.0% | 92.4% | 9731.6 | 3.6 |
| window-10 | iou-wrk-845703 | 849107 | 5.3% | 0.0% | 94.7% | 5855.7 | 3.1 |
| window-10 | msfblk-cleaner | 845694 | 1.3% | 0.0% | 98.7% | 46.6 | 0.1 |
| window-11 | msfblkd | 845703 | 20.0% | 0.7% | 79.3% | 24591.2 | 187.1 |
| window-11 | iou-wrk-845703 | 849313 | 6.6% | 0.0% | 93.4% | 8585.4 | 3.6 |
| window-11 | iou-wrk-845703 | 849107 | 6.1% | 0.0% | 93.9% | 6885.4 | 4.5 |
| window-11 | msfblk-cleaner | 845694 | 1.4% | 0.0% | 98.6% | 55.7 | 0.2 |
| window-12 | msfblkd | 845703 | 19.4% | 0.7% | 80.0% | 24390.3 | 182.4 |
| window-12 | iou-wrk-845703 | 849107 | 12.3% | 0.0% | 87.7% | 15501.4 | 7.7 |
| window-12 | msfblk-cleaner | 845694 | 1.3% | 0.0% | 98.7% | 47.5 | 0.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 14083.7 | 99.7 | 0.104 | 9169.8 | 0.049 | 54.6% | 1.98 |
| load | dm-12 | 50477.8 | 300.4 | 0.001 | 0.0 | None | 7.0% | 0.08 |
| calibration | ublkb13 | 9165.5 | 54.5 | 0.069 | 6025.8 | 0.063 | 43.7% | 1.02 |
| calibration | dm-12 | 42792.2 | 281.3 | 0.001 | 0.0 | None | 7.5% | 0.08 |
| window-01 | ublkb13 | 10428.4 | 119.0 | 0.192 | 6540.3 | 0.051 | 43.1% | 2.45 |
| window-01 | dm-12 | 31796.6 | 251.3 | 0.001 | 0.0 | None | 5.1% | 0.06 |
| window-02 | ublkb13 | 10155.5 | 120.7 | 0.202 | 6342.8 | 0.054 | 43.9% | 2.51 |
| window-02 | dm-12 | 33850.1 | 267.1 | 0.001 | 0.0 | None | 5.7% | 0.06 |
| window-03 | ublkb13 | 10205.6 | 135.1 | 0.229 | 6297.9 | 0.053 | 43.6% | 2.82 |
| window-03 | dm-12 | 32365.2 | 276.3 | 0.002 | 0.0 | None | 5.8% | 0.06 |
| window-04 | ublkb13 | 9989.6 | 117.0 | 0.205 | 6248.8 | 0.055 | 44.2% | 2.53 |
| window-04 | dm-12 | 34330.6 | 266.9 | 0.001 | 0.0 | None | 6.0% | 0.06 |
| window-05 | ublkb13 | 10375.3 | 139.2 | 0.232 | 6392.2 | 0.052 | 43.1% | 2.9 |
| window-05 | dm-12 | 31224.2 | 274.6 | 0.002 | 0.0 | None | 5.8% | 0.06 |
| window-06 | ublkb13 | 10104.3 | 121.7 | 0.209 | 6301.8 | 0.054 | 43.5% | 2.58 |
| window-06 | dm-12 | 33114.6 | 268.7 | 0.002 | 0.0 | None | 5.9% | 0.06 |
| window-07 | ublkb13 | 10196.1 | 128.4 | 0.218 | 6328.5 | 0.053 | 43.5% | 2.71 |
| window-07 | dm-12 | 32023.6 | 265.9 | 0.002 | 0.0 | None | 5.9% | 0.06 |
| window-08 | ublkb13 | 10286.7 | 133.3 | 0.224 | 6364.0 | 0.052 | 43.1% | 2.79 |
| window-08 | dm-12 | 31419.2 | 271.4 | 0.002 | 0.0 | None | 5.8% | 0.06 |
| window-09 | ublkb13 | 10238.6 | 121.9 | 0.205 | 6394.0 | 0.053 | 43.5% | 2.56 |
| window-09 | dm-12 | 32762.0 | 265.0 | 0.002 | 0.0 | None | 5.8% | 0.06 |
| window-10 | ublkb13 | 9993.6 | 130.9 | 0.232 | 6174.5 | 0.055 | 44.0% | 2.78 |
| window-10 | dm-12 | 33762.0 | 275.0 | 0.002 | 0.0 | None | 6.0% | 0.07 |
| window-11 | ublkb13 | 10313.1 | 134.4 | 0.226 | 6376.0 | 0.053 | 43.9% | 2.82 |
| window-11 | dm-12 | 32530.5 | 278.0 | 0.002 | 0.0 | None | 6.0% | 0.07 |
| window-12 | ublkb13 | 10195.9 | 119.5 | 0.197 | 6377.2 | 0.053 | 42.8% | 2.46 |
| window-12 | dm-12 | 33064.6 | 266.6 | 0.002 | 0.0 | None | 5.7% | 0.06 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.8% | 0.0% |
| window-02 | 0.8% | 0.0% |
| window-03 | 0.9% | 0.0% |
| window-04 | 0.8% | 0.0% |
| window-05 | 0.9% | 0.0% |
| window-06 | 0.8% | 0.0% |
| window-07 | 0.9% | 0.0% |
| window-08 | 0.9% | 0.0% |
| window-09 | 0.8% | 0.0% |
| window-10 | 0.8% | 0.0% |
| window-11 | 0.9% | 0.0% |
| window-12 | 0.8% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
