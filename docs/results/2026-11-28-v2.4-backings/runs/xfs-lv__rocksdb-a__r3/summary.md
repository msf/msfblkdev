# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 324.174, 'device_write_bytes': 23912804352, 'backing_write_bytes': 33725870080, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.22', '1.64', '1.82'], 'mem_available_kib': 43511652, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.83', '2.00', '1.95']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 5242.1 | 180 | 347 | 1.9296 | 508 | 319 | 484 | 1045 |
| window-01 | 978276 | 4598.4 | 17026 | 22448 | 1.3184 | 99306 | 341 | 498 | 9791 |
| window-02 | 506710 | 4414.8 | 10381 | 13640 | 1.3139 | 67284 | 352 | 523 | 11029 |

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
| load | block-storage-u | 256804 | 24.1% | 0.7% | 75.2% | 25448.5 | 339.5 |
| load | iou-wrk-256804 | 257679 | 1.7% | 0.0% | 98.3% | 1397.3 | 1.1 |
| calibration | iou-wrk-256804 | 257679 | 22.2% | 0.4% | 77.4% | 15651.6 | 10.2 |
| calibration | block-storage-u | 256804 | 20.0% | 0.5% | 79.5% | 18474.9 | 274.5 |
| calibration | iou-wrk-256804 | 257765 | 3.9% | 0.1% | 96.1% | 2614.1 | 3.2 |
| calibration | block-storage-c | 256795 | 1.3% | 0.0% | 98.7% | 42.2 | 0.0 |
| window-01 | block-storage-u | 256804 | 21.4% | 0.6% | 78.0% | 18412.7 | 268.4 |
| window-02 | block-storage-u | 256804 | 21.3% | 0.6% | 78.1% | 17779.5 | 270.0 |
| window-02 | iou-wrk-256804 | 258229 | 21.0% | 0.3% | 78.6% | 13973.2 | 18.9 |
| window-02 | iou-wrk-256804 | 258397 | 4.8% | 0.1% | 95.1% | 2971.4 | 3.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 9762.1 | 69.1 | 0.146 | 6356.1 | 0.093 | 68.0% | 2.13 |
| load | dm-11 | 12620.9 | 142.0 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| calibration | ublkb0 | 6876.2 | 40.9 | 0.105 | 4518.5 | 0.111 | 58.1% | 1.26 |
| calibration | dm-11 | 9239.1 | 122.1 | 0.002 | 0.0 | None | 2.8% | 0.03 |
| window-01 | ublkb0 | 7121.3 | 77.9 | 0.256 | 4484.8 | 0.111 | 58.9% | 2.55 |
| window-01 | dm-11 | 9341.4 | 145.6 | 0.003 | 0.0 | None | 3.4% | 0.03 |
| window-02 | ublkb0 | 6925.7 | 88.0 | 0.297 | 4294.5 | 0.116 | 59.4% | 2.83 |
| window-02 | dm-11 | 9124.0 | 158.9 | 0.003 | 0.0 | None | 3.6% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
