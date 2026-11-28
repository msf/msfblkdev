# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.675, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663867392}
- environment {'commit': 'v2.6-0-g5a32d00', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.49', '3.10', '3.31'], 'mem_available_kib': 50942116, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['2.60', '3.30', '3.38']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 75134.4 | 1024 | 5179 | 5.0579 | 0 | 86 | 1450 | 115868 |
| window-01 | 2359296 | 39641.4 | 9216 | 93587 | 10.1549 | 0 | 84 | 848 | 125305 |
| window-02 | 2359296 | 36044.5 | 9216 | 99505 | 10.797 | 0 | 86 | 807 | 145752 |
| window-03 | 2359296 | 35109.1 | 9216 | 101285 | 10.9901 | 0 | 82 | 938 | 156238 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 458001 | 67.6% | 0.2% | 32.2% | 1311.7 | 411.9 |
| load | iou-wrk-458001 | 458048 | 25.8% | 0.0% | 74.2% | 1154.9 | 11.5 |
| calibration | block-storage-u | 458001 | 59.9% | 0.2% | 39.9% | 9794.0 | 54.3 |
| calibration | block-storage-c | 457992 | 16.1% | 0.4% | 83.5% | 2169.1 | 6.9 |
| calibration | iou-wrk-457992 | 458088 | 16.0% | 4.8% | 79.2% | 1055.5 | 482.3 |
| calibration | iou-wrk-458001 | 458048 | 15.8% | 0.0% | 84.2% | 1117.0 | 7.7 |
| window-01 | block-storage-u | 458001 | 77.2% | 0.1% | 22.7% | 5878.6 | 20.5 |
| window-01 | iou-wrk-457992 | 458088 | 24.1% | 1.2% | 74.6% | 1514.8 | 82.6 |
| window-01 | block-storage-c | 457992 | 23.6% | 0.4% | 76.0% | 3103.5 | 12.4 |
| window-01 | iou-wrk-458001 | 458048 | 7.1% | 0.1% | 92.8% | 676.3 | 10.3 |
| window-02 | block-storage-u | 458001 | 79.7% | 0.1% | 20.2% | 5312.8 | 17.4 |
| window-02 | iou-wrk-457992 | 458088 | 24.2% | 0.6% | 75.2% | 1477.3 | 33.5 |
| window-02 | block-storage-c | 457992 | 22.8% | 0.3% | 76.9% | 3025.3 | 11.7 |
| window-02 | iou-wrk-458001 | 458048 | 5.3% | 0.1% | 94.7% | 569.6 | 9.9 |
| window-03 | block-storage-u | 458001 | 79.5% | 0.2% | 20.4% | 4933.2 | 23.0 |
| window-03 | iou-wrk-457992 | 458088 | 23.8% | 1.2% | 75.0% | 1454.9 | 80.4 |
| window-03 | block-storage-c | 457992 | 22.5% | 0.4% | 77.1% | 2981.4 | 11.1 |
| window-03 | iou-wrk-458001 | 458048 | 5.1% | 0.1% | 94.8% | 555.6 | 9.5 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11546.0 | 1443.3 | 5.105 | 0.0 | None | 93.5% | 58.95 |
| load | dm-10 | 2691.1 | 1455.7 | 0.071 | 0.0 | None | 19.1% | 0.19 |
| calibration | ublkb0 | 67126.8 | 261.2 | 0.347 | 259.4 | 1.182 | 88.7% | 23.57 |
| calibration | dm-10 | 4310.7 | 1321.1 | 0.044 | 0.0 | None | 32.3% | 0.34 |
| window-01 | ublkb0 | 39594.3 | 154.1 | 0.727 | 152.1 | 1.569 | 99.3% | 29.01 |
| window-01 | dm-10 | 5697.1 | 1564.5 | 0.041 | 0.0 | None | 41.2% | 0.46 |
| window-02 | ublkb0 | 35985.6 | 140.0 | 0.806 | 138.7 | 1.659 | 99.2% | 29.25 |
| window-02 | dm-10 | 5886.1 | 1511.8 | 0.039 | 0.0 | None | 41.1% | 0.46 |
| window-03 | ublkb0 | 34982.9 | 136.1 | 0.831 | 134.2 | 1.613 | 99.0% | 29.3 |
| window-03 | dm-10 | 5917.8 | 1496.0 | 0.039 | 0.0 | None | 40.9% | 0.45 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 2.0% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.3% | 0.0% |
| window-03 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
