# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 201.265, 'device_write_bytes': 23912501248, 'backing_write_bytes': 34037338112, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.02', '1.60', '1.75'], 'mem_available_kib': 43204252, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.59', '1.72', '1.77']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8620.4 | 180 | 446 | 2.4777 | 508 | 173 | 290 | 1158 |
| window-01 | 1023068 | 7020.1 | 19234 | 25165 | 1.3084 | 117497 | 192 | 303 | 9723 |
| window-02 | 490204 | 6855.5 | 9881 | 13333 | 1.3493 | 63519 | 194 | 325 | 9963 |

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
| load | block-storage-u | 285662 | 37.5% | 1.1% | 61.4% | 30690.5 | 180.1 |
| load | iou-wrk-285662 | 285674 | 5.0% | 0.0% | 95.0% | 10192.2 | 5.5 |
| calibration | block-storage-u | 285662 | 29.4% | 1.0% | 69.6% | 21316.6 | 143.8 |
| calibration | iou-wrk-285662 | 285674 | 4.6% | 0.1% | 95.4% | 7041.9 | 11.2 |
| calibration | block-storage-c | 285653 | 2.5% | 0.0% | 97.4% | 230.4 | 0.0 |
| calibration | iou-wrk-285653 | 285932 | 1.8% | 0.8% | 97.4% | 111.5 | 11.2 |
| window-01 | block-storage-u | 285662 | 31.1% | 0.8% | 68.2% | 20632.3 | 163.6 |
| window-01 | iou-wrk-285662 | 285674 | 5.3% | 0.0% | 94.7% | 6842.1 | 5.8 |
| window-01 | block-storage-c | 285653 | 1.1% | 0.0% | 98.9% | 62.4 | 0.9 |
| window-02 | block-storage-u | 285662 | 31.3% | 0.8% | 68.0% | 20154.5 | 164.7 |
| window-02 | iou-wrk-285662 | 285674 | 5.4% | 0.0% | 94.6% | 6682.8 | 6.3 |
| window-02 | block-storage-c | 285653 | 1.4% | 0.0% | 98.6% | 100.3 | 1.0 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15568.8 | 110.2 | 0.102 | 10136.6 | 0.037 | 48.9% | 2.04 |
| load | dm-10 | 10658.3 | 156.9 | 0.004 | 0.0 | None | 4.4% | 0.05 |
| calibration | ublkb0 | 10621.8 | 63.2 | 0.055 | 6983.7 | 0.04 | 36.8% | 0.88 |
| calibration | dm-10 | 7374.4 | 155.5 | 0.004 | 0.0 | None | 4.0% | 0.04 |
| window-01 | ublkb0 | 10810.1 | 126.9 | 0.21 | 6760.4 | 0.043 | 40.5% | 2.72 |
| window-01 | dm-10 | 7714.9 | 166.0 | 0.005 | 0.0 | None | 4.2% | 0.05 |
| window-02 | ublkb0 | 10611.1 | 132.8 | 0.224 | 6589.9 | 0.044 | 40.2% | 2.84 |
| window-02 | dm-10 | 7655.0 | 179.2 | 0.005 | 0.0 | None | 4.5% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
