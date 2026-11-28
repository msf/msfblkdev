# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.796, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663994368}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.46', '1.85', '1.86'], 'mem_available_kib': 43411876, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.48', '1.67', '1.80']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 32674.1 | 1024 | 12262 | 11.9748 | 0 | 81 | 3817 | 200278 |
| window-01 | 2257664 | 17549.7 | 8819 | 159319 | 18.0654 | 0 | 81 | 2343 | 325059 |
| window-02 | 2257664 | 13850.0 | 8819 | 171876 | 19.4893 | 0 | 81 | 3129 | 400556 |
| window-03 | 2257664 | 12700.8 | 8819 | 174474 | 19.7839 | 0 | 81 | 3588 | 438305 |
| window-04 | 2257664 | 12416.3 | 8819 | 175140 | 19.8594 | 0 | 81 | 3981 | 438305 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 270966 | 62.6% | 0.2% | 37.1% | 1825.1 | 405.2 |
| load | iou-wrk-270966 | 271007 | 28.2% | 0.0% | 71.8% | 1831.8 | 5.7 |
| calibration | block-storage-u | 270966 | 40.8% | 0.0% | 59.2% | 6773.6 | 18.8 |
| calibration | iou-wrk-270966 | 271007 | 35.4% | 0.1% | 64.5% | 4318.2 | 51.4 |
| calibration | block-storage-c | 270957 | 33.6% | 0.1% | 66.4% | 1443.6 | 12.9 |
| window-01 | block-storage-u | 270966 | 40.8% | 0.0% | 59.2% | 6555.0 | 13.6 |
| window-01 | iou-wrk-270966 | 271007 | 40.4% | 0.1% | 59.5% | 4937.1 | 36.7 |
| window-01 | block-storage-c | 270957 | 30.8% | 0.1% | 69.1% | 1304.4 | 15.7 |
| window-01 | iou-wrk-270957 | 271043 | 1.8% | 0.1% | 98.1% | 70.8 | 13.1 |
| window-02 | block-storage-u | 270966 | 37.8% | 0.0% | 62.1% | 5927.7 | 14.1 |
| window-02 | iou-wrk-270966 | 271409 | 35.1% | 0.1% | 64.7% | 4090.0 | 23.6 |
| window-02 | block-storage-c | 270957 | 26.6% | 0.2% | 73.2% | 1160.4 | 17.2 |
| window-02 | iou-wrk-270957 | 271043 | 5.4% | 0.2% | 94.4% | 141.3 | 20.3 |
| window-03 | iou-wrk-270966 | 271409 | 38.6% | 0.2% | 61.2% | 4345.4 | 27.3 |
| window-03 | block-storage-u | 270966 | 35.9% | 0.1% | 64.1% | 5527.5 | 12.7 |
| window-03 | block-storage-c | 270957 | 25.0% | 0.3% | 74.8% | 1124.8 | 19.2 |
| window-03 | iou-wrk-270957 | 271043 | 8.0% | 0.3% | 91.7% | 227.4 | 26.2 |
| window-04 | block-storage-u | 270966 | 35.5% | 0.0% | 64.4% | 5422.8 | 10.1 |
| window-04 | block-storage-c | 270957 | 24.9% | 0.2% | 74.9% | 1112.9 | 16.7 |
| window-04 | iou-wrk-270966 | 272356 | 9.9% | 0.0% | 90.0% | 1101.9 | 6.1 |
| window-04 | iou-wrk-270957 | 271043 | 8.3% | 0.3% | 91.4% | 240.1 | 26.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11305.2 | 1413.2 | 5.242 | 0.0 | None | 94.0% | 59.26 |
| load | dm-11 | 2714.7 | 1425.6 | 0.068 | 0.0 | None | 18.5% | 0.19 |
| calibration | ublkb0 | 31124.2 | 121.1 | 0.904 | 120.6 | 1.727 | 94.8% | 28.35 |
| calibration | dm-11 | 4629.5 | 1452.4 | 0.044 | 0.0 | None | 38.2% | 0.39 |
| window-01 | ublkb0 | 17546.3 | 68.3 | 1.74 | 68.0 | 2.632 | 99.5% | 30.71 |
| window-01 | dm-11 | 4800.5 | 1237.0 | 0.036 | 0.0 | None | 35.4% | 0.36 |
| window-02 | ublkb0 | 13874.1 | 54.0 | 2.225 | 53.7 | 4.233 | 99.7% | 31.09 |
| window-02 | dm-11 | 4631.7 | 1060.0 | 0.034 | 0.0 | None | 32.6% | 0.34 |
| window-03 | ublkb0 | 12718.1 | 49.5 | 2.434 | 49.2 | 4.215 | 99.7% | 31.16 |
| window-03 | dm-11 | 4672.2 | 991.0 | 0.032 | 0.0 | None | 32.4% | 0.34 |
| window-04 | ublkb0 | 12439.9 | 48.4 | 2.491 | 48.1 | 5.6 | 99.7% | 31.26 |
| window-04 | dm-11 | 4663.8 | 973.6 | 0.032 | 0.0 | None | 32.9% | 0.34 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.8% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |
| window-04 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
