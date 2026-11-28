# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.641, 'device_write_bytes': 13931524096, 'backing_write_bytes': 22547316736, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.82', '1.52', '1.68'], 'mem_available_kib': 43493848, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.57', '1.67', '1.69']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9724.5 | 126 | 283 | 2.2386 | 37 | 94 | 517 | 7928 |
| window-01 | 1454291 | 9586.5 | 9095 | 27230 | 2.994 | 33 | 93 | 536 | 9394 |
| window-02 | 1473610 | 9539.6 | 9194 | 28540 | 3.1042 | 67 | 93 | 544 | 9605 |
| window-03 | 1477098 | 9515.5 | 9223 | 28483 | 3.0883 | 0 | 93 | 546 | 9669 |
| window-04 | 1475968 | 9476.8 | 9210 | 28867 | 3.1342 | 67 | 94 | 546 | 9835 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| integrity_check_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| integrity_check_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 295831 | 12.3% | 0.1% | 87.5% | 1876.7 | 17.8 |
| load | iou-wrk-295831 | 295843 | 3.0% | 0.0% | 97.0% | 494.6 | 2.4 |
| load | iou-wrk-295822 | 295943 | 2.3% | 0.2% | 97.6% | 132.2 | 3.0 |
| load | block-storage-c | 295822 | 1.9% | 0.0% | 98.1% | 271.3 | 0.2 |
| calibration | block-storage-u | 295831 | 25.8% | 0.3% | 73.9% | 16737.0 | 98.5 |
| calibration | iou-wrk-295831 | 295843 | 3.5% | 0.0% | 96.4% | 5477.6 | 2.6 |
| calibration | iou-wrk-295822 | 295943 | 1.3% | 0.1% | 98.5% | 64.7 | 3.9 |
| calibration | block-storage-c | 295822 | 1.2% | 0.0% | 98.8% | 133.2 | 0.0 |
| window-01 | block-storage-u | 295831 | 29.2% | 0.3% | 70.5% | 16835.4 | 111.8 |
| window-01 | iou-wrk-295831 | 295843 | 3.9% | 0.0% | 96.1% | 5514.5 | 2.8 |
| window-01 | block-storage-c | 295822 | 2.7% | 0.0% | 97.2% | 282.0 | 0.8 |
| window-01 | iou-wrk-295822 | 295943 | 2.6% | 0.2% | 97.2% | 136.9 | 13.8 |
| window-02 | block-storage-u | 295831 | 29.7% | 0.3% | 70.0% | 16722.2 | 113.7 |
| window-02 | block-storage-c | 295822 | 2.8% | 0.0% | 97.2% | 298.2 | 0.9 |
| window-02 | iou-wrk-295822 | 295943 | 2.8% | 0.2% | 97.0% | 144.9 | 13.6 |
| window-02 | iou-wrk-295831 | 297543 | 2.2% | 0.0% | 97.8% | 3327.3 | 1.7 |
| window-03 | block-storage-u | 295831 | 29.8% | 0.3% | 69.9% | 16670.3 | 117.1 |
| window-03 | iou-wrk-295831 | 297543 | 3.5% | 0.0% | 96.5% | 5466.5 | 2.8 |
| window-03 | block-storage-c | 295822 | 2.8% | 0.0% | 97.2% | 283.9 | 0.8 |
| window-03 | iou-wrk-295822 | 295943 | 2.7% | 0.3% | 97.0% | 137.8 | 18.9 |
| window-04 | block-storage-u | 295831 | 30.1% | 0.3% | 69.6% | 16591.1 | 116.2 |
| window-04 | iou-wrk-295831 | 297543 | 3.5% | 0.0% | 96.5% | 5439.7 | 2.8 |
| window-04 | block-storage-c | 295822 | 2.9% | 0.0% | 97.1% | 294.1 | 0.8 |
| window-04 | iou-wrk-295822 | 295943 | 2.9% | 0.2% | 96.9% | 143.1 | 15.9 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1542.7 | 129.2 | 0.668 | 381.9 | 0.137 | 12.7% | 1.08 |
| load | dm-10 | 784.7 | 209.1 | 0.052 | 0.0 | None | 5.9% | 0.06 |
| calibration | ublkb0 | 13406.7 | 55.0 | 0.042 | 5439.4 | 0.045 | 28.7% | 0.81 |
| calibration | dm-10 | 5778.3 | 123.1 | 0.004 | 0.0 | None | 3.5% | 0.04 |
| window-01 | ublkb0 | 13697.8 | 57.0 | 0.058 | 5460.5 | 0.048 | 33.6% | 1.05 |
| window-01 | dm-10 | 5906.0 | 170.5 | 0.006 | 0.0 | None | 5.6% | 0.06 |
| window-02 | ublkb0 | 13607.6 | 56.6 | 0.06 | 5427.8 | 0.048 | 34.1% | 1.08 |
| window-02 | dm-10 | 5920.8 | 175.7 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-03 | ublkb0 | 13582.6 | 56.5 | 0.062 | 5415.7 | 0.048 | 34.1% | 1.1 |
| window-03 | dm-10 | 5914.2 | 174.4 | 0.007 | 0.0 | None | 5.9% | 0.07 |
| window-04 | ublkb0 | 13512.3 | 56.2 | 0.063 | 5391.9 | 0.048 | 34.2% | 1.11 |
| window-04 | dm-10 | 5906.8 | 176.1 | 0.007 | 0.0 | None | 6.0% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
