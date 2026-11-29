# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.946, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8664055808}
- environment {'commit': 'v2.7-18-g7d7a2ea', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.88', '1.49', '1.68'], 'mem_available_kib': 50432204, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.60', '1.66', '1.71']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 41152.9 | 1024 | 9561 | 9.3374 | 0 | 81 | 4293 | 164626 |
| window-01 | 2290176 | 24442.4 | 8946 | 126622 | 14.1541 | 0 | 81 | 2245 | 221250 |
| window-02 | 2290176 | 19925.7 | 8946 | 135199 | 15.1128 | 0 | 81 | 3031 | 256901 |
| window-03 | 2290176 | 18450.9 | 8946 | 137711 | 15.3936 | 0 | 82 | 3424 | 287310 |
| window-04 | 2290176 | 17910.8 | 8946 | 137951 | 15.4204 | 0 | 82 | 3719 | 316670 |
| window-05 | 2290176 | 17705.0 | 8946 | 138371 | 15.4674 | 0 | 81 | 3752 | 312476 |
| window-06 | 2290176 | 17747.0 | 8946 | 138366 | 15.4669 | 0 | 82 | 3719 | 320864 |
| window-07 | 2290176 | 17531.4 | 8946 | 138412 | 15.472 | 0 | 82 | 3785 | 325059 |
| window-08 | 2290176 | 17554.2 | 8946 | 138172 | 15.4452 | 0 | 83 | 3686 | 316670 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 843253 | 61.7% | 0.2% | 38.2% | 1778.7 | 394.9 |
| load | iou-wrk-843253 | 843294 | 28.1% | 0.0% | 71.9% | 1781.4 | 12.4 |
| calibration | block-storage-u | 843253 | 43.8% | 0.1% | 56.2% | 7771.0 | 15.2 |
| calibration | iou-wrk-843253 | 843294 | 33.1% | 0.1% | 66.8% | 4498.5 | 38.2 |
| calibration | block-storage-c | 843244 | 32.6% | 0.0% | 67.4% | 1393.7 | 11.5 |
| window-01 | block-storage-u | 843253 | 45.3% | 0.0% | 54.7% | 7840.6 | 13.9 |
| window-01 | iou-wrk-843253 | 843294 | 33.6% | 0.1% | 66.3% | 5268.0 | 38.8 |
| window-01 | block-storage-c | 843244 | 33.2% | 0.1% | 66.7% | 1421.5 | 12.7 |
| window-01 | iou-wrk-843244 | 843323 | 1.4% | 0.1% | 98.5% | 65.5 | 11.8 |
| window-02 | block-storage-u | 843253 | 43.4% | 0.0% | 56.6% | 7081.6 | 10.0 |
| window-02 | iou-wrk-843253 | 843630 | 33.6% | 0.1% | 66.2% | 5100.1 | 23.3 |
| window-02 | block-storage-c | 843244 | 30.5% | 0.1% | 69.4% | 1312.8 | 12.4 |
| window-02 | iou-wrk-843244 | 843323 | 4.5% | 0.2% | 95.3% | 162.5 | 19.6 |
| window-03 | block-storage-u | 843253 | 41.5% | 0.0% | 58.4% | 6767.0 | 7.4 |
| window-03 | iou-wrk-843253 | 843630 | 34.0% | 0.1% | 65.8% | 4889.3 | 15.4 |
| window-03 | block-storage-c | 843244 | 29.4% | 0.1% | 70.5% | 1303.6 | 11.0 |
| window-03 | iou-wrk-843244 | 843323 | 6.6% | 0.1% | 93.2% | 313.1 | 14.1 |
| window-04 | block-storage-u | 843253 | 40.5% | 0.0% | 59.5% | 6690.9 | 7.6 |
| window-04 | block-storage-c | 843244 | 28.5% | 0.1% | 71.4% | 1307.2 | 12.1 |
| window-04 | iou-wrk-843244 | 843323 | 7.7% | 0.2% | 92.1% | 424.7 | 15.4 |
| window-04 | iou-wrk-843253 | 844374 | 3.8% | 0.0% | 96.2% | 532.3 | 1.5 |
| window-05 | block-storage-u | 843253 | 40.1% | 0.0% | 59.9% | 6571.0 | 7.9 |
| window-05 | iou-wrk-843253 | 844374 | 34.5% | 0.2% | 65.3% | 4757.2 | 18.3 |
| window-05 | block-storage-c | 843244 | 28.4% | 0.1% | 71.6% | 1317.0 | 11.1 |
| window-05 | iou-wrk-843244 | 843323 | 8.2% | 0.2% | 91.5% | 485.2 | 19.1 |
| window-06 | block-storage-u | 843253 | 39.9% | 0.0% | 60.1% | 6600.5 | 8.9 |
| window-06 | iou-wrk-843253 | 844711 | 31.4% | 0.2% | 68.4% | 4296.4 | 19.2 |
| window-06 | block-storage-c | 843244 | 28.2% | 0.1% | 71.7% | 1324.1 | 13.7 |
| window-06 | iou-wrk-843244 | 843323 | 8.5% | 0.3% | 91.3% | 506.1 | 21.6 |
| window-07 | block-storage-u | 843253 | 39.8% | 0.0% | 60.1% | 6543.7 | 6.6 |
| window-07 | iou-wrk-843253 | 844711 | 34.4% | 0.2% | 65.4% | 4707.4 | 22.1 |
| window-07 | block-storage-c | 843244 | 28.2% | 0.1% | 71.7% | 1315.5 | 9.6 |
| window-07 | iou-wrk-843244 | 843323 | 8.4% | 0.3% | 91.3% | 507.1 | 21.7 |
| window-08 | block-storage-u | 843253 | 39.6% | 0.0% | 60.3% | 6632.5 | 5.7 |
| window-08 | block-storage-c | 843244 | 28.3% | 0.1% | 71.6% | 1321.7 | 10.9 |
| window-08 | iou-wrk-843253 | 845300 | 24.3% | 0.1% | 75.5% | 3280.9 | 13.6 |
| window-08 | iou-wrk-843244 | 843323 | 8.6% | 0.2% | 91.2% | 529.8 | 18.9 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 11021.2 | 1377.6 | 5.297 | 0.0 | None | 92.6% | 58.38 |
| load | dm-11 | 2645.5 | 1389.8 | 0.074 | 0.0 | None | 19.6% | 0.2 |
| calibration | ublkb13 | 39310.9 | 153.0 | 0.701 | 151.3 | 1.1 | 95.0% | 27.74 |
| calibration | dm-11 | 4756.4 | 1429.6 | 0.043 | 0.0 | None | 39.4% | 0.4 |
| window-01 | ublkb13 | 24407.2 | 95.0 | 1.228 | 94.7 | 2.284 | 99.3% | 30.18 |
| window-01 | dm-11 | 5233.2 | 1347.3 | 0.037 | 0.0 | None | 38.9% | 0.4 |
| window-02 | ublkb13 | 19934.7 | 77.6 | 1.523 | 77.3 | 3.016 | 99.6% | 30.6 |
| window-02 | dm-11 | 5279.9 | 1178.0 | 0.034 | 0.0 | None | 37.2% | 0.39 |
| window-03 | ublkb13 | 18474.6 | 71.9 | 1.651 | 71.5 | 3.219 | 99.6% | 30.73 |
| window-03 | dm-11 | 5623.2 | 1114.0 | 0.031 | 0.0 | None | 37.4% | 0.39 |
| window-04 | ublkb13 | 17936.6 | 69.8 | 1.703 | 69.5 | 3.059 | 99.6% | 30.75 |
| window-04 | dm-11 | 5895.8 | 1084.3 | 0.03 | 0.0 | None | 37.6% | 0.4 |
| window-05 | ublkb13 | 17726.1 | 69.0 | 1.724 | 68.7 | 3.642 | 99.6% | 30.8 |
| window-05 | dm-11 | 6005.7 | 1075.1 | 0.03 | 0.0 | None | 37.9% | 0.4 |
| window-06 | ublkb13 | 17763.6 | 69.1 | 1.719 | 68.8 | 3.497 | 99.6% | 30.78 |
| window-06 | dm-11 | 6065.5 | 1077.5 | 0.029 | 0.0 | None | 38.0% | 0.4 |
| window-07 | ublkb13 | 17523.2 | 68.2 | 1.741 | 67.9 | 3.453 | 99.4% | 30.75 |
| window-07 | dm-11 | 6025.4 | 1063.1 | 0.029 | 0.0 | None | 38.1% | 0.4 |
| window-08 | ublkb13 | 17574.6 | 68.4 | 1.738 | 68.1 | 3.407 | 99.6% | 30.77 |
| window-08 | dm-11 | 6054.0 | 1064.5 | 0.029 | 0.0 | None | 38.3% | 0.41 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.9% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.1% | 0.0% |
| window-04 | 0.2% | 0.0% |
| window-05 | 0.1% | 0.0% |
| window-06 | 0.2% | 0.0% |
| window-07 | 0.2% | 0.0% |
| window-08 | 0.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
