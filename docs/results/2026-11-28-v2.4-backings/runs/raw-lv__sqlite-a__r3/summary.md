# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.605, 'device_write_bytes': 13931565056, 'backing_write_bytes': 22558318592, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.83', '1.46', '1.71'], 'mem_available_kib': 43486976, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.77', '1.71', '1.68']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9919.4 | 127 | 280 | 2.2054 | 37 | 96 | 345 | 7797 |
| window-01 | 1448621 | 9607.6 | 9058 | 27129 | 2.995 | 33 | 93 | 536 | 9154 |
| window-02 | 1473853 | 9576.6 | 9193 | 28473 | 3.0971 | 68 | 93 | 541 | 9529 |
| window-03 | 1477469 | 9557.6 | 9223 | 28468 | 3.0865 | 0 | 93 | 538 | 9715 |
| window-04 | 1476243 | 9488.3 | 9211 | 28667 | 3.1122 | 34 | 93 | 546 | 9720 |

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
| load | block-storage-u | 274546 | 12.3% | 0.1% | 87.6% | 1878.2 | 17.3 |
| load | iou-wrk-274546 | 274558 | 2.9% | 0.0% | 97.0% | 494.3 | 1.9 |
| load | iou-wrk-274537 | 274643 | 2.2% | 0.1% | 97.7% | 132.3 | 3.1 |
| load | block-storage-c | 274537 | 1.9% | 0.0% | 98.1% | 271.4 | 0.2 |
| calibration | block-storage-u | 274546 | 25.6% | 0.3% | 74.1% | 17247.9 | 121.0 |
| calibration | iou-wrk-274546 | 274558 | 3.5% | 0.0% | 96.5% | 5651.6 | 0.4 |
| calibration | block-storage-c | 274537 | 1.4% | 0.0% | 98.6% | 153.8 | 0.0 |
| calibration | iou-wrk-274537 | 274643 | 1.3% | 0.1% | 98.6% | 75.8 | 3.1 |
| window-01 | block-storage-u | 274546 | 29.0% | 0.3% | 70.8% | 16868.7 | 115.2 |
| window-01 | iou-wrk-274546 | 274558 | 3.9% | 0.0% | 96.1% | 5527.6 | 2.8 |
| window-01 | block-storage-c | 274537 | 2.7% | 0.0% | 97.3% | 282.5 | 0.8 |
| window-01 | iou-wrk-274537 | 274643 | 2.6% | 0.2% | 97.2% | 137.1 | 13.1 |
| window-02 | block-storage-u | 274546 | 29.4% | 0.3% | 70.3% | 16772.1 | 114.3 |
| window-02 | iou-wrk-274546 | 274558 | 3.8% | 0.0% | 96.2% | 5494.8 | 2.1 |
| window-02 | block-storage-c | 274537 | 2.8% | 0.0% | 97.2% | 298.4 | 0.9 |
| window-02 | iou-wrk-274537 | 274643 | 2.8% | 0.2% | 97.0% | 145.0 | 13.0 |
| window-03 | block-storage-u | 274546 | 29.6% | 0.3% | 70.1% | 16738.0 | 116.2 |
| window-03 | iou-wrk-274546 | 274558 | 3.7% | 0.0% | 96.2% | 5487.9 | 2.7 |
| window-03 | block-storage-c | 274537 | 2.8% | 0.0% | 97.2% | 287.0 | 1.0 |
| window-03 | iou-wrk-274537 | 274643 | 2.8% | 0.2% | 97.0% | 139.5 | 17.1 |
| window-04 | block-storage-u | 274546 | 29.8% | 0.3% | 69.9% | 16613.4 | 115.4 |
| window-04 | iou-wrk-274546 | 274558 | 3.7% | 0.0% | 96.3% | 5446.4 | 2.3 |
| window-04 | iou-wrk-274537 | 274643 | 2.8% | 0.2% | 96.9% | 142.2 | 19.9 |
| window-04 | block-storage-c | 274537 | 2.8% | 0.0% | 97.2% | 292.4 | 0.8 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1545.0 | 129.2 | 0.669 | 382.2 | 0.137 | 12.8% | 1.09 |
| load | dm-10 | 784.1 | 209.3 | 0.051 | 0.0 | None | 5.9% | 0.06 |
| calibration | ublkb0 | 13696.7 | 56.4 | 0.044 | 5611.7 | 0.043 | 29.1% | 0.85 |
| calibration | dm-10 | 5918.5 | 123.4 | 0.004 | 0.0 | None | 3.6% | 0.04 |
| window-01 | ublkb0 | 13732.4 | 57.1 | 0.057 | 5472.8 | 0.047 | 33.5% | 1.04 |
| window-01 | dm-10 | 5920.0 | 171.0 | 0.006 | 0.0 | None | 5.5% | 0.06 |
| window-02 | ublkb0 | 13655.6 | 56.8 | 0.058 | 5443.4 | 0.047 | 34.0% | 1.05 |
| window-02 | dm-10 | 5935.2 | 175.8 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-03 | ublkb0 | 13644.0 | 56.7 | 0.061 | 5437.2 | 0.048 | 33.9% | 1.09 |
| window-03 | dm-10 | 5937.5 | 175.1 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-04 | ublkb0 | 13532.6 | 56.3 | 0.063 | 5398.3 | 0.048 | 34.3% | 1.11 |
| window-04 | dm-10 | 5906.0 | 175.1 | 0.007 | 0.0 | None | 6.0% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
