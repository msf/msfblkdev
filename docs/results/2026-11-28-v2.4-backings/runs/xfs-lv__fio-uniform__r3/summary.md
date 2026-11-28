# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 6.189, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663674880}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.88', '1.53', '1.70'], 'mem_available_kib': 38054956, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.48', '1.56', '1.67']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 32407.5 | 1024 | 12263 | 11.9765 | 0 | 82 | 4293 | 200278 |
| window-01 | 2257664 | 17616.7 | 8819 | 159739 | 18.1131 | 0 | 81 | 2146 | 316670 |
| window-02 | 2257664 | 14060.9 | 8819 | 171113 | 19.4028 | 0 | 80 | 3064 | 392167 |
| window-03 | 2257664 | 12723.4 | 8819 | 174578 | 19.7958 | 0 | 81 | 3621 | 434110 |
| window-04 | 2257664 | 12391.5 | 8819 | 175372 | 19.8858 | 0 | 81 | 3752 | 455082 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 287430 | 61.7% | 0.2% | 38.1% | 1694.6 | 383.2 |
| load | iou-wrk-287430 | 287471 | 26.9% | 0.0% | 73.1% | 1705.4 | 9.5 |
| calibration | block-storage-u | 287430 | 40.8% | 0.0% | 59.2% | 6973.1 | 23.7 |
| calibration | iou-wrk-287430 | 287471 | 37.2% | 0.1% | 62.7% | 4343.1 | 30.3 |
| calibration | block-storage-c | 287421 | 32.4% | 0.0% | 67.6% | 1442.0 | 12.2 |
| window-01 | block-storage-u | 287430 | 40.9% | 0.0% | 59.0% | 6649.2 | 15.2 |
| window-01 | iou-wrk-287430 | 287574 | 34.1% | 0.1% | 65.8% | 4245.4 | 30.8 |
| window-01 | block-storage-c | 287421 | 30.4% | 0.1% | 69.5% | 1315.3 | 14.7 |
| window-01 | iou-wrk-287421 | 287507 | 1.9% | 0.1% | 98.0% | 70.9 | 14.1 |
| window-02 | block-storage-u | 287430 | 38.5% | 0.0% | 61.4% | 5813.1 | 11.7 |
| window-02 | iou-wrk-287430 | 288014 | 27.0% | 0.1% | 72.9% | 3185.0 | 22.3 |
| window-02 | block-storage-c | 287421 | 26.8% | 0.2% | 73.1% | 1174.2 | 16.5 |
| window-02 | iou-wrk-287421 | 287507 | 5.3% | 0.2% | 94.4% | 141.1 | 22.0 |
| window-03 | block-storage-u | 287430 | 36.1% | 0.1% | 63.8% | 5532.8 | 11.8 |
| window-03 | iou-wrk-287430 | 288338 | 29.0% | 0.1% | 70.8% | 3290.4 | 17.5 |
| window-03 | block-storage-c | 287421 | 25.4% | 0.2% | 74.4% | 1128.2 | 17.9 |
| window-03 | iou-wrk-287421 | 287507 | 8.0% | 0.3% | 91.7% | 233.5 | 22.5 |
| window-04 | iou-wrk-287430 | 288338 | 38.1% | 0.2% | 61.7% | 4286.8 | 25.9 |
| window-04 | block-storage-u | 287430 | 35.6% | 0.0% | 64.3% | 5445.2 | 9.6 |
| window-04 | block-storage-c | 287421 | 25.1% | 0.2% | 74.7% | 1114.3 | 16.8 |
| window-04 | iou-wrk-287421 | 287507 | 8.4% | 0.3% | 91.3% | 248.3 | 23.9 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 10587.8 | 1323.5 | 5.433 | 0.0 | None | 91.2% | 57.52 |
| load | dm-11 | 2537.6 | 1335.1 | 0.063 | 0.0 | None | 16.1% | 0.16 |
| calibration | ublkb0 | 31142.8 | 121.2 | 0.909 | 120.0 | 1.337 | 95.5% | 28.47 |
| calibration | dm-11 | 4666.1 | 1453.4 | 0.047 | 0.0 | None | 39.1% | 0.39 |
| window-01 | ublkb0 | 17615.0 | 68.5 | 1.733 | 68.1 | 3.495 | 99.5% | 30.76 |
| window-01 | dm-11 | 4851.8 | 1245.2 | 0.036 | 0.0 | None | 34.9% | 0.36 |
| window-02 | ublkb0 | 14086.7 | 54.8 | 2.191 | 54.6 | 3.592 | 99.7% | 31.07 |
| window-02 | dm-11 | 4653.9 | 1071.2 | 0.033 | 0.0 | None | 32.5% | 0.33 |
| window-03 | ublkb0 | 12741.2 | 49.6 | 2.429 | 49.2 | 4.305 | 99.7% | 31.16 |
| window-03 | dm-11 | 4671.9 | 993.4 | 0.032 | 0.0 | None | 32.5% | 0.34 |
| window-04 | ublkb0 | 12406.1 | 48.3 | 2.496 | 47.9 | 4.951 | 99.7% | 31.21 |
| window-04 | dm-11 | 4668.5 | 972.5 | 0.032 | 0.0 | None | 33.0% | 0.34 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.5% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |
| window-04 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
