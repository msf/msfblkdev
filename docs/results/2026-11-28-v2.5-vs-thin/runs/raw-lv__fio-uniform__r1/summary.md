# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.67, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663695360}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.93', '0.55', '0.33'], 'mem_available_kib': 43169532, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['2.54', '1.79', '0.90']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 74052.0 | 1024 | 5239 | 5.117 | 0 | 86 | 1516 | 94896 |
| window-01 | 2359296 | 40214.4 | 9216 | 93239 | 10.1171 | 0 | 86 | 840 | 123208 |
| window-02 | 2359296 | 36370.7 | 9216 | 99774 | 10.8262 | 0 | 84 | 889 | 141558 |
| window-03 | 2359296 | 35675.0 | 9216 | 100574 | 10.9131 | 0 | 84 | 856 | 152044 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 322923 | 66.6% | 0.2% | 33.1% | 1314.5 | 414.6 |
| load | iou-wrk-322923 | 322971 | 25.7% | 0.0% | 74.3% | 1155.1 | 7.8 |
| calibration | block-storage-u | 322923 | 62.3% | 0.1% | 37.6% | 8596.5 | 37.8 |
| calibration | block-storage-c | 322914 | 16.2% | 0.5% | 83.3% | 2166.9 | 9.5 |
| calibration | iou-wrk-322914 | 323002 | 16.2% | 2.9% | 81.0% | 1054.1 | 278.6 |
| calibration | iou-wrk-322923 | 322971 | 15.8% | 0.2% | 84.0% | 1131.7 | 29.4 |
| window-01 | block-storage-u | 322923 | 77.3% | 0.2% | 22.5% | 5913.5 | 25.8 |
| window-01 | block-storage-c | 322914 | 23.8% | 0.4% | 75.8% | 3120.0 | 13.2 |
| window-01 | iou-wrk-322914 | 323002 | 23.6% | 1.3% | 75.1% | 1522.1 | 90.9 |
| window-01 | iou-wrk-322923 | 322971 | 6.9% | 0.1% | 93.0% | 678.3 | 9.7 |
| window-02 | block-storage-u | 322923 | 79.8% | 0.1% | 20.0% | 5279.4 | 21.1 |
| window-02 | iou-wrk-322914 | 323002 | 23.8% | 1.0% | 75.2% | 1493.1 | 65.4 |
| window-02 | block-storage-c | 322914 | 23.0% | 0.4% | 76.6% | 3060.5 | 12.6 |
| window-02 | iou-wrk-322923 | 322971 | 5.2% | 0.1% | 94.7% | 580.3 | 9.9 |
| window-03 | block-storage-u | 322923 | 80.1% | 0.1% | 19.8% | 5116.5 | 18.8 |
| window-03 | iou-wrk-322914 | 323002 | 23.6% | 0.7% | 75.7% | 1469.3 | 39.9 |
| window-03 | block-storage-c | 322914 | 22.9% | 0.4% | 76.8% | 3009.9 | 11.1 |
| window-03 | iou-wrk-322923 | 322971 | 5.1% | 0.1% | 94.8% | 567.6 | 9.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11555.9 | 1444.5 | 5.042 | 0.0 | None | 92.4% | 58.27 |
| load | dm-10 | 2692.7 | 1456.9 | 0.072 | 0.0 | None | 19.5% | 0.19 |
| calibration | ublkb0 | 67214.4 | 261.5 | 0.351 | 261.3 | 1.092 | 90.0% | 23.88 |
| calibration | dm-10 | 4400.1 | 1338.3 | 0.044 | 0.0 | None | 33.3% | 0.35 |
| window-01 | ublkb0 | 40036.3 | 155.8 | 0.715 | 153.5 | 1.37 | 99.0% | 28.84 |
| window-01 | dm-10 | 5720.7 | 1576.1 | 0.041 | 0.0 | None | 40.9% | 0.45 |
| window-02 | ublkb0 | 36345.2 | 141.4 | 0.799 | 139.1 | 1.77 | 99.3% | 29.3 |
| window-02 | dm-10 | 5984.0 | 1531.1 | 0.038 | 0.0 | None | 40.7% | 0.45 |
| window-03 | ublkb0 | 35641.5 | 138.7 | 0.816 | 137.0 | 1.769 | 99.3% | 29.34 |
| window-03 | dm-10 | 5968.1 | 1513.5 | 0.038 | 0.0 | None | 40.8% | 0.45 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.9% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.3% | 0.0% |
| window-02 | 0.3% | 0.0% |
| window-03 | 0.3% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
