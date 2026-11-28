# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 205.739, 'device_write_bytes': 23912656896, 'backing_write_bytes': 34026196992, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.14', '3.77', '3.22'], 'mem_available_kib': 50834884, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['2.65', '3.73', '3.46']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8656.8 | 180 | 440 | 2.4463 | 508 | 174 | 296 | 870 |
| window-01 | 1022669 | 7122.2 | 19232 | 24904 | 1.2949 | 117497 | 189 | 309 | 9257 |
| window-02 | 490060 | 6951.6 | 9878 | 13118 | 1.328 | 63497 | 191 | 328 | 9631 |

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
| load | block-storage-u | 400366 | 38.4% | 1.2% | 60.4% | 29989.0 | 219.4 |
| load | iou-wrk-400366 | 400378 | 5.0% | 0.0% | 95.0% | 9974.8 | 7.5 |
| calibration | block-storage-u | 400366 | 29.8% | 0.8% | 69.5% | 20858.0 | 162.9 |
| calibration | iou-wrk-400366 | 400378 | 4.5% | 0.0% | 95.4% | 6919.3 | 6.2 |
| calibration | block-storage-c | 400358 | 2.8% | 0.0% | 97.2% | 229.7 | 0.0 |
| calibration | iou-wrk-400358 | 401664 | 2.0% | 0.2% | 97.8% | 111.3 | 9.3 |
| window-01 | block-storage-u | 400366 | 32.2% | 0.8% | 67.0% | 20856.9 | 170.2 |
| window-01 | iou-wrk-400366 | 400378 | 5.3% | 0.0% | 94.7% | 6919.9 | 6.6 |
| window-02 | block-storage-u | 400366 | 32.3% | 0.8% | 66.9% | 20422.1 | 166.3 |
| window-02 | block-storage-c | 400358 | 1.3% | 0.0% | 98.7% | 96.7 | 0.8 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15236.6 | 107.8 | 0.098 | 9920.5 | 0.039 | 49.5% | 1.96 |
| load | dm-10 | 10430.7 | 153.5 | 0.004 | 0.0 | None | 4.3% | 0.05 |
| calibration | ublkb0 | 10435.2 | 62.1 | 0.073 | 6860.4 | 0.041 | 35.6% | 1.08 |
| calibration | dm-10 | 7245.8 | 151.9 | 0.005 | 0.0 | None | 4.8% | 0.05 |
| window-01 | ublkb0 | 10934.4 | 128.4 | 0.194 | 6838.6 | 0.045 | 42.3% | 2.59 |
| window-01 | dm-10 | 7801.4 | 166.2 | 0.004 | 0.0 | None | 3.8% | 0.04 |
| window-02 | ublkb0 | 10754.4 | 134.6 | 0.209 | 6679.6 | 0.045 | 41.9% | 2.73 |
| window-02 | dm-10 | 7752.5 | 178.8 | 0.004 | 0.0 | None | 4.1% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.0% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 1.5% | 0.0% |
| window-02 | 2.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
