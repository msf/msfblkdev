# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.323, 'device_write_bytes': 13931675648, 'backing_write_bytes': 22555463680, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.94', '1.80', '1.93'], 'mem_available_kib': 43462704, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.83', '1.73', '1.79']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9876.6 | 127 | 250 | 1.97 | 37 | 93 | 515 | 7992 |
| window-01 | 1448532 | 9581.4 | 9060 | 26811 | 2.9592 | 33 | 93 | 536 | 9343 |
| window-02 | 1473418 | 9553.9 | 9192 | 28681 | 3.1202 | 68 | 93 | 540 | 9437 |
| window-03 | 1477249 | 9509.2 | 9225 | 28495 | 3.0889 | 0 | 93 | 541 | 9628 |
| window-04 | 1475773 | 9522.2 | 9207 | 28581 | 3.1043 | 34 | 93 | 543 | 9705 |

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
| load | block-storage-u | 265910 | 12.1% | 0.1% | 87.8% | 1879.8 | 16.9 |
| load | iou-wrk-265910 | 265922 | 2.8% | 0.0% | 97.2% | 496.2 | 2.4 |
| load | iou-wrk-265901 | 266014 | 2.2% | 0.1% | 97.7% | 132.7 | 1.6 |
| load | block-storage-c | 265901 | 1.8% | 0.1% | 98.1% | 272.2 | 0.1 |
| calibration | block-storage-u | 265910 | 25.3% | 0.3% | 74.4% | 17228.7 | 109.1 |
| calibration | iou-wrk-265910 | 265922 | 3.2% | 0.0% | 96.8% | 5646.2 | 2.2 |
| calibration | iou-wrk-265901 | 266014 | 1.0% | 0.1% | 98.9% | 37.2 | 0.9 |
| window-01 | block-storage-u | 265910 | 29.0% | 0.3% | 70.7% | 16831.1 | 115.3 |
| window-01 | iou-wrk-265910 | 265922 | 3.8% | 0.0% | 96.2% | 5513.5 | 2.7 |
| window-01 | block-storage-c | 265901 | 2.6% | 0.0% | 97.3% | 278.0 | 0.9 |
| window-01 | iou-wrk-265901 | 266014 | 2.5% | 0.2% | 97.3% | 134.9 | 18.6 |
| window-02 | block-storage-u | 265910 | 29.7% | 0.3% | 70.0% | 16733.0 | 114.5 |
| window-02 | iou-wrk-265910 | 265922 | 3.7% | 0.0% | 96.3% | 5484.2 | 3.6 |
| window-02 | block-storage-c | 265901 | 2.8% | 0.0% | 97.2% | 301.4 | 0.7 |
| window-02 | iou-wrk-265901 | 266014 | 2.8% | 0.2% | 97.0% | 146.5 | 15.0 |
| window-03 | block-storage-u | 265910 | 29.6% | 0.3% | 70.1% | 16667.2 | 116.1 |
| window-03 | iou-wrk-265910 | 265922 | 3.7% | 0.0% | 96.3% | 5466.0 | 2.8 |
| window-03 | block-storage-c | 265901 | 2.8% | 0.0% | 97.2% | 285.2 | 0.8 |
| window-03 | iou-wrk-265901 | 266014 | 2.7% | 0.2% | 97.0% | 138.5 | 16.2 |
| window-04 | block-storage-u | 265910 | 29.8% | 0.3% | 69.9% | 16664.5 | 115.4 |
| window-04 | iou-wrk-265910 | 265922 | 3.6% | 0.0% | 96.3% | 5463.5 | 2.4 |
| window-04 | block-storage-c | 265901 | 2.8% | 0.0% | 97.1% | 292.2 | 0.7 |
| window-04 | iou-wrk-265901 | 266014 | 2.8% | 0.2% | 97.0% | 142.1 | 15.0 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1548.4 | 129.6 | 0.651 | 383.5 | 0.134 | 12.3% | 1.06 |
| load | dm-10 | 786.9 | 209.8 | 0.05 | 0.0 | None | 5.8% | 0.06 |
| calibration | ublkb0 | 13699.8 | 56.4 | 0.044 | 5613.9 | 0.043 | 31.9% | 0.85 |
| calibration | dm-10 | 5867.9 | 111.1 | 0.004 | 0.0 | None | 3.6% | 0.04 |
| window-01 | ublkb0 | 13689.2 | 56.9 | 0.058 | 5459.8 | 0.047 | 33.3% | 1.05 |
| window-01 | dm-10 | 5895.5 | 168.5 | 0.006 | 0.0 | None | 5.4% | 0.06 |
| window-02 | ublkb0 | 13624.1 | 56.7 | 0.058 | 5432.8 | 0.048 | 33.9% | 1.05 |
| window-02 | dm-10 | 5926.6 | 176.8 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-03 | ublkb0 | 13575.2 | 56.5 | 0.063 | 5414.7 | 0.048 | 34.2% | 1.12 |
| window-03 | dm-10 | 5915.2 | 174.4 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-04 | ublkb0 | 13580.0 | 56.5 | 0.062 | 5415.3 | 0.048 | 34.2% | 1.11 |
| window-04 | dm-10 | 5924.6 | 175.3 | 0.007 | 0.0 | None | 5.9% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
