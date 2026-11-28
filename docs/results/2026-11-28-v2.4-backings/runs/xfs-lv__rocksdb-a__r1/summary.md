# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 320.16, 'device_write_bytes': 23912857600, 'backing_write_bytes': 33677201408, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.95', '1.60', '1.69'], 'mem_available_kib': 43494796, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.67', '1.91', '1.87']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 5419.9 | 180 | 330 | 1.8334 | 508 | 306 | 488 | 1219 |
| window-01 | 978933 | 4825.4 | 17030 | 22572 | 1.3255 | 99306 | 322 | 467 | 9866 |
| window-02 | 506939 | 4703.8 | 10242 | 13347 | 1.3032 | 65812 | 326 | 492 | 10535 |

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
| load | block-storage-u | 278296 | 24.6% | 0.7% | 74.7% | 25876.8 | 354.3 |
| load | iou-wrk-278296 | 278308 | 10.3% | 0.2% | 89.5% | 9799.5 | 8.4 |
| calibration | block-storage-u | 278296 | 20.1% | 0.5% | 79.4% | 19077.7 | 261.9 |
| calibration | iou-wrk-278296 | 280038 | 19.7% | 0.4% | 79.9% | 16256.1 | 16.0 |
| calibration | iou-wrk-278296 | 278308 | 3.5% | 0.1% | 96.4% | 2631.3 | 1.4 |
| calibration | block-storage-c | 278287 | 1.1% | 0.0% | 99.0% | 30.1 | 0.0 |
| window-01 | block-storage-u | 278296 | 22.4% | 0.6% | 77.0% | 19232.6 | 250.7 |
| window-01 | iou-wrk-278296 | 280247 | 3.8% | 0.1% | 96.1% | 3013.7 | 2.8 |
| window-02 | block-storage-u | 278296 | 22.7% | 0.6% | 76.7% | 18844.5 | 257.3 |
| window-02 | iou-wrk-278296 | 280754 | 11.7% | 0.2% | 88.1% | 9025.7 | 10.7 |
| window-02 | iou-wrk-278296 | 280247 | 11.3% | 0.2% | 88.5% | 9045.8 | 12.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 9882.8 | 70.0 | 0.143 | 6434.6 | 0.091 | 67.9% | 2.13 |
| load | dm-11 | 12875.0 | 134.8 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| calibration | ublkb0 | 7115.6 | 42.3 | 0.1 | 4677.8 | 0.104 | 54.9% | 1.22 |
| calibration | dm-11 | 9551.3 | 131.3 | 0.003 | 0.0 | None | 3.0% | 0.03 |
| window-01 | ublkb0 | 7464.8 | 81.6 | 0.244 | 4701.3 | 0.102 | 56.8% | 2.54 |
| window-01 | dm-11 | 9693.3 | 144.9 | 0.003 | 0.0 | None | 3.5% | 0.04 |
| window-02 | ublkb0 | 7355.9 | 92.3 | 0.277 | 4567.7 | 0.104 | 57.2% | 2.79 |
| window-02 | dm-11 | 9620.4 | 158.0 | 0.003 | 0.0 | None | 3.8% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
