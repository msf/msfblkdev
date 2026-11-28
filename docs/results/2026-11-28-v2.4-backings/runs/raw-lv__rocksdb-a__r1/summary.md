# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 201.53, 'device_write_bytes': 23912591360, 'backing_write_bytes': 34123177984, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.13', '1.74', '1.86'], 'mem_available_kib': 43447448, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.77', '1.92', '1.91']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8822.8 | 180 | 434 | 2.4118 | 508 | 171 | 281 | 937 |
| window-01 | 1023068 | 7008.6 | 19234 | 25079 | 1.3039 | 117497 | 192 | 310 | 9678 |
| window-02 | 490198 | 6844.5 | 9881 | 13164 | 1.3321 | 63520 | 194 | 325 | 9847 |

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
| load | block-storage-u | 262230 | 37.6% | 1.1% | 61.4% | 30666.4 | 179.1 |
| load | iou-wrk-262230 | 262242 | 5.0% | 0.0% | 95.0% | 10180.1 | 5.1 |
| calibration | block-storage-u | 262230 | 29.5% | 0.7% | 69.7% | 21684.3 | 157.8 |
| calibration | iou-wrk-262230 | 262242 | 4.6% | 0.0% | 95.4% | 7164.9 | 2.9 |
| calibration | block-storage-c | 262222 | 2.6% | 0.0% | 97.4% | 237.4 | 0.4 |
| calibration | iou-wrk-262222 | 262502 | 2.0% | 0.2% | 97.8% | 115.7 | 2.1 |
| window-01 | block-storage-u | 262230 | 31.1% | 0.8% | 68.1% | 20613.7 | 164.6 |
| window-01 | iou-wrk-262230 | 262242 | 5.2% | 0.0% | 94.7% | 6834.8 | 4.9 |
| window-01 | block-storage-c | 262222 | 1.0% | 0.0% | 99.0% | 62.9 | 0.8 |
| window-02 | block-storage-u | 262230 | 31.2% | 0.8% | 68.0% | 20133.6 | 163.5 |
| window-02 | iou-wrk-262230 | 263439 | 1.9% | 0.0% | 98.1% | 2145.8 | 1.3 |
| window-02 | block-storage-c | 262222 | 1.3% | 0.0% | 98.7% | 98.1 | 1.0 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15550.3 | 110.1 | 0.103 | 10124.5 | 0.037 | 49.1% | 2.06 |
| load | dm-10 | 10645.9 | 157.1 | 0.004 | 0.0 | None | 4.4% | 0.05 |
| calibration | ublkb0 | 10812.7 | 64.3 | 0.053 | 7109.2 | 0.04 | 35.9% | 0.87 |
| calibration | dm-10 | 7501.9 | 155.1 | 0.004 | 0.0 | None | 4.0% | 0.04 |
| window-01 | ublkb0 | 10799.4 | 126.7 | 0.21 | 6753.7 | 0.043 | 40.5% | 2.72 |
| window-01 | dm-10 | 7706.4 | 165.3 | 0.004 | 0.0 | None | 3.9% | 0.04 |
| window-02 | ublkb0 | 10595.7 | 132.6 | 0.227 | 6580.5 | 0.044 | 40.1% | 2.87 |
| window-02 | dm-10 | 7639.1 | 176.7 | 0.005 | 0.0 | None | 4.3% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
