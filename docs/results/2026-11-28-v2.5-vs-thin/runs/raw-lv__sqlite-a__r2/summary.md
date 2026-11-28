# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 97.642, 'device_write_bytes': 13930250240, 'backing_write_bytes': 22544769024, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.6-0-g5a32d00', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.77', '2.85', '3.24'], 'mem_available_kib': 50927452, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['2.11', '2.19', '2.60']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 10151.6 | 127 | 260 | 2.0483 | 37 | 91 | 312 | 7779 |
| window-01 | 1451116 | 9830.1 | 9067 | 26446 | 2.9166 | 33 | 95 | 513 | 8198 |
| window-02 | 1474893 | 9933.2 | 9186 | 27130 | 2.9533 | 34 | 95 | 415 | 8263 |
| window-03 | 1479614 | 9775.4 | 9231 | 27012 | 2.926 | 34 | 95 | 521 | 8455 |
| window-04 | 1477093 | 9812.8 | 9206 | 26366 | 2.8639 | 0 | 95 | 485 | 8487 |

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
| load | block-storage-u | 481571 | 12.4% | 0.1% | 87.5% | 1957.4 | 23.2 |
| load | iou-wrk-481571 | 481586 | 3.0% | 0.0% | 97.0% | 515.9 | 3.8 |
| load | iou-wrk-481563 | 481741 | 2.3% | 0.2% | 97.5% | 139.0 | 6.6 |
| load | block-storage-c | 481563 | 2.0% | 0.1% | 98.0% | 285.0 | 0.4 |
| calibration | block-storage-u | 481571 | 26.7% | 0.3% | 73.0% | 17550.5 | 115.7 |
| calibration | iou-wrk-481571 | 481586 | 3.9% | 0.0% | 96.1% | 5751.4 | 3.2 |
| window-01 | block-storage-u | 481571 | 30.2% | 0.4% | 69.5% | 17175.1 | 116.4 |
| window-01 | iou-wrk-481571 | 481586 | 3.9% | 0.0% | 96.0% | 5635.2 | 4.7 |
| window-01 | block-storage-c | 481563 | 2.8% | 0.0% | 97.2% | 282.1 | 0.9 |
| window-01 | iou-wrk-481563 | 481741 | 2.6% | 0.2% | 97.2% | 137.3 | 13.7 |
| window-02 | block-storage-u | 481571 | 31.0% | 0.4% | 68.6% | 17260.7 | 120.3 |
| window-02 | iou-wrk-481571 | 481586 | 3.9% | 0.0% | 96.1% | 5664.8 | 5.0 |
| window-02 | block-storage-c | 481563 | 2.9% | 0.1% | 97.0% | 292.4 | 1.1 |
| window-02 | iou-wrk-481563 | 481741 | 2.7% | 0.3% | 97.0% | 142.4 | 18.1 |
| window-03 | block-storage-u | 481571 | 30.6% | 0.4% | 69.1% | 17047.1 | 117.6 |
| window-03 | iou-wrk-481571 | 481586 | 3.9% | 0.0% | 96.1% | 5592.6 | 4.1 |
| window-03 | block-storage-c | 481563 | 2.8% | 0.0% | 97.2% | 273.4 | 1.1 |
| window-03 | iou-wrk-481563 | 481741 | 2.6% | 0.2% | 97.2% | 133.1 | 14.9 |
| window-04 | block-storage-u | 481571 | 30.5% | 0.3% | 69.2% | 17074.7 | 118.3 |
| window-04 | iou-wrk-481571 | 481586 | 3.9% | 0.0% | 96.1% | 5603.2 | 4.2 |
| window-04 | block-storage-c | 481563 | 2.8% | 0.0% | 97.2% | 267.5 | 1.0 |
| window-04 | iou-wrk-481563 | 481741 | 2.6% | 0.2% | 97.2% | 130.3 | 14.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1620.8 | 135.7 | 0.585 | 398.1 | 0.139 | 12.5% | 1.0 |
| load | dm-10 | 819.2 | 219.6 | 0.049 | 0.0 | None | 5.9% | 0.06 |
| calibration | ublkb0 | 14023.1 | 57.6 | 0.055 | 5720.1 | 0.044 | 31.9% | 1.03 |
| calibration | dm-10 | 6013.7 | 117.5 | 0.004 | 0.0 | None | 3.4% | 0.04 |
| window-01 | ublkb0 | 14037.3 | 58.3 | 0.053 | 5583.2 | 0.048 | 34.1% | 1.01 |
| window-01 | dm-10 | 6016.1 | 170.1 | 0.006 | 0.0 | None | 5.5% | 0.06 |
| window-02 | ublkb0 | 14141.2 | 58.7 | 0.052 | 5615.5 | 0.048 | 34.2% | 1.01 |
| window-02 | dm-10 | 6083.7 | 173.4 | 0.006 | 0.0 | None | 5.9% | 0.07 |
| window-03 | ublkb0 | 13935.8 | 57.9 | 0.053 | 5544.8 | 0.048 | 34.5% | 1.01 |
| window-03 | dm-10 | 6008.8 | 169.4 | 0.006 | 0.0 | None | 5.9% | 0.07 |
| window-04 | ublkb0 | 13971.0 | 58.0 | 0.053 | 5556.5 | 0.048 | 34.2% | 1.0 |
| window-04 | dm-10 | 6015.4 | 166.2 | 0.006 | 0.0 | None | 5.8% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
