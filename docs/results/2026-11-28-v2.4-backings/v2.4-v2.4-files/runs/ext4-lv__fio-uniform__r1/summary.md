# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.94, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8664023040}
- environment {'commit': 'v2.7-18-g7d7a2ea', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.86', '1.41', '1.59'], 'mem_available_kib': 50434660, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.58', '1.68', '1.74']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 39355.1 | 1024 | 11078 | 10.8188 | 0 | 83 | 6586 | 147849 |
| window-01 | 2283776 | 25279.2 | 8921 | 133158 | 14.9265 | 0 | 81 | 2343 | 217055 |
| window-02 | 2283776 | 21529.8 | 8921 | 142382 | 15.9603 | 0 | 81 | 3490 | 248513 |
| window-03 | 2283776 | 21087.5 | 8921 | 145071 | 16.2618 | 0 | 80 | 2834 | 263193 |
| window-04 | 2283776 | 21098.8 | 8921 | 145469 | 16.3064 | 0 | 81 | 2671 | 267387 |
| window-05 | 2283776 | 20748.0 | 8921 | 146081 | 16.375 | 0 | 81 | 2671 | 274727 |
| window-06 | 2283776 | 20844.6 | 8921 | 146298 | 16.3994 | 0 | 81 | 2703 | 270533 |
| window-07 | 2283776 | 20836.8 | 8921 | 146086 | 16.3755 | 0 | 80 | 2671 | 274727 |
| window-08 | 2283776 | 20906.8 | 8921 | 145811 | 16.3447 | 0 | 81 | 2638 | 270533 |
| window-09 | 2283776 | 20627.3 | 8921 | 145536 | 16.314 | 0 | 82 | 2671 | 274727 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 839578 | 61.6% | 0.2% | 38.2% | 1750.2 | 392.6 |
| load | iou-wrk-839578 | 839623 | 27.8% | 0.0% | 72.2% | 1686.4 | 8.4 |
| calibration | block-storage-u | 839578 | 43.2% | 0.0% | 56.8% | 7606.4 | 29.4 |
| calibration | iou-wrk-839578 | 839623 | 40.1% | 0.1% | 59.8% | 5023.0 | 18.8 |
| calibration | block-storage-c | 839569 | 32.6% | 0.0% | 67.4% | 1502.7 | 17.1 |
| window-01 | block-storage-u | 839578 | 48.0% | 0.0% | 51.9% | 8130.2 | 15.4 |
| window-01 | block-storage-c | 839569 | 33.3% | 0.0% | 66.6% | 1531.5 | 11.1 |
| window-01 | iou-wrk-839578 | 839745 | 24.2% | 0.0% | 75.8% | 3769.8 | 11.4 |
| window-02 | block-storage-u | 839578 | 49.0% | 0.0% | 51.0% | 7537.5 | 10.0 |
| window-02 | iou-wrk-839578 | 839745 | 39.6% | 0.0% | 60.3% | 6002.8 | 13.1 |
| window-02 | block-storage-c | 839569 | 32.9% | 0.1% | 67.0% | 1406.9 | 9.1 |
| window-03 | block-storage-u | 839578 | 48.7% | 0.0% | 51.3% | 7612.0 | 11.8 |
| window-03 | iou-wrk-839578 | 839745 | 40.1% | 0.0% | 59.9% | 6060.3 | 16.6 |
| window-03 | block-storage-c | 839569 | 31.9% | 0.1% | 68.1% | 1400.1 | 10.3 |
| window-04 | block-storage-u | 839578 | 48.3% | 0.0% | 51.7% | 7645.6 | 12.3 |
| window-04 | block-storage-c | 839569 | 31.2% | 0.0% | 68.7% | 1399.3 | 11.3 |
| window-04 | iou-wrk-839578 | 840425 | 20.1% | 0.0% | 79.9% | 3026.9 | 7.0 |
| window-05 | block-storage-u | 839578 | 48.5% | 0.0% | 51.4% | 7603.8 | 10.9 |
| window-05 | iou-wrk-839578 | 841610 | 32.2% | 0.0% | 67.8% | 4846.8 | 10.7 |
| window-05 | block-storage-c | 839569 | 31.8% | 0.0% | 68.2% | 1383.8 | 9.3 |
| window-06 | block-storage-u | 839578 | 48.1% | 0.0% | 51.8% | 7680.7 | 10.6 |
| window-06 | iou-wrk-839578 | 841610 | 40.6% | 0.0% | 59.4% | 6138.1 | 19.9 |
| window-06 | block-storage-c | 839569 | 31.5% | 0.0% | 68.5% | 1391.3 | 10.0 |
| window-07 | block-storage-u | 839578 | 47.8% | 0.0% | 52.1% | 7567.1 | 12.7 |
| window-07 | block-storage-c | 839569 | 31.6% | 0.0% | 68.4% | 1390.4 | 11.6 |
| window-07 | iou-wrk-839578 | 842154 | 16.8% | 0.0% | 83.2% | 2506.2 | 5.9 |
| window-08 | block-storage-u | 839578 | 47.7% | 0.0% | 52.3% | 7777.2 | 12.3 |
| window-08 | block-storage-c | 839569 | 31.4% | 0.0% | 68.6% | 1388.9 | 10.5 |
| window-08 | iou-wrk-839578 | 842474 | 27.3% | 0.0% | 72.7% | 4085.1 | 10.8 |
| window-09 | block-storage-u | 839578 | 47.4% | 0.0% | 52.5% | 7589.5 | 10.2 |
| window-09 | block-storage-c | 839569 | 31.6% | 0.0% | 68.3% | 1365.8 | 9.5 |
| window-09 | iou-wrk-839578 | 842992 | 19.6% | 0.0% | 80.4% | 2877.7 | 5.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 11032.1 | 1379.0 | 5.156 | 0.0 | None | 90.3% | 56.89 |
| load | dm-12 | 3089.3 | 1392.5 | 0.066 | 0.0 | None | 20.3% | 0.2 |
| calibration | ublkb13 | 36640.1 | 142.6 | 0.738 | 142.4 | 1.79 | 92.5% | 27.28 |
| calibration | dm-12 | 6893.8 | 1549.8 | 0.039 | 0.0 | None | 43.3% | 0.51 |
| window-01 | ublkb13 | 25287.8 | 98.4 | 1.185 | 98.0 | 2.308 | 99.5% | 30.2 |
| window-01 | dm-12 | 9229.8 | 1479.1 | 0.026 | 0.0 | None | 42.5% | 0.48 |
| window-02 | ublkb13 | 21539.5 | 83.8 | 1.405 | 83.4 | 2.507 | 99.5% | 30.47 |
| window-02 | dm-12 | 9921.6 | 1349.6 | 0.022 | 0.0 | None | 40.8% | 0.45 |
| window-03 | ublkb13 | 21091.0 | 82.1 | 1.436 | 81.8 | 2.541 | 99.5% | 30.5 |
| window-03 | dm-12 | 10266.1 | 1347.1 | 0.022 | 0.0 | None | 40.6% | 0.45 |
| window-04 | ublkb13 | 21092.4 | 82.1 | 1.435 | 81.7 | 2.38 | 99.4% | 30.47 |
| window-04 | dm-12 | 10457.7 | 1351.1 | 0.021 | 0.0 | None | 39.9% | 0.44 |
| window-05 | ublkb13 | 20757.6 | 80.8 | 1.46 | 80.4 | 2.934 | 99.5% | 30.55 |
| window-05 | dm-12 | 10353.3 | 1335.3 | 0.021 | 0.0 | None | 40.5% | 0.45 |
| window-06 | ublkb13 | 20851.8 | 81.1 | 1.454 | 80.8 | 2.653 | 99.5% | 30.53 |
| window-06 | dm-12 | 10463.6 | 1343.4 | 0.022 | 0.0 | None | 40.9% | 0.45 |
| window-07 | ublkb13 | 20854.5 | 81.1 | 1.455 | 80.7 | 2.708 | 99.6% | 30.56 |
| window-07 | dm-12 | 10448.2 | 1341.7 | 0.022 | 0.0 | None | 40.9% | 0.45 |
| window-08 | ublkb13 | 20900.2 | 81.3 | 1.449 | 81.1 | 2.669 | 99.4% | 30.5 |
| window-08 | dm-12 | 10434.5 | 1342.1 | 0.022 | 0.0 | None | 41.0% | 0.46 |
| window-09 | ublkb13 | 20617.2 | 80.2 | 1.469 | 79.9 | 2.721 | 99.4% | 30.51 |
| window-09 | dm-12 | 10312.8 | 1321.5 | 0.022 | 0.0 | None | 41.1% | 0.46 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.9% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.1% | 0.0% |
| window-03 | 0.1% | 0.0% |
| window-04 | 0.2% | 0.0% |
| window-05 | 0.1% | 0.0% |
| window-06 | 0.1% | 0.0% |
| window-07 | 0.1% | 0.0% |
| window-08 | 0.2% | 0.0% |
| window-09 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
