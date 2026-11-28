# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 202.383, 'device_write_bytes': 23912464384, 'backing_write_bytes': 34031308800, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.05', '1.67', '1.80'], 'mem_available_kib': 43447400, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.73', '1.78', '1.81']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8491.4 | 180 | 388 | 2.1581 | 508 | 176 | 295 | 1176 |
| window-01 | 1023068 | 7039.6 | 19234 | 24897 | 1.2944 | 117497 | 191 | 306 | 9670 |
| window-02 | 490198 | 6870.9 | 9881 | 13313 | 1.3473 | 60926 | 194 | 320 | 9931 |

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
| load | block-storage-u | 283177 | 37.5% | 1.1% | 61.4% | 30526.0 | 186.9 |
| load | iou-wrk-283177 | 283189 | 5.0% | 0.0% | 95.0% | 10135.3 | 5.2 |
| calibration | block-storage-u | 283177 | 28.6% | 0.8% | 70.6% | 20907.4 | 154.0 |
| calibration | iou-wrk-283177 | 283189 | 4.7% | 0.0% | 95.2% | 6902.5 | 5.9 |
| calibration | block-storage-c | 283168 | 1.9% | 0.1% | 98.0% | 184.6 | 0.0 |
| calibration | iou-wrk-283168 | 283447 | 1.6% | 0.3% | 98.1% | 89.9 | 7.2 |
| window-01 | block-storage-u | 283177 | 31.1% | 0.8% | 68.1% | 20685.8 | 165.3 |
| window-01 | iou-wrk-283177 | 283189 | 5.3% | 0.0% | 94.7% | 6859.5 | 4.8 |
| window-02 | block-storage-u | 283177 | 31.2% | 0.8% | 68.0% | 20170.4 | 161.2 |
| window-02 | iou-wrk-283177 | 283189 | 5.4% | 0.0% | 94.6% | 6689.1 | 7.3 |
| window-02 | block-storage-c | 283168 | 1.3% | 0.0% | 98.7% | 102.5 | 1.0 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15482.7 | 109.6 | 0.104 | 10080.5 | 0.037 | 49.2% | 2.06 |
| load | dm-10 | 10598.5 | 156.0 | 0.004 | 0.0 | None | 4.3% | 0.05 |
| calibration | ublkb0 | 10434.9 | 62.1 | 0.054 | 6860.9 | 0.041 | 37.6% | 0.86 |
| calibration | dm-10 | 7202.3 | 133.4 | 0.004 | 0.0 | None | 4.0% | 0.05 |
| window-01 | ublkb0 | 10840.0 | 127.2 | 0.211 | 6779.2 | 0.043 | 40.6% | 2.74 |
| window-01 | dm-10 | 7732.9 | 164.7 | 0.004 | 0.0 | None | 3.9% | 0.04 |
| window-02 | ublkb0 | 10621.7 | 133.0 | 0.229 | 6596.7 | 0.044 | 40.4% | 2.88 |
| window-02 | dm-10 | 7625.7 | 179.1 | 0.005 | 0.0 | None | 4.3% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
