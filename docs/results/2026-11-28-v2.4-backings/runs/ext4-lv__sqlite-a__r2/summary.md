# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 97.037, 'device_write_bytes': 13930139648, 'backing_write_bytes': 22703042560, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.4-17-gc3ac866', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.80', '4.04', '3.80'], 'mem_available_kib': 34473636, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['2.39', '2.36', '2.89']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8085.4 | 128 | 303 | 2.3573 | 37 | 137 | 344 | 7554 |
| window-01 | 1386039 | 8120.5 | 8766 | 26369 | 3.0079 | 67 | 133 | 372 | 8543 |
| window-02 | 1410427 | 8049.6 | 8901 | 28202 | 3.1684 | 0 | 133 | 391 | 9681 |
| window-03 | 1413551 | 8055.6 | 8926 | 28965 | 3.2449 | 34 | 132 | 412 | 9686 |
| window-04 | 1412692 | 8027.6 | 8913 | 29450 | 3.304 | 33 | 133 | 423 | 9787 |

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
| load | block-storage-u | 213864 | 9.6% | 0.1% | 90.3% | 2525.1 | 22.1 |
| load | block-storage-c | 213855 | 2.9% | 0.0% | 97.1% | 161.1 | 0.6 |
| calibration | block-storage-u | 213864 | 20.4% | 0.3% | 79.3% | 19991.3 | 134.7 |
| calibration | iou-wrk-213864 | 214295 | 7.8% | 0.0% | 92.2% | 10128.3 | 4.1 |
| calibration | iou-wrk-213864 | 214348 | 4.2% | 0.0% | 95.8% | 4682.9 | 2.6 |
| calibration | block-storage-c | 213855 | 2.0% | 0.0% | 98.0% | 84.4 | 0.7 |
| window-01 | block-storage-u | 213864 | 21.6% | 0.3% | 78.1% | 19966.5 | 164.1 |
| window-01 | block-storage-c | 213855 | 3.2% | 0.0% | 96.8% | 131.2 | 0.5 |
| window-01 | iou-wrk-213864 | 214348 | 1.0% | 0.0% | 99.0% | 633.8 | 0.6 |
| window-02 | block-storage-u | 213864 | 21.9% | 0.3% | 77.8% | 19810.2 | 160.3 |
| window-02 | iou-wrk-213864 | 214986 | 4.0% | 0.0% | 96.0% | 3966.3 | 1.8 |
| window-02 | block-storage-c | 213855 | 3.5% | 0.0% | 96.5% | 140.8 | 0.9 |
| window-03 | block-storage-u | 213864 | 22.3% | 0.3% | 77.5% | 19851.1 | 162.0 |
| window-03 | iou-wrk-213864 | 214986 | 13.0% | 0.0% | 86.9% | 13948.9 | 6.8 |
| window-03 | block-storage-c | 213855 | 3.6% | 0.0% | 96.4% | 144.0 | 0.9 |
| window-04 | block-storage-u | 213864 | 22.5% | 0.3% | 77.2% | 19788.0 | 162.4 |
| window-04 | block-storage-c | 213855 | 3.6% | 0.0% | 96.4% | 146.8 | 0.9 |
| window-04 | iou-wrk-213864 | 214986 | 3.3% | 0.0% | 96.7% | 3168.4 | 2.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb1 | 1633.6 | 136.6 | 0.611 | 400.4 | 0.172 | 14.4% | 1.07 |
| load | dm-12 | 3288.6 | 232.1 | 0.012 | 0.0 | None | 5.6% | 0.06 |
| calibration | ublkb1 | 11434.1 | 47.6 | 0.066 | 4825.7 | 0.077 | 40.0% | 1.12 |
| calibration | dm-12 | 34141.7 | 225.6 | 0.001 | 0.0 | None | 4.4% | 0.05 |
| window-01 | ublkb1 | 11705.2 | 49.2 | 0.077 | 4809.7 | 0.08 | 43.6% | 1.28 |
| window-01 | dm-12 | 34214.1 | 261.4 | 0.001 | 0.0 | None | 6.5% | 0.07 |
| window-02 | ublkb1 | 11583.8 | 48.7 | 0.097 | 4762.8 | 0.08 | 43.9% | 1.5 |
| window-02 | dm-12 | 33955.6 | 266.8 | 0.002 | 0.0 | None | 7.0% | 0.08 |
| window-03 | ublkb1 | 11595.8 | 48.8 | 0.101 | 4765.6 | 0.08 | 44.1% | 1.55 |
| window-03 | dm-12 | 34025.0 | 270.8 | 0.002 | 0.0 | None | 7.0% | 0.08 |
| window-04 | ublkb1 | 11545.1 | 48.6 | 0.102 | 4746.9 | 0.08 | 44.3% | 1.56 |
| window-04 | dm-12 | 33919.3 | 272.5 | 0.001 | 0.0 | None | 7.0% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
