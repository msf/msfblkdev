# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 101.935, 'device_write_bytes': 13931380736, 'backing_write_bytes': 22547087360, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.21', '2.55', '2.71'], 'mem_available_kib': 51584652, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['1.87', '1.96', '2.21']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9861.7 | 127 | 274 | 2.1604 | 37 | 93 | 399 | 7913 |
| window-01 | 1448710 | 9515.6 | 9068 | 26318 | 2.902 | 33 | 96 | 549 | 8653 |
| window-02 | 1472207 | 9497.5 | 9193 | 27239 | 2.9627 | 68 | 95 | 557 | 8796 |
| window-03 | 1475741 | 9629.0 | 9215 | 26872 | 2.9159 | 0 | 95 | 537 | 8642 |
| window-04 | 1475761 | 9755.9 | 9200 | 26492 | 2.8795 | 34 | 95 | 498 | 8577 |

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
| load | block-storage-u | 361635 | 12.3% | 0.1% | 87.6% | 1883.2 | 17.9 |
| load | iou-wrk-361635 | 361647 | 3.1% | 0.0% | 96.9% | 497.5 | 3.3 |
| load | iou-wrk-361627 | 361736 | 2.3% | 0.2% | 97.6% | 133.3 | 3.3 |
| load | block-storage-c | 361627 | 1.9% | 0.1% | 98.1% | 273.3 | 0.1 |
| calibration | block-storage-u | 361635 | 25.9% | 0.3% | 73.8% | 16881.7 | 125.0 |
| calibration | iou-wrk-361635 | 361647 | 3.7% | 0.0% | 96.3% | 5531.8 | 1.3 |
| calibration | iou-wrk-361627 | 361736 | 1.6% | 0.0% | 98.4% | 75.1 | 1.3 |
| calibration | block-storage-c | 361627 | 1.6% | 0.0% | 98.4% | 153.6 | 0.0 |
| window-01 | block-storage-u | 361635 | 29.6% | 0.3% | 70.1% | 16750.5 | 113.3 |
| window-01 | iou-wrk-361635 | 361647 | 3.9% | 0.0% | 96.1% | 5489.3 | 3.8 |
| window-01 | block-storage-c | 361627 | 2.6% | 0.0% | 97.3% | 272.6 | 0.8 |
| window-01 | iou-wrk-361627 | 361736 | 2.6% | 0.2% | 97.2% | 132.9 | 11.8 |
| window-02 | block-storage-u | 361635 | 29.8% | 0.3% | 69.8% | 16682.8 | 114.6 |
| window-02 | iou-wrk-361635 | 361647 | 3.8% | 0.0% | 96.2% | 5464.6 | 3.3 |
| window-02 | iou-wrk-361627 | 361736 | 2.8% | 0.2% | 97.1% | 137.4 | 13.8 |
| window-02 | block-storage-c | 361627 | 2.8% | 0.0% | 97.2% | 281.8 | 1.0 |
| window-03 | block-storage-u | 361635 | 30.5% | 0.4% | 69.2% | 16856.2 | 118.1 |
| window-03 | iou-wrk-361635 | 361647 | 3.9% | 0.0% | 96.1% | 5530.4 | 3.8 |
| window-03 | block-storage-c | 361627 | 2.8% | 0.0% | 97.2% | 269.4 | 0.7 |
| window-03 | iou-wrk-361627 | 361736 | 2.7% | 0.2% | 97.1% | 131.1 | 15.0 |
| window-04 | block-storage-u | 361635 | 30.9% | 0.4% | 68.8% | 16995.1 | 122.0 |
| window-04 | iou-wrk-361635 | 361647 | 3.9% | 0.0% | 96.1% | 5580.6 | 4.6 |
| window-04 | block-storage-c | 361627 | 2.8% | 0.1% | 97.2% | 270.1 | 1.0 |
| window-04 | iou-wrk-361627 | 361736 | 2.7% | 0.3% | 97.0% | 131.6 | 18.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1551.4 | 130.1 | 0.628 | 384.2 | 0.141 | 12.6% | 1.03 |
| load | dm-10 | 789.1 | 210.5 | 0.052 | 0.0 | None | 5.9% | 0.06 |
| calibration | ublkb0 | 13408.3 | 55.2 | 0.045 | 5492.7 | 0.045 | 31.4% | 0.85 |
| calibration | dm-10 | 5780.0 | 119.3 | 0.005 | 0.0 | None | 4.0% | 0.04 |
| window-01 | ublkb0 | 13607.6 | 56.6 | 0.052 | 5439.4 | 0.048 | 34.1% | 0.98 |
| window-01 | dm-10 | 5855.9 | 164.4 | 0.006 | 0.0 | None | 5.8% | 0.06 |
| window-02 | ublkb0 | 13548.6 | 56.4 | 0.054 | 5417.3 | 0.048 | 34.3% | 1.0 |
| window-02 | dm-10 | 5869.2 | 167.1 | 0.007 | 0.0 | None | 5.9% | 0.07 |
| window-03 | ublkb0 | 13746.8 | 57.2 | 0.055 | 5482.9 | 0.049 | 34.5% | 1.02 |
| window-03 | dm-10 | 5941.3 | 166.7 | 0.007 | 0.0 | None | 5.9% | 0.07 |
| window-04 | ublkb0 | 13903.2 | 57.8 | 0.054 | 5533.7 | 0.049 | 34.8% | 1.02 |
| window-04 | dm-10 | 5996.1 | 166.3 | 0.007 | 0.0 | None | 6.0% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
