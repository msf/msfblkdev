# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 104.371, 'device_write_bytes': 13931843584, 'backing_write_bytes': 22729859072, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.09', '1.63', '1.99'], 'mem_available_kib': 43525148, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.75', '1.83', '1.92']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7399.4 | 129 | 308 | 2.3849 | 37 | 152 | 402 | 7908 |
| window-01 | 1378676 | 7776.4 | 8745 | 27151 | 3.1047 | 33 | 140 | 408 | 9317 |
| window-02 | 1406402 | 7749.2 | 8902 | 27860 | 3.1296 | 34 | 140 | 415 | 10013 |
| window-03 | 1409351 | 7677.2 | 8931 | 28937 | 3.24 | 34 | 141 | 430 | 10290 |
| window-04 | 1407734 | 7709.1 | 8909 | 28986 | 3.2536 | 33 | 140 | 437 | 10159 |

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
| load | block-storage-u | 252591 | 9.6% | 0.1% | 90.4% | 2379.2 | 18.8 |
| load | block-storage-c | 252582 | 2.9% | 0.0% | 97.1% | 154.3 | 0.2 |
| calibration | block-storage-u | 252591 | 23.5% | 0.3% | 76.2% | 18526.9 | 152.5 |
| calibration | iou-wrk-252591 | 252844 | 11.0% | 0.0% | 89.0% | 12477.4 | 6.4 |
| calibration | block-storage-c | 252582 | 2.0% | 0.0% | 98.0% | 73.0 | 0.0 |
| window-01 | block-storage-u | 252591 | 23.8% | 0.3% | 75.9% | 19288.2 | 165.3 |
| window-01 | iou-wrk-252591 | 252928 | 9.9% | 0.0% | 90.1% | 10246.1 | 5.6 |
| window-01 | block-storage-c | 252582 | 3.4% | 0.0% | 96.5% | 132.1 | 0.3 |
| window-02 | block-storage-u | 252591 | 23.8% | 0.3% | 75.9% | 19201.6 | 162.9 |
| window-02 | block-storage-c | 252582 | 3.5% | 0.0% | 96.5% | 133.0 | 0.7 |
| window-02 | iou-wrk-252591 | 253471 | 2.9% | 0.0% | 97.1% | 2831.3 | 1.6 |
| window-03 | block-storage-u | 252591 | 24.1% | 0.3% | 75.6% | 19095.3 | 166.6 |
| window-03 | block-storage-c | 252582 | 3.6% | 0.0% | 96.4% | 136.9 | 0.7 |
| window-03 | iou-wrk-252591 | 253906 | 2.2% | 0.0% | 97.8% | 1949.8 | 1.0 |
| window-04 | block-storage-u | 252591 | 24.2% | 0.3% | 75.5% | 19149.6 | 166.9 |
| window-04 | iou-wrk-252591 | 254110 | 7.3% | 0.0% | 92.7% | 7418.3 | 4.0 |
| window-04 | block-storage-c | 252582 | 3.6% | 0.0% | 96.4% | 138.5 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1518.4 | 127.0 | 0.71 | 376.3 | 0.193 | 15.1% | 1.15 |
| load | dm-12 | 3092.2 | 216.2 | 0.013 | 0.0 | None | 6.1% | 0.06 |
| calibration | ublkb0 | 10447.2 | 43.8 | 0.085 | 4468.7 | 0.087 | 41.5% | 1.29 |
| calibration | dm-12 | 31628.7 | 209.3 | 0.001 | 0.0 | None | 5.1% | 0.05 |
| window-01 | ublkb0 | 11212.8 | 47.3 | 0.083 | 4642.4 | 0.086 | 45.0% | 1.33 |
| window-01 | dm-12 | 33062.7 | 256.3 | 0.002 | 0.0 | None | 6.7% | 0.07 |
| window-02 | ublkb0 | 11151.3 | 47.0 | 0.098 | 4618.9 | 0.086 | 45.5% | 1.49 |
| window-02 | dm-12 | 32932.4 | 256.2 | 0.002 | 0.0 | None | 6.8% | 0.07 |
| window-03 | ublkb0 | 11057.6 | 46.7 | 0.103 | 4585.4 | 0.087 | 45.8% | 1.53 |
| window-03 | dm-12 | 32738.0 | 259.5 | 0.002 | 0.0 | None | 7.0% | 0.08 |
| window-04 | ublkb0 | 11089.5 | 46.8 | 0.102 | 4596.0 | 0.087 | 45.7% | 1.53 |
| window-04 | dm-12 | 32833.8 | 260.8 | 0.002 | 0.0 | None | 6.9% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
