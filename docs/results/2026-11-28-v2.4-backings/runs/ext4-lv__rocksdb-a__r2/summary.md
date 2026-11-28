# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 272.042, 'device_write_bytes': 23912935424, 'backing_write_bytes': 33778139136, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.02', '1.54', '1.72'], 'mem_available_kib': 43401376, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.82', '1.97', '1.90']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6371.4 | 180 | 431 | 2.396 | 508 | 251 | 395 | 2528 |
| window-01 | 990406 | 5577.2 | 18186 | 23705 | 1.3034 | 108274 | 267 | 417 | 9405 |
| window-02 | 485826 | 5457.0 | 8906 | 11986 | 1.3458 | 55711 | 270 | 437 | 9356 |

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
| load | block-storage-u | 269038 | 27.6% | 0.8% | 71.6% | 30172.9 | 271.0 |
| load | iou-wrk-269038 | 269819 | 1.1% | 0.0% | 98.9% | 1442.2 | 1.2 |
| calibration | block-storage-u | 269038 | 22.2% | 0.7% | 77.1% | 21988.5 | 232.4 |
| calibration | iou-wrk-269038 | 269819 | 14.4% | 0.0% | 85.6% | 16474.7 | 11.1 |
| calibration | block-storage-c | 269029 | 2.5% | 0.0% | 97.5% | 82.1 | 0.0 |
| window-01 | block-storage-u | 269038 | 24.9% | 0.7% | 74.4% | 21876.8 | 229.1 |
| window-01 | iou-wrk-269038 | 269930 | 10.2% | 0.0% | 89.7% | 12398.3 | 7.9 |
| window-02 | block-storage-u | 269038 | 24.5% | 0.6% | 74.9% | 21729.8 | 228.4 |
| window-02 | iou-wrk-269038 | 269930 | 12.6% | 0.0% | 87.3% | 15113.1 | 9.7 |
| window-02 | block-storage-c | 269029 | 1.1% | 0.0% | 98.9% | 41.2 | 0.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11596.9 | 82.1 | 0.123 | 7550.6 | 0.07 | 61.2% | 2.05 |
| load | dm-12 | 50022.9 | 280.3 | 0.001 | 0.0 | None | 6.5% | 0.07 |
| calibration | ublkb0 | 8176.5 | 48.6 | 0.085 | 5375.9 | 0.079 | 51.2% | 1.13 |
| calibration | dm-12 | 38016.2 | 242.9 | 0.001 | 0.0 | None | 6.5% | 0.07 |
| window-01 | ublkb0 | 8628.6 | 99.1 | 0.223 | 5408.0 | 0.077 | 51.1% | 2.55 |
| window-01 | dm-12 | 35402.3 | 243.5 | 0.001 | 0.0 | None | 5.4% | 0.06 |
| window-02 | ublkb0 | 8426.6 | 96.8 | 0.222 | 5281.4 | 0.079 | 50.8% | 2.5 |
| window-02 | dm-12 | 36226.6 | 248.2 | 0.001 | 0.0 | None | 5.6% | 0.06 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
