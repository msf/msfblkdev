# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 108.233, 'device_write_bytes': 13932081152, 'backing_write_bytes': 22753607680, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.23', '1.83', '1.90'], 'mem_available_kib': 43473072, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.95', '1.94', '1.92']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6545.8 | 130 | 335 | 2.567 | 37 | 184 | 431 | 11082 |
| window-01 | 1349632 | 6199.8 | 8725 | 26969 | 3.091 | 67 | 190 | 477 | 10761 |
| window-02 | 1364142 | 5806.0 | 8852 | 28695 | 3.2416 | 34 | 201 | 512 | 11474 |
| window-03 | 1359042 | 5720.9 | 8832 | 29703 | 3.3631 | 0 | 204 | 523 | 11727 |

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
| load | block-storage-u | 258949 | 9.3% | 0.1% | 90.6% | 2348.5 | 24.3 |
| load | iou-wrk-258949 | 259114 | 4.6% | 0.0% | 95.4% | 996.3 | 3.1 |
| load | block-storage-c | 258940 | 2.9% | 0.0% | 97.1% | 152.4 | 0.2 |
| calibration | block-storage-u | 258949 | 21.1% | 0.3% | 78.6% | 17052.6 | 154.2 |
| calibration | iou-wrk-258949 | 259234 | 15.9% | 0.3% | 83.8% | 11009.5 | 7.6 |
| calibration | iou-wrk-258949 | 259114 | 5.7% | 0.1% | 94.1% | 5645.9 | 3.3 |
| calibration | block-storage-c | 258940 | 2.1% | 0.0% | 97.9% | 71.9 | 0.3 |
| window-01 | block-storage-u | 258949 | 20.6% | 0.3% | 79.1% | 16354.4 | 158.2 |
| window-01 | iou-wrk-258949 | 259289 | 8.0% | 0.1% | 91.9% | 4742.9 | 4.0 |
| window-01 | block-storage-c | 258940 | 3.1% | 0.0% | 96.9% | 109.6 | 0.5 |
| window-02 | block-storage-u | 258949 | 20.0% | 0.3% | 79.8% | 15587.4 | 158.8 |
| window-02 | iou-wrk-258949 | 260011 | 11.2% | 0.1% | 88.6% | 5599.0 | 4.6 |
| window-02 | block-storage-c | 258940 | 3.1% | 0.0% | 96.9% | 114.7 | 0.5 |
| window-03 | block-storage-u | 258949 | 20.2% | 0.3% | 79.6% | 15434.4 | 160.3 |
| window-03 | block-storage-c | 258940 | 3.1% | 0.0% | 96.9% | 119.8 | 0.7 |
| window-03 | iou-wrk-258949 | 261719 | 1.1% | 0.0% | 98.9% | 399.6 | 0.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1465.1 | 122.5 | 0.738 | 363.5 | 0.276 | 17.5% | 1.18 |
| load | dm-11 | 1122.2 | 203.0 | 0.033 | 0.0 | None | 5.7% | 0.06 |
| calibration | ublkb0 | 9341.4 | 39.5 | 0.083 | 4094.3 | 0.108 | 47.9% | 1.23 |
| calibration | dm-11 | 8476.9 | 136.4 | 0.003 | 0.0 | None | 3.7% | 0.04 |
| window-01 | ublkb0 | 9013.8 | 38.8 | 0.103 | 3920.8 | 0.125 | 53.0% | 1.42 |
| window-01 | dm-11 | 8150.0 | 159.6 | 0.004 | 0.0 | None | 4.6% | 0.05 |
| window-02 | ublkb0 | 8440.1 | 36.5 | 0.118 | 3724.8 | 0.137 | 55.1% | 1.51 |
| window-02 | dm-11 | 7779.3 | 166.0 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| window-03 | ublkb0 | 8324.2 | 36.0 | 0.125 | 3682.6 | 0.139 | 55.8% | 1.55 |
| window-03 | dm-11 | 7720.3 | 168.1 | 0.004 | 0.0 | None | 5.0% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
