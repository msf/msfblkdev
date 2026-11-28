# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.91, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663781376}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['2.41', '2.98', '2.54'], 'mem_available_kib': 51035424, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['3.04', '3.09', '2.69']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 73183.7 | 1024 | 5140 | 5.0204 | 0 | 87 | 1565 | 99090 |
| window-01 | 2359296 | 39502.0 | 9216 | 93827 | 10.181 | 0 | 84 | 782 | 129499 |
| window-02 | 2359296 | 36053.4 | 9216 | 99692 | 10.8174 | 0 | 81 | 831 | 143655 |
| window-03 | 2359296 | 35473.9 | 9216 | 100944 | 10.9532 | 0 | 81 | 840 | 147849 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 387355 | 67.0% | 0.3% | 32.7% | 1232.8 | 394.4 |
| load | iou-wrk-387355 | 387402 | 27.1% | 0.0% | 72.9% | 1108.7 | 4.7 |
| calibration | block-storage-u | 387355 | 62.6% | 0.0% | 37.4% | 8943.5 | 19.4 |
| calibration | block-storage-c | 387335 | 17.5% | 0.2% | 82.3% | 2135.4 | 7.2 |
| calibration | iou-wrk-387355 | 387402 | 16.5% | 0.0% | 83.5% | 1125.3 | 2.0 |
| calibration | iou-wrk-387335 | 387713 | 16.4% | 1.2% | 82.4% | 1039.6 | 113.8 |
| window-01 | block-storage-u | 387355 | 77.1% | 0.2% | 22.7% | 5915.7 | 25.8 |
| window-01 | iou-wrk-387335 | 387713 | 24.1% | 1.6% | 74.3% | 1504.5 | 127.5 |
| window-01 | block-storage-c | 387335 | 23.4% | 0.3% | 76.2% | 3082.5 | 10.9 |
| window-01 | iou-wrk-387355 | 387402 | 7.0% | 0.1% | 93.0% | 670.8 | 11.2 |
| window-02 | block-storage-u | 387355 | 79.3% | 0.1% | 20.6% | 5085.6 | 17.6 |
| window-02 | iou-wrk-387335 | 387713 | 24.0% | 0.7% | 75.3% | 1486.4 | 51.3 |
| window-02 | block-storage-c | 387335 | 22.9% | 0.4% | 76.8% | 3044.0 | 12.0 |
| window-02 | iou-wrk-387355 | 389885 | 1.5% | 0.0% | 98.5% | 156.8 | 2.8 |
| window-03 | block-storage-u | 387355 | 79.6% | 0.2% | 20.2% | 4978.5 | 28.7 |
| window-03 | iou-wrk-387335 | 387713 | 23.9% | 1.6% | 74.4% | 1468.9 | 153.0 |
| window-03 | block-storage-c | 387335 | 22.7% | 0.4% | 76.9% | 3009.7 | 12.4 |
| window-03 | iou-wrk-387355 | 389885 | 5.3% | 0.1% | 94.6% | 570.0 | 8.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11087.7 | 1386.0 | 5.36 | 0.0 | None | 94.3% | 59.43 |
| load | dm-10 | 2583.3 | 1397.9 | 0.08 | 0.0 | None | 20.6% | 0.21 |
| calibration | ublkb0 | 67302.7 | 261.9 | 0.353 | 258.3 | 1.003 | 91.0% | 24.0 |
| calibration | dm-10 | 4233.5 | 1314.7 | 0.047 | 0.0 | None | 34.2% | 0.36 |
| window-01 | ublkb0 | 39365.1 | 153.2 | 0.729 | 151.6 | 1.374 | 99.1% | 28.92 |
| window-01 | dm-10 | 5714.1 | 1559.4 | 0.042 | 0.0 | None | 42.0% | 0.46 |
| window-02 | ublkb0 | 35974.8 | 140.0 | 0.808 | 138.5 | 1.619 | 99.2% | 29.31 |
| window-02 | dm-10 | 5914.6 | 1514.2 | 0.039 | 0.0 | None | 41.5% | 0.46 |
| window-03 | ublkb0 | 35452.6 | 137.9 | 0.823 | 136.7 | 1.858 | 99.4% | 29.44 |
| window-03 | dm-10 | 5973.5 | 1511.0 | 0.039 | 0.0 | None | 41.5% | 0.46 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.7% | 0.0% |
| calibration | 0.3% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.3% | 0.0% |
| window-03 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
