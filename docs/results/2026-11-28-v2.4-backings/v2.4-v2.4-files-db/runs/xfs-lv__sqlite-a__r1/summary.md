# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 109.948, 'device_write_bytes': 13931941888, 'backing_write_bytes': 22639157248, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.8-14-g442cdf5-dirty', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.19', '1.77', '2.00'], 'mem_available_kib': 49185900, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.87', '2.02', '2.02']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6616.4 | 130 | 303 | 2.3259 | 37 | 172 | 458 | 11287 |
| window-01 | 1371076 | 6358.9 | 8832 | 27239 | 3.084 | 67 | 174 | 542 | 12276 |
| window-02 | 1388674 | 6148.9 | 8950 | 28707 | 3.2072 | 0 | 180 | 573 | 12684 |
| window-03 | 1387947 | 5966.2 | 8972 | 29603 | 3.2993 | 34 | 185 | 589 | 13122 |
| window-04 | 1383793 | 5894.0 | 8944 | 29798 | 3.3314 | 33 | 188 | 601 | 13161 |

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
| load | block-storage-u | 883971 | 10.3% | 0.1% | 89.6% | 2333.2 | 28.9 |
| load | iou-wrk-883971 | 883982 | 8.7% | 0.1% | 91.2% | 1755.9 | 4.8 |
| load | block-storage-c | 883962 | 4.0% | 0.0% | 96.0% | 144.1 | 0.2 |
| calibration | block-storage-u | 883971 | 21.6% | 0.3% | 78.1% | 16978.6 | 149.6 |
| calibration | iou-wrk-883971 | 884312 | 9.6% | 0.2% | 90.2% | 8108.4 | 4.2 |
| calibration | iou-wrk-883971 | 883982 | 8.9% | 0.2% | 90.8% | 8428.0 | 7.3 |
| calibration | block-storage-c | 883962 | 2.2% | 0.0% | 97.8% | 70.1 | 0.0 |
| window-01 | block-storage-u | 883971 | 22.4% | 0.3% | 77.4% | 16612.2 | 155.6 |
| window-01 | block-storage-c | 883962 | 3.8% | 0.0% | 96.2% | 112.5 | 0.5 |
| window-01 | iou-wrk-883971 | 885761 | 1.6% | 0.0% | 98.4% | 805.2 | 1.6 |
| window-02 | block-storage-u | 883971 | 22.1% | 0.3% | 77.6% | 16193.6 | 154.1 |
| window-02 | block-storage-c | 883962 | 3.9% | 0.0% | 96.1% | 120.1 | 0.6 |
| window-02 | iou-wrk-883971 | 886256 | 2.9% | 0.0% | 97.0% | 1677.5 | 2.0 |
| window-03 | block-storage-u | 883971 | 22.3% | 0.3% | 77.4% | 15842.9 | 156.2 |
| window-03 | iou-wrk-883971 | 887111 | 5.2% | 0.1% | 94.7% | 3070.5 | 3.1 |
| window-03 | block-storage-c | 883962 | 3.9% | 0.0% | 96.1% | 120.6 | 0.7 |
| window-04 | block-storage-u | 883971 | 22.3% | 0.3% | 77.4% | 15698.6 | 155.9 |
| window-04 | block-storage-c | 883962 | 3.9% | 0.0% | 96.1% | 124.7 | 0.8 |
| window-04 | iou-wrk-883971 | 887664 | 1.4% | 0.0% | 98.6% | 626.7 | 1.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1439.6 | 120.6 | 0.832 | 357.5 | 0.311 | 19.6% | 1.31 |
| load | dm-11 | 1100.2 | 198.0 | 0.044 | 0.0 | None | 7.9% | 0.08 |
| calibration | ublkb13 | 9341.8 | 39.4 | 0.078 | 4079.6 | 0.106 | 45.6% | 1.17 |
| calibration | dm-11 | 8392.9 | 123.7 | 0.004 | 0.0 | None | 4.5% | 0.05 |
| window-01 | ublkb13 | 9235.7 | 39.6 | 0.106 | 3980.8 | 0.116 | 50.9% | 1.44 |
| window-01 | dm-11 | 8284.4 | 156.2 | 0.005 | 0.0 | None | 6.1% | 0.06 |
| window-02 | ublkb13 | 8919.8 | 38.3 | 0.113 | 3871.5 | 0.122 | 51.9% | 1.48 |
| window-02 | dm-11 | 8086.3 | 163.5 | 0.005 | 0.0 | None | 6.5% | 0.07 |
| window-03 | ublkb13 | 8667.9 | 37.3 | 0.122 | 3783.5 | 0.126 | 52.5% | 1.53 |
| window-03 | dm-11 | 7924.2 | 165.5 | 0.005 | 0.0 | None | 6.9% | 0.07 |
| window-04 | ublkb13 | 8555.6 | 36.9 | 0.123 | 3745.4 | 0.128 | 52.8% | 1.53 |
| window-04 | dm-11 | 7855.8 | 166.6 | 0.006 | 0.0 | None | 7.0% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
