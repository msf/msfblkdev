# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 272.516, 'device_write_bytes': 23912906752, 'backing_write_bytes': 33704386560, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.11', '1.74', '1.82'], 'mem_available_kib': 43441716, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.89', '1.87', '1.87']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6242.7 | 180 | 424 | 2.3575 | 508 | 255 | 422 | 2441 |
| window-01 | 990363 | 5521.7 | 18246 | 23689 | 1.2983 | 108274 | 268 | 424 | 9558 |
| window-02 | 484209 | 5453.8 | 8897 | 11977 | 1.3462 | 56192 | 269 | 459 | 9763 |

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
| load | block-storage-u | 281458 | 27.5% | 0.8% | 71.6% | 30136.8 | 268.1 |
| load | iou-wrk-281458 | 281646 | 10.4% | 0.0% | 89.6% | 14683.5 | 8.2 |
| calibration | block-storage-u | 281458 | 22.6% | 0.6% | 76.8% | 21671.7 | 227.9 |
| calibration | iou-wrk-281458 | 282063 | 10.9% | 0.0% | 89.1% | 12259.7 | 7.7 |
| calibration | iou-wrk-281458 | 281646 | 3.7% | 0.0% | 96.3% | 3974.7 | 0.8 |
| calibration | block-storage-c | 281449 | 2.8% | 0.0% | 97.2% | 82.5 | 0.3 |
| window-01 | block-storage-u | 281458 | 24.8% | 0.7% | 74.6% | 21862.3 | 231.5 |
| window-01 | iou-wrk-281458 | 282410 | 1.9% | 0.0% | 98.1% | 2029.7 | 0.9 |
| window-02 | block-storage-u | 281458 | 24.5% | 0.7% | 74.9% | 21692.1 | 229.0 |
| window-02 | iou-wrk-281458 | 282496 | 11.0% | 0.0% | 89.0% | 13065.2 | 7.1 |
| window-02 | iou-wrk-281458 | 282410 | 2.6% | 0.0% | 97.4% | 2836.4 | 1.7 |
| window-02 | block-storage-c | 281449 | 1.0% | 0.0% | 99.0% | 38.1 | 0.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11576.5 | 81.9 | 0.123 | 7537.3 | 0.07 | 61.3% | 2.05 |
| load | dm-12 | 50021.7 | 279.9 | 0.001 | 0.0 | None | 6.6% | 0.07 |
| calibration | ublkb0 | 8064.6 | 48.0 | 0.083 | 5302.0 | 0.081 | 51.2% | 1.11 |
| calibration | dm-12 | 37481.2 | 237.7 | 0.002 | 0.0 | None | 7.1% | 0.08 |
| window-01 | ublkb0 | 8549.1 | 98.5 | 0.227 | 5356.5 | 0.079 | 51.7% | 2.57 |
| window-01 | dm-12 | 36129.8 | 245.3 | 0.001 | 0.0 | None | 5.5% | 0.06 |
| window-02 | ublkb0 | 8423.7 | 97.0 | 0.228 | 5278.3 | 0.079 | 50.9% | 2.55 |
| window-02 | dm-12 | 35992.1 | 247.5 | 0.001 | 0.0 | None | 5.7% | 0.06 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
