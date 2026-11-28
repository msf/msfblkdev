# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 104.439, 'device_write_bytes': 13931909120, 'backing_write_bytes': 22682562560, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.96', '1.75', '1.83'], 'mem_available_kib': 43602948, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.47', '1.71', '1.74']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7747.2 | 129 | 281 | 2.1799 | 37 | 144 | 353 | 7995 |
| window-01 | 1382139 | 7795.9 | 8765 | 27066 | 3.0878 | 33 | 139 | 392 | 9375 |
| window-02 | 1406612 | 7743.8 | 8904 | 27810 | 3.1232 | 34 | 140 | 416 | 10051 |
| window-03 | 1409251 | 7703.0 | 8928 | 28515 | 3.1938 | 0 | 140 | 434 | 10156 |
| window-04 | 1408065 | 7691.1 | 8911 | 28788 | 3.2305 | 34 | 140 | 435 | 10250 |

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
| load | block-storage-u | 293443 | 9.4% | 0.1% | 90.6% | 2379.2 | 20.1 |
| load | iou-wrk-293443 | 293565 | 4.4% | 0.0% | 95.6% | 995.0 | 1.3 |
| load | block-storage-c | 293434 | 2.9% | 0.0% | 97.1% | 156.8 | 0.3 |
| calibration | block-storage-u | 293443 | 22.1% | 0.3% | 77.7% | 19355.8 | 163.3 |
| calibration | iou-wrk-293443 | 293565 | 10.1% | 0.0% | 89.8% | 12555.7 | 6.4 |
| calibration | iou-wrk-293443 | 293690 | 1.8% | 0.0% | 98.2% | 1749.2 | 1.4 |
| calibration | block-storage-c | 293434 | 1.7% | 0.0% | 98.3% | 67.0 | 0.0 |
| window-01 | block-storage-u | 293443 | 23.7% | 0.3% | 76.0% | 19329.0 | 166.7 |
| window-01 | iou-wrk-293443 | 293954 | 4.3% | 0.0% | 95.7% | 3935.2 | 2.7 |
| window-01 | block-storage-c | 293434 | 3.4% | 0.0% | 96.6% | 130.5 | 0.5 |
| window-02 | block-storage-u | 293443 | 23.7% | 0.3% | 76.1% | 19187.2 | 163.9 |
| window-02 | iou-wrk-293443 | 294348 | 3.8% | 0.0% | 96.2% | 3626.6 | 1.7 |
| window-02 | block-storage-c | 293434 | 3.5% | 0.0% | 96.5% | 132.6 | 0.6 |
| window-03 | block-storage-u | 293443 | 23.9% | 0.3% | 75.8% | 19137.0 | 164.6 |
| window-03 | iou-wrk-293443 | 294623 | 6.4% | 0.0% | 93.6% | 6524.0 | 3.8 |
| window-03 | block-storage-c | 293434 | 3.5% | 0.0% | 96.5% | 132.9 | 0.7 |
| window-04 | block-storage-u | 293443 | 24.1% | 0.3% | 75.6% | 19111.3 | 165.4 |
| window-04 | iou-wrk-293443 | 295019 | 13.1% | 0.0% | 86.9% | 13734.4 | 6.8 |
| window-04 | block-storage-c | 293434 | 3.6% | 0.0% | 96.4% | 135.9 | 0.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 1521.7 | 126.9 | 0.686 | 376.2 | 0.189 | 14.9% | 1.12 |
| load | dm-12 | 3085.8 | 215.6 | 0.014 | 0.0 | None | 6.3% | 0.07 |
| calibration | ublkb0 | 11015.7 | 46.0 | 0.065 | 4682.3 | 0.084 | 43.5% | 1.12 |
| calibration | dm-12 | 33086.4 | 210.2 | 0.001 | 0.0 | None | 4.6% | 0.05 |
| window-01 | ublkb0 | 11243.5 | 47.4 | 0.082 | 4653.2 | 0.085 | 44.9% | 1.33 |
| window-01 | dm-12 | 33118.6 | 256.1 | 0.002 | 0.0 | None | 6.8% | 0.07 |
| window-02 | ublkb0 | 11141.4 | 47.0 | 0.099 | 4615.6 | 0.086 | 45.2% | 1.5 |
| window-02 | dm-12 | 32898.0 | 255.7 | 0.002 | 0.0 | None | 6.9% | 0.08 |
| window-03 | ublkb0 | 11095.1 | 46.8 | 0.106 | 4598.2 | 0.086 | 45.4% | 1.57 |
| window-03 | dm-12 | 32811.6 | 258.0 | 0.002 | 0.0 | None | 7.0% | 0.08 |
| window-04 | ublkb0 | 11067.6 | 46.7 | 0.101 | 4587.4 | 0.087 | 45.6% | 1.51 |
| window-04 | dm-12 | 32760.1 | 259.2 | 0.002 | 0.0 | None | 7.0% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.6% | 0.0% |
| window-04 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
