# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.693, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8655519744}
- environment {'commit': 'v2.7-18-g7d7a2ea', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.77', '1.41', '1.55'], 'mem_available_kib': 50281016, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.55', '1.59', '1.66']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 36689.2 | 1024 | 11526 | 11.2565 | 0 | 88 | 16908 | 33817 |
| window-01 | 2290176 | 24767.0 | 8946 | 140371 | 15.6909 | 0 | 88 | 30540 | 109576 |
| window-02 | 2290176 | 20367.8 | 8946 | 144233 | 16.1227 | 0 | 83 | 37487 | 164626 |
| window-03 | 2290176 | 18730.5 | 8946 | 145514 | 16.2658 | 0 | 83 | 40632 | 204472 |
| window-04 | 2290176 | 18290.8 | 8946 | 144159 | 16.1145 | 0 | 82 | 43254 | 189792 |
| window-05 | 2290176 | 17808.5 | 8946 | 146631 | 16.3908 | 0 | 83 | 42205 | 204472 |
| window-06 | 2290176 | 17825.0 | 8946 | 145630 | 16.2789 | 0 | 83 | 43254 | 196084 |
| window-07 | 2290176 | 17685.4 | 8946 | 146422 | 16.3673 | 0 | 83 | 43254 | 202375 |
| window-08 | 2290176 | 17861.2 | 8946 | 144731 | 16.1784 | 0 | 83 | 44302 | 187695 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | msfblkd | 837014 | 61.1% | 0.3% | 38.6% | 1465.2 | 411.4 |
| load | iou-wrk-837014 | 837055 | 28.2% | 0.0% | 71.7% | 1495.8 | 6.3 |
| calibration | msfblkd | 837014 | 42.5% | 0.0% | 57.5% | 8578.8 | 11.7 |
| calibration | iou-wrk-837014 | 837055 | 36.2% | 0.1% | 63.6% | 5330.4 | 19.6 |
| calibration | msfblk-cleaner | 837005 | 34.0% | 0.0% | 66.0% | 1249.6 | 10.4 |
| window-01 | msfblkd | 837014 | 47.3% | 0.0% | 52.7% | 5266.2 | 15.1 |
| window-01 | msfblk-cleaner | 837005 | 35.0% | 0.1% | 64.9% | 1503.0 | 14.0 |
| window-01 | iou-wrk-837014 | 837055 | 34.5% | 0.1% | 65.4% | 3679.1 | 34.0 |
| window-01 | iou-wrk-837005 | 837082 | 1.7% | 0.1% | 98.2% | 103.4 | 18.4 |
| window-02 | msfblkd | 837014 | 43.6% | 0.0% | 56.3% | 4273.7 | 10.8 |
| window-02 | msfblk-cleaner | 837005 | 31.1% | 0.1% | 68.9% | 1393.5 | 12.2 |
| window-02 | iou-wrk-837014 | 837642 | 16.9% | 0.1% | 83.0% | 1381.8 | 9.6 |
| window-02 | iou-wrk-837005 | 837082 | 5.7% | 0.2% | 94.1% | 285.4 | 24.3 |
| window-03 | msfblkd | 837014 | 41.3% | 0.0% | 58.7% | 3974.1 | 9.0 |
| window-03 | iou-wrk-837014 | 837642 | 35.8% | 0.3% | 63.9% | 2733.0 | 28.6 |
| window-03 | msfblk-cleaner | 837005 | 29.3% | 0.1% | 70.7% | 1347.8 | 11.7 |
| window-03 | iou-wrk-837005 | 837082 | 7.7% | 0.4% | 91.9% | 446.9 | 30.8 |
| window-04 | msfblkd | 837014 | 40.3% | 0.0% | 59.7% | 3815.2 | 8.3 |
| window-04 | iou-wrk-837014 | 837642 | 36.2% | 0.2% | 63.6% | 2584.1 | 18.4 |
| window-04 | msfblk-cleaner | 837005 | 29.3% | 0.1% | 70.7% | 1352.7 | 9.7 |
| window-04 | iou-wrk-837005 | 837082 | 8.7% | 0.2% | 91.1% | 574.0 | 21.2 |
| window-05 | msfblkd | 837014 | 39.6% | 0.0% | 60.4% | 3856.8 | 10.5 |
| window-05 | iou-wrk-837014 | 837642 | 36.9% | 0.2% | 63.0% | 2626.2 | 17.8 |
| window-05 | msfblk-cleaner | 837005 | 28.7% | 0.1% | 71.2% | 1347.5 | 12.3 |
| window-05 | iou-wrk-837005 | 837082 | 9.1% | 0.2% | 90.7% | 623.2 | 23.6 |
| window-06 | msfblkd | 837014 | 39.7% | 0.0% | 60.3% | 3841.5 | 8.2 |
| window-06 | msfblk-cleaner | 837005 | 28.8% | 0.1% | 71.1% | 1351.1 | 10.5 |
| window-06 | iou-wrk-837014 | 838621 | 22.8% | 0.1% | 77.1% | 1587.8 | 8.9 |
| window-06 | iou-wrk-837005 | 837082 | 9.3% | 0.2% | 90.4% | 655.8 | 22.0 |
| window-07 | msfblkd | 837014 | 39.7% | 0.0% | 60.3% | 3812.4 | 8.5 |
| window-07 | iou-wrk-837014 | 838621 | 37.0% | 0.2% | 62.8% | 2621.2 | 17.8 |
| window-07 | msfblk-cleaner | 837005 | 28.8% | 0.1% | 71.1% | 1352.4 | 10.8 |
| window-07 | iou-wrk-837005 | 837082 | 9.4% | 0.3% | 90.3% | 656.4 | 24.2 |
| window-08 | msfblkd | 837014 | 39.6% | 0.0% | 60.4% | 3814.5 | 8.0 |
| window-08 | msfblk-cleaner | 837005 | 29.1% | 0.1% | 70.9% | 1347.7 | 9.2 |
| window-08 | iou-wrk-837005 | 837082 | 9.3% | 0.2% | 90.5% | 650.0 | 18.3 |
| window-08 | iou-wrk-837014 | 839301 | 6.6% | 0.0% | 93.4% | 443.6 | 2.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 11511.1 | 1438.9 | 5.04 | 0.0 | None | 92.1% | 58.01 |
| load | dm-11 | 2412.7 | 1450.2 | 0.082 | 0.0 | None | 19.7% | 0.2 |
| calibration | ublkb13 | 34172.7 | 133.0 | 0.805 | 132.8 | 1.532 | 92.7% | 27.71 |
| calibration | dm-11 | 5055.5 | 1498.1 | 0.042 | 0.0 | None | 36.1% | 0.4 |
| window-01 | ublkb13 | 24766.0 | 96.4 | 1.225 | 96.4 | 2.256 | 99.5% | 30.57 |
| window-01 | dm-11 | 4003.1 | 1517.2 | 0.051 | 0.0 | None | 40.0% | 0.42 |
| window-02 | ublkb13 | 20373.5 | 79.3 | 1.502 | 79.2 | 2.61 | 99.6% | 30.8 |
| window-02 | dm-11 | 5326.7 | 1287.5 | 0.035 | 0.0 | None | 37.9% | 0.39 |
| window-03 | ublkb13 | 18741.4 | 72.9 | 1.638 | 72.9 | 3.034 | 99.6% | 30.92 |
| window-03 | dm-11 | 6194.5 | 1196.9 | 0.029 | 0.0 | None | 37.9% | 0.39 |
| window-04 | ublkb13 | 18293.4 | 71.2 | 1.679 | 71.1 | 3.309 | 99.5% | 30.95 |
| window-04 | dm-11 | 6379.2 | 1158.1 | 0.029 | 0.0 | None | 38.7% | 0.41 |
| window-05 | ublkb13 | 17832.6 | 69.4 | 1.726 | 69.3 | 2.902 | 99.7% | 30.98 |
| window-05 | dm-11 | 6547.4 | 1148.7 | 0.027 | 0.0 | None | 38.7% | 0.4 |
| window-06 | ublkb13 | 17845.8 | 69.4 | 1.724 | 69.4 | 3.053 | 99.6% | 30.97 |
| window-06 | dm-11 | 6543.8 | 1141.7 | 0.028 | 0.0 | None | 39.4% | 0.41 |
| window-07 | ublkb13 | 17708.3 | 68.9 | 1.738 | 68.9 | 3.162 | 99.7% | 31.0 |
| window-07 | dm-11 | 6560.3 | 1139.1 | 0.028 | 0.0 | None | 39.6% | 0.42 |
| window-08 | ublkb13 | 17865.5 | 69.5 | 1.72 | 69.5 | 3.025 | 99.6% | 30.93 |
| window-08 | dm-11 | 6514.6 | 1135.9 | 0.028 | 0.0 | None | 39.7% | 0.42 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.8% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.1% | 0.0% |
| window-03 | 0.2% | 0.0% |
| window-04 | 0.1% | 0.0% |
| window-05 | 0.1% | 0.0% |
| window-06 | 0.2% | 0.0% |
| window-07 | 0.1% | 0.0% |
| window-08 | 0.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
