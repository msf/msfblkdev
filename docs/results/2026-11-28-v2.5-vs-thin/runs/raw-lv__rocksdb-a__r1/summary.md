# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 203.359, 'device_write_bytes': 23912497152, 'backing_write_bytes': 34075074560, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.45', '2.48', '2.33'], 'mem_available_kib': 51605968, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['4.85', '3.92', '2.98']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8597.8 | 180 | 388 | 2.1573 | 508 | 177 | 285 | 935 |
| window-01 | 1022359 | 7092.7 | 19230 | 24966 | 1.2983 | 117497 | 188 | 319 | 9139 |
| window-02 | 489958 | 7034.9 | 9875 | 13027 | 1.3192 | 63474 | 189 | 320 | 9307 |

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
| load | block-storage-u | 349161 | 38.1% | 1.1% | 60.9% | 30361.5 | 199.3 |
| load | iou-wrk-349161 | 349177 | 5.0% | 0.0% | 95.0% | 10088.5 | 6.5 |
| calibration | block-storage-u | 349161 | 29.3% | 0.8% | 69.9% | 20915.7 | 149.3 |
| calibration | iou-wrk-349161 | 349177 | 4.6% | 0.0% | 95.4% | 6897.6 | 1.7 |
| calibration | block-storage-c | 349152 | 2.4% | 0.0% | 97.6% | 179.6 | 1.4 |
| calibration | iou-wrk-349152 | 349677 | 1.5% | 0.2% | 98.3% | 87.1 | 5.5 |
| window-01 | block-storage-u | 349161 | 31.9% | 0.8% | 67.3% | 20826.3 | 169.5 |
| window-01 | iou-wrk-349161 | 355672 | 1.1% | 0.0% | 98.9% | 1139.4 | 1.0 |
| window-01 | block-storage-c | 349152 | 1.0% | 0.0% | 99.0% | 62.7 | 0.8 |
| window-02 | block-storage-u | 349161 | 32.2% | 0.8% | 67.0% | 20658.7 | 166.6 |
| window-02 | block-storage-c | 349152 | 1.2% | 0.0% | 98.7% | 97.0 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15410.6 | 109.1 | 0.099 | 10033.6 | 0.038 | 49.4% | 1.99 |
| load | dm-10 | 10550.0 | 155.4 | 0.004 | 0.0 | None | 4.4% | 0.05 |
| calibration | ublkb0 | 10427.6 | 62.0 | 0.054 | 6852.8 | 0.042 | 37.6% | 0.86 |
| calibration | dm-10 | 7201.4 | 132.9 | 0.004 | 0.0 | None | 3.6% | 0.04 |
| window-01 | ublkb0 | 10911.4 | 128.1 | 0.19 | 6824.0 | 0.044 | 41.3% | 2.54 |
| window-01 | dm-10 | 7785.5 | 166.3 | 0.004 | 0.0 | None | 3.9% | 0.04 |
| window-02 | ublkb0 | 10880.0 | 136.2 | 0.204 | 6757.5 | 0.044 | 41.7% | 2.7 |
| window-02 | dm-10 | 7840.4 | 179.7 | 0.004 | 0.0 | None | 4.2% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 1.0% | 0.0% |
| window-02 | 2.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
