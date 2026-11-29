# ycsb-rocksdb b on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 166.54, 'device_write_bytes': 23912439808, 'backing_write_bytes': 34225823744, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.04', '1.66', '1.69'], 'mem_available_kib': 50448400, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.28', '1.34', '1.44']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 47748.2 | 75 | 85 | 1.136 | 508 | 136 | 549 | 1552 |
| window-01 | 2437793 | 32945.3 | 3081 | 5504 | 1.7862 | 13503 | 152 | 627 | 4176 |
| window-02 | 7290750 | 27391.4 | 15013 | 25365 | 1.6895 | 96745 | 166 | 749 | 8403 |
| window-03 | 4475377 | 28183.6 | 7863 | 14119 | 1.7956 | 47052 | 163 | 730 | 7840 |
| window-04 | 5245218 | 27295.7 | 10009 | 17208 | 1.7192 | 63042 | 166 | 748 | 8148 |
| window-05 | 4829183 | 28243.3 | 10057 | 16525 | 1.6431 | 66288 | 161 | 739 | 8440 |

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
| load | msfblkd | 738500 | 28.0% | 1.2% | 70.8% | 37143.7 | 144.7 |
| load | iou-wrk-738500 | 738592 | 4.3% | 0.0% | 95.6% | 11198.3 | 4.4 |
| load | msfblk-cleaner | 738492 | 1.1% | 0.0% | 98.9% | 46.5 | 0.5 |
| calibration | msfblkd | 738500 | 8.6% | 0.3% | 91.2% | 6776.1 | 43.2 |
| calibration | iou-wrk-738500 | 738592 | 1.1% | 0.0% | 98.9% | 2136.7 | 0.0 |
| window-01 | msfblkd | 738500 | 8.7% | 0.3% | 91.0% | 9202.1 | 47.4 |
| window-01 | iou-wrk-738500 | 738592 | 1.6% | 0.0% | 98.4% | 2804.2 | 0.5 |
| window-02 | msfblkd | 738500 | 9.2% | 0.3% | 90.5% | 8040.6 | 46.0 |
| window-02 | iou-wrk-738500 | 738592 | 1.4% | 0.0% | 98.6% | 2402.2 | 0.5 |
| window-02 | msfblk-cleaner | 738492 | 1.1% | 0.0% | 98.9% | 99.3 | 0.1 |
| window-03 | msfblkd | 738500 | 9.0% | 0.3% | 90.7% | 8142.7 | 46.2 |
| window-03 | iou-wrk-738500 | 738592 | 1.4% | 0.0% | 98.6% | 2450.9 | 0.7 |
| window-03 | msfblk-cleaner | 738492 | 1.2% | 0.0% | 98.8% | 93.0 | 0.1 |
| window-04 | msfblkd | 738500 | 8.9% | 0.3% | 90.8% | 7970.4 | 45.3 |
| window-04 | iou-wrk-738500 | 738592 | 1.4% | 0.0% | 98.6% | 2392.4 | 0.7 |
| window-04 | msfblk-cleaner | 738492 | 1.1% | 0.0% | 98.9% | 92.3 | 0.1 |
| window-05 | msfblkd | 738500 | 9.3% | 0.3% | 90.4% | 8235.1 | 47.8 |
| window-05 | iou-wrk-738500 | 738592 | 1.4% | 0.0% | 98.6% | 2453.3 | 0.6 |
| window-05 | msfblk-cleaner | 738492 | 1.2% | 0.0% | 98.8% | 101.2 | 0.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 18704.6 | 132.4 | 0.086 | 12178.3 | 0.023 | 39.3% | 1.93 |
| load | dm-10 | 13283.4 | 189.5 | 0.003 | 0.0 | None | 4.7% | 0.05 |
| calibration | ublkb13 | 3717.6 | 79.7 | 0.173 | 2132.5 | 0.025 | 9.9% | 0.71 |
| calibration | dm-10 | 3234.6 | 90.6 | 0.005 | 0.0 | None | 1.6% | 0.02 |
| window-01 | ublkb13 | 4339.5 | 35.4 | 0.112 | 2799.5 | 0.028 | 11.3% | 0.57 |
| window-01 | dm-10 | 3321.2 | 63.2 | 0.003 | 0.0 | None | 1.6% | 0.02 |
| window-02 | ublkb13 | 3864.5 | 49.2 | 0.21 | 2395.4 | 0.031 | 11.3% | 0.91 |
| window-02 | dm-10 | 3294.4 | 83.1 | 0.004 | 0.0 | None | 2.2% | 0.03 |
| window-03 | ublkb13 | 3886.2 | 43.0 | 0.177 | 2444.6 | 0.03 | 11.2% | 0.78 |
| window-03 | dm-10 | 3235.0 | 77.2 | 0.005 | 0.0 | None | 2.1% | 0.02 |
| window-04 | ublkb13 | 3820.6 | 45.4 | 0.193 | 2386.1 | 0.03 | 11.1% | 0.83 |
| window-04 | dm-10 | 3211.3 | 78.1 | 0.004 | 0.0 | None | 2.1% | 0.02 |
| window-05 | ublkb13 | 3954.2 | 51.1 | 0.214 | 2446.8 | 0.031 | 11.6% | 0.94 |
| window-05 | dm-10 | 3364.7 | 84.0 | 0.004 | 0.0 | None | 2.2% | 0.03 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.9% | 0.0% |
| calibration | 0.9% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.4% | 0.0% |
| window-03 | 0.4% | 0.0% |
| window-04 | 0.4% | 0.0% |
| window-05 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
