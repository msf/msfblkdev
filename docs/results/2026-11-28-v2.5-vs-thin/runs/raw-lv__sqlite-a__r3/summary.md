# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 100.334, 'device_write_bytes': 13931077632, 'backing_write_bytes': 22553382912, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.47', '1.82', '2.01'], 'mem_available_kib': 51550996, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['3.64', '3.23', '2.55']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 10045.8 | 127 | 310 | 2.4386 | 37 | 93 | 381 | 7254 |
| window-01 | 1449734 | 9796.6 | 9060 | 26274 | 2.9 | 33 | 95 | 501 | 8207 |
| window-02 | 1474673 | 9805.4 | 9191 | 27066 | 2.9446 | 34 | 95 | 486 | 8392 |
| window-03 | 1478555 | 9897.4 | 9220 | 26773 | 2.9038 | 67 | 94 | 441 | 8275 |
| window-04 | 1477883 | 10092.0 | 9197 | 26174 | 2.8458 | 0 | 93 | 399 | 8163 |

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
| load | block-storage-u | 368214 | 12.3% | 0.1% | 87.7% | 1912.9 | 19.1 |
| load | iou-wrk-368214 | 368226 | 2.9% | 0.0% | 97.0% | 504.8 | 3.0 |
| load | iou-wrk-368206 | 368330 | 2.3% | 0.1% | 97.6% | 135.5 | 4.5 |
| load | block-storage-c | 368206 | 1.9% | 0.0% | 98.0% | 277.7 | 0.2 |
| calibration | block-storage-u | 368214 | 27.1% | 0.3% | 72.6% | 17342.9 | 136.7 |
| calibration | iou-wrk-368214 | 368226 | 3.7% | 0.2% | 96.2% | 5653.1 | 1.8 |
| calibration | block-storage-c | 368206 | 1.7% | 0.1% | 98.2% | 182.9 | 0.0 |
| calibration | iou-wrk-368206 | 368330 | 1.7% | 0.1% | 98.3% | 89.2 | 5.8 |
| window-01 | block-storage-u | 368214 | 30.4% | 0.4% | 69.3% | 17121.1 | 118.1 |
| window-01 | iou-wrk-368214 | 368226 | 3.9% | 0.0% | 96.1% | 5618.1 | 4.5 |
| window-01 | block-storage-c | 368206 | 2.8% | 0.1% | 97.2% | 280.0 | 1.0 |
| window-01 | iou-wrk-368206 | 368330 | 2.6% | 0.2% | 97.2% | 136.2 | 13.7 |
| window-02 | block-storage-u | 368214 | 30.8% | 0.4% | 68.8% | 17079.0 | 120.1 |
| window-02 | iou-wrk-368214 | 368226 | 3.9% | 0.0% | 96.1% | 5603.5 | 4.1 |
| window-02 | block-storage-c | 368206 | 2.8% | 0.1% | 97.1% | 286.9 | 1.0 |
| window-02 | iou-wrk-368206 | 368330 | 2.7% | 0.2% | 97.0% | 139.8 | 15.2 |
| window-03 | block-storage-u | 368214 | 31.2% | 0.4% | 68.4% | 17211.7 | 121.2 |
| window-03 | iou-wrk-368214 | 368226 | 3.9% | 0.0% | 96.1% | 5652.0 | 4.7 |
| window-03 | block-storage-c | 368206 | 2.9% | 0.1% | 97.1% | 275.2 | 0.9 |
| window-03 | iou-wrk-368206 | 368330 | 2.7% | 0.3% | 97.1% | 133.9 | 14.6 |
| window-04 | block-storage-u | 368214 | 31.2% | 0.4% | 68.4% | 17455.4 | 123.0 |
| window-04 | iou-wrk-368214 | 373988 | 3.0% | 0.0% | 97.0% | 4677.7 | 3.3 |
| window-04 | block-storage-c | 368206 | 2.8% | 0.1% | 97.1% | 271.1 | 0.9 |
| window-04 | iou-wrk-368206 | 368330 | 2.6% | 0.2% | 97.2% | 132.2 | 15.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1575.6 | 132.1 | 0.611 | 389.6 | 0.137 | 12.4% | 1.02 |
| load | dm-10 | 800.6 | 213.9 | 0.052 | 0.0 | None | 6.1% | 0.07 |
| calibration | ublkb0 | 13719.6 | 56.4 | 0.046 | 5610.0 | 0.045 | 29.3% | 0.88 |
| calibration | dm-10 | 6002.1 | 137.7 | 0.003 | 0.0 | None | 3.3% | 0.03 |
| window-01 | ublkb0 | 13990.8 | 58.1 | 0.053 | 5567.3 | 0.048 | 34.2% | 1.01 |
| window-01 | dm-10 | 5997.3 | 168.6 | 0.006 | 0.0 | None | 5.6% | 0.06 |
| window-02 | ublkb0 | 13962.5 | 58.0 | 0.053 | 5554.9 | 0.048 | 34.2% | 1.0 |
| window-02 | dm-10 | 6016.7 | 170.8 | 0.007 | 0.0 | None | 5.9% | 0.07 |
| window-03 | ublkb0 | 14106.2 | 58.6 | 0.054 | 5604.6 | 0.049 | 34.8% | 1.03 |
| window-03 | dm-10 | 6071.6 | 170.1 | 0.006 | 0.0 | None | 5.8% | 0.07 |
| window-04 | ublkb0 | 14358.9 | 59.6 | 0.053 | 5687.3 | 0.048 | 34.8% | 1.03 |
| window-04 | dm-10 | 6156.8 | 169.5 | 0.006 | 0.0 | None | 5.8% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
