# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 273.839, 'device_write_bytes': 23912861696, 'backing_write_bytes': 33779281920, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.94', '1.99', '2.70'], 'mem_available_kib': 43522392, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.68', '1.98', '2.39']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6359.7 | 180 | 430 | 2.3922 | 508 | 250 | 396 | 2652 |
| window-01 | 990406 | 5545.2 | 18246 | 23714 | 1.2997 | 108274 | 267 | 422 | 9546 |
| window-02 | 484223 | 5525.4 | 8897 | 11989 | 1.3474 | 56194 | 267 | 437 | 9597 |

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
| load | block-storage-u | 247397 | 27.5% | 0.8% | 71.7% | 30102.0 | 267.9 |
| load | iou-wrk-247397 | 247628 | 4.5% | 0.0% | 95.5% | 6230.7 | 2.5 |
| calibration | block-storage-u | 247397 | 22.3% | 0.6% | 77.1% | 21971.7 | 234.6 |
| calibration | iou-wrk-247397 | 248023 | 8.0% | 0.0% | 92.0% | 9964.1 | 11.1 |
| calibration | iou-wrk-247397 | 247628 | 5.9% | 0.0% | 94.1% | 6491.0 | 0.3 |
| calibration | block-storage-c | 247388 | 2.4% | 0.0% | 97.6% | 80.2 | 0.5 |
| window-01 | block-storage-u | 247397 | 24.8% | 0.7% | 74.5% | 21881.3 | 230.6 |
| window-01 | iou-wrk-247397 | 247628 | 7.6% | 0.0% | 92.4% | 8625.4 | 4.9 |
| window-02 | block-storage-u | 247397 | 24.8% | 0.7% | 74.5% | 21762.7 | 230.8 |
| window-02 | iou-wrk-247397 | 248735 | 8.1% | 0.0% | 91.9% | 9481.2 | 6.0 |
| window-02 | iou-wrk-247397 | 248827 | 5.0% | 0.0% | 95.0% | 6186.3 | 3.9 |
| window-02 | block-storage-c | 247388 | 1.1% | 0.0% | 98.9% | 40.9 | 0.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11524.4 | 81.6 | 0.124 | 7503.4 | 0.07 | 61.5% | 2.05 |
| load | dm-12 | 50391.9 | 281.2 | 0.001 | 0.0 | None | 6.6% | 0.07 |
| calibration | ublkb0 | 8176.1 | 48.6 | 0.084 | 5375.7 | 0.078 | 49.9% | 1.12 |
| calibration | dm-12 | 38004.6 | 242.1 | 0.001 | 0.0 | None | 6.6% | 0.07 |
| window-01 | ublkb0 | 8584.8 | 98.9 | 0.226 | 5379.0 | 0.078 | 51.3% | 2.58 |
| window-01 | dm-12 | 35703.2 | 244.2 | 0.001 | 0.0 | None | 5.3% | 0.06 |
| window-02 | ublkb0 | 8532.0 | 98.2 | 0.224 | 5346.2 | 0.077 | 50.7% | 2.54 |
| window-02 | dm-12 | 35444.4 | 246.9 | 0.001 | 0.0 | None | 5.5% | 0.06 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
