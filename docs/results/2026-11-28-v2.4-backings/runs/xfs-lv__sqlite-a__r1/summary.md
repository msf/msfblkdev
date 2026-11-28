# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 107.907, 'device_write_bytes': 13932101632, 'backing_write_bytes': 22712651776, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.90', '1.40', '1.62'], 'mem_available_kib': 38093640, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.65', '1.93', '1.86']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6690.5 | 130 | 286 | 2.1961 | 37 | 174 | 448 | 8778 |
| window-01 | 1352624 | 5997.5 | 8768 | 28089 | 3.2034 | 33 | 196 | 493 | 11063 |
| window-02 | 1360390 | 5824.6 | 8824 | 28620 | 3.2434 | 34 | 200 | 512 | 11397 |
| window-03 | 1359586 | 5686.3 | 8839 | 30064 | 3.4011 | 34 | 204 | 531 | 11684 |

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
| load | block-storage-u | 289154 | 9.3% | 0.1% | 90.7% | 2355.8 | 25.2 |
| load | iou-wrk-289154 | 289166 | 7.8% | 0.1% | 92.1% | 1795.1 | 4.2 |
| load | block-storage-c | 289145 | 2.9% | 0.0% | 97.1% | 153.9 | 0.2 |
| calibration | block-storage-u | 289154 | 20.6% | 0.3% | 79.1% | 17362.6 | 154.6 |
| calibration | iou-wrk-289154 | 289166 | 20.6% | 0.4% | 79.0% | 17015.6 | 13.4 |
| calibration | block-storage-c | 289145 | 1.6% | 0.0% | 98.4% | 48.3 | 0.3 |
| window-01 | block-storage-u | 289154 | 20.2% | 0.3% | 79.6% | 15970.0 | 160.0 |
| window-01 | iou-wrk-289154 | 289772 | 7.0% | 0.1% | 92.9% | 3569.3 | 3.7 |
| window-01 | block-storage-c | 289145 | 3.0% | 0.0% | 97.0% | 109.6 | 0.9 |
| window-02 | block-storage-u | 289154 | 20.0% | 0.3% | 79.8% | 15627.9 | 157.2 |
| window-02 | iou-wrk-289154 | 290052 | 19.8% | 0.3% | 80.0% | 10321.2 | 8.3 |
| window-02 | block-storage-c | 289145 | 3.1% | 0.0% | 96.9% | 114.9 | 0.6 |
| window-03 | block-storage-u | 289154 | 20.0% | 0.3% | 79.7% | 15374.1 | 161.3 |
| window-03 | iou-wrk-289154 | 291633 | 7.9% | 0.1% | 92.0% | 3971.8 | 3.3 |
| window-03 | block-storage-c | 289145 | 3.1% | 0.0% | 96.9% | 121.0 | 0.7 |
| window-03 | iou-wrk-289154 | 291959 | 1.5% | 0.0% | 98.5% | 597.5 | 1.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1467.4 | 122.9 | 0.717 | 364.6 | 0.278 | 17.7% | 1.15 |
| load | dm-11 | 1125.6 | 202.9 | 0.032 | 0.0 | None | 5.6% | 0.06 |
| calibration | ublkb0 | 9634.8 | 40.7 | 0.093 | 4199.7 | 0.106 | 47.6% | 1.35 |
| calibration | dm-11 | 8633.6 | 122.4 | 0.003 | 0.0 | None | 3.4% | 0.03 |
| window-01 | ublkb0 | 8727.9 | 37.6 | 0.108 | 3823.4 | 0.131 | 54.0% | 1.44 |
| window-01 | dm-11 | 7961.8 | 163.5 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| window-02 | ublkb0 | 8467.8 | 36.6 | 0.117 | 3733.8 | 0.137 | 55.1% | 1.5 |
| window-02 | dm-11 | 7797.5 | 165.5 | 0.004 | 0.0 | None | 4.8% | 0.05 |
| window-03 | ublkb0 | 8277.5 | 35.8 | 0.127 | 3666.4 | 0.14 | 55.9% | 1.57 |
| window-03 | dm-11 | 7691.8 | 169.7 | 0.004 | 0.0 | None | 5.0% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.1% |
| calibration | 0.6% | 0.3% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
