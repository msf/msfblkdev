# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 98.103, 'device_write_bytes': 13930442752, 'backing_write_bytes': 22721495040, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.4-17-gc3ac866', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.87', '2.24', '2.83'], 'mem_available_kib': 43176512, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.72', '2.77', '3.11']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7186.0 | 129 | 263 | 2.0343 | 37 | 161 | 401 | 8076 |
| window-01 | 1359752 | 6359.4 | 8772 | 27747 | 3.1632 | 33 | 184 | 492 | 9286 |
| window-02 | 1367038 | 6043.1 | 8839 | 28916 | 3.2713 | 34 | 193 | 517 | 10408 |
| window-03 | 1363915 | 5862.5 | 8844 | 29365 | 3.3204 | 34 | 199 | 514 | 11472 |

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
| load | block-storage-u | 217620 | 9.8% | 0.1% | 90.1% | 2569.3 | 29.4 |
| load | iou-wrk-217620 | 218470 | 5.0% | 0.0% | 95.0% | 1217.4 | 2.8 |
| load | block-storage-c | 217611 | 3.0% | 0.0% | 97.0% | 170.1 | 0.2 |
| calibration | block-storage-u | 217620 | 21.7% | 0.3% | 78.0% | 18223.5 | 179.3 |
| calibration | iou-wrk-217620 | 219438 | 12.0% | 0.2% | 87.8% | 11116.2 | 4.7 |
| calibration | iou-wrk-217620 | 218470 | 7.5% | 0.2% | 92.4% | 6775.5 | 3.3 |
| calibration | block-storage-c | 217611 | 1.2% | 0.0% | 98.8% | 39.9 | 0.0 |
| window-01 | iou-wrk-217620 | 219523 | 21.7% | 0.3% | 78.0% | 12967.3 | 11.6 |
| window-01 | block-storage-u | 217620 | 21.2% | 0.3% | 78.5% | 16678.7 | 159.2 |
| window-01 | block-storage-c | 217611 | 3.0% | 0.0% | 97.0% | 115.2 | 0.7 |
| window-02 | block-storage-u | 217620 | 20.7% | 0.3% | 79.0% | 16060.2 | 162.0 |
| window-02 | iou-wrk-217620 | 231959 | 11.0% | 0.1% | 88.8% | 5803.8 | 5.5 |
| window-02 | block-storage-c | 217611 | 3.1% | 0.0% | 96.9% | 119.8 | 0.8 |
| window-03 | block-storage-u | 217620 | 20.4% | 0.3% | 79.4% | 15718.5 | 156.5 |
| window-03 | iou-wrk-217620 | 245924 | 8.6% | 0.1% | 91.3% | 4203.5 | 4.2 |
| window-03 | block-storage-c | 217611 | 3.1% | 0.0% | 96.9% | 119.7 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1616.2 | 135.1 | 0.637 | 396.9 | 0.212 | 16.4% | 1.11 |
| load | dm-11 | 1227.8 | 223.3 | 0.028 | 0.0 | None | 5.5% | 0.06 |
| calibration | ublkb0 | 10281.8 | 43.2 | 0.071 | 4423.5 | 0.099 | 47.1% | 1.18 |
| calibration | dm-11 | 9056.7 | 122.3 | 0.002 | 0.0 | None | 2.9% | 0.03 |
| window-01 | ublkb0 | 9241.1 | 39.7 | 0.1 | 3998.8 | 0.123 | 53.1% | 1.41 |
| window-01 | dm-11 | 8331.6 | 170.5 | 0.003 | 0.0 | None | 4.5% | 0.05 |
| window-02 | ublkb0 | 8781.7 | 37.8 | 0.113 | 3841.0 | 0.13 | 54.4% | 1.5 |
| window-02 | dm-11 | 8031.4 | 170.8 | 0.004 | 0.0 | None | 4.6% | 0.05 |
| window-03 | ublkb0 | 8532.8 | 36.8 | 0.119 | 3753.3 | 0.136 | 55.3% | 1.52 |
| window-03 | dm-11 | 7860.0 | 169.5 | 0.004 | 0.0 | None | 4.9% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 1.1% | 0.0% |
| window-03 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
