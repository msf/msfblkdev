# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 321.641, 'device_write_bytes': 23912820736, 'backing_write_bytes': 33673453568, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.98', '1.70', '1.84'], 'mem_available_kib': 43378540, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.69', '2.03', '2.00']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 5431.6 | 180 | 364 | 2.0243 | 508 | 306 | 475 | 964 |
| window-01 | 978933 | 4674.7 | 17030 | 22421 | 1.3166 | 99306 | 334 | 496 | 9913 |
| window-02 | 506936 | 4492.2 | 10242 | 13520 | 1.32 | 65812 | 343 | 512 | 10818 |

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
| load | block-storage-u | 264005 | 24.5% | 0.7% | 74.8% | 25832.6 | 339.2 |
| load | iou-wrk-264005 | 264260 | 13.5% | 0.3% | 86.2% | 12434.5 | 11.9 |
| calibration | block-storage-u | 264005 | 20.6% | 0.5% | 78.9% | 19085.3 | 248.9 |
| calibration | iou-wrk-264005 | 264703 | 14.2% | 0.3% | 85.5% | 11561.7 | 8.5 |
| calibration | iou-wrk-264005 | 264260 | 9.2% | 0.2% | 90.7% | 7352.9 | 3.1 |
| calibration | block-storage-c | 263996 | 1.7% | 0.0% | 98.3% | 49.1 | 0.0 |
| window-01 | block-storage-u | 264005 | 21.8% | 0.6% | 77.6% | 18667.6 | 260.1 |
| window-01 | iou-wrk-264005 | 265047 | 6.4% | 0.1% | 93.5% | 4157.5 | 5.5 |
| window-02 | block-storage-u | 264005 | 21.8% | 0.6% | 77.7% | 18145.6 | 265.6 |
| window-02 | iou-wrk-264005 | 265047 | 10.8% | 0.2% | 89.1% | 7277.4 | 7.7 |
| window-02 | iou-wrk-264005 | 265366 | 4.9% | 0.1% | 95.0% | 3039.0 | 2.9 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 9837.4 | 69.6 | 0.144 | 6405.1 | 0.092 | 68.0% | 2.13 |
| load | dm-11 | 12890.3 | 134.3 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| calibration | ublkb0 | 7114.3 | 42.3 | 0.106 | 4677.0 | 0.103 | 54.6% | 1.28 |
| calibration | dm-11 | 9571.2 | 140.6 | 0.003 | 0.0 | None | 4.0% | 0.04 |
| window-01 | ublkb0 | 7237.0 | 79.1 | 0.247 | 4557.9 | 0.107 | 57.9% | 2.52 |
| window-01 | dm-11 | 9394.6 | 145.9 | 0.003 | 0.0 | None | 3.5% | 0.03 |
| window-02 | ublkb0 | 7031.8 | 88.2 | 0.287 | 4366.4 | 0.112 | 59.0% | 2.82 |
| window-02 | dm-11 | 9238.7 | 159.7 | 0.003 | 0.0 | None | 3.8% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
