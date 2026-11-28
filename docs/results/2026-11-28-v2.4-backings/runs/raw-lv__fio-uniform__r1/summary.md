# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.943, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663887872}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.03', '2.47', '3.00'], 'mem_available_kib': 43398216, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.69', '2.23', '2.81']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 68089.4 | 1024 | 5979 | 5.839 | 0 | 82 | 4817 | 63701 |
| window-01 | 2359296 | 39608.1 | 9216 | 93597 | 10.1559 | 0 | 82 | 799 | 127402 |
| window-02 | 2359296 | 36242.8 | 9216 | 99366 | 10.7819 | 0 | 82 | 774 | 145752 |
| window-03 | 2359296 | 35610.4 | 9216 | 100897 | 10.9481 | 0 | 81 | 774 | 149946 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 246594 | 68.5% | 0.2% | 31.3% | 1176.6 | 393.0 |
| load | iou-wrk-246594 | 246635 | 24.2% | 0.0% | 75.8% | 1102.2 | 9.4 |
| calibration | block-storage-u | 246594 | 67.0% | 0.0% | 32.9% | 6077.9 | 17.2 |
| calibration | block-storage-c | 246586 | 19.4% | 0.2% | 80.4% | 2357.6 | 9.1 |
| calibration | iou-wrk-246586 | 246675 | 17.4% | 1.9% | 80.7% | 1147.6 | 199.2 |
| calibration | iou-wrk-246594 | 246635 | 17.2% | 0.0% | 82.7% | 1162.2 | 7.2 |
| window-01 | block-storage-u | 246594 | 77.5% | 0.3% | 22.2% | 5349.5 | 32.2 |
| window-01 | iou-wrk-246586 | 246675 | 23.9% | 1.5% | 74.7% | 1508.0 | 104.0 |
| window-01 | block-storage-c | 246586 | 23.0% | 0.3% | 76.7% | 3090.2 | 11.0 |
| window-01 | iou-wrk-246594 | 246635 | 7.1% | 0.1% | 92.8% | 679.7 | 13.1 |
| window-02 | block-storage-u | 246594 | 80.0% | 0.3% | 19.7% | 4741.3 | 32.1 |
| window-02 | iou-wrk-246586 | 246675 | 23.7% | 0.9% | 75.4% | 1485.6 | 36.7 |
| window-02 | block-storage-c | 246586 | 22.4% | 0.2% | 77.4% | 3042.8 | 10.7 |
| window-02 | iou-wrk-246594 | 246917 | 3.4% | 0.0% | 96.5% | 380.5 | 5.8 |
| window-03 | block-storage-u | 246594 | 80.4% | 0.1% | 19.5% | 4504.5 | 14.9 |
| window-03 | iou-wrk-246586 | 246675 | 23.7% | 0.5% | 75.9% | 1472.6 | 36.3 |
| window-03 | block-storage-c | 246586 | 22.3% | 0.3% | 77.5% | 3016.0 | 10.4 |
| window-03 | iou-wrk-246594 | 246917 | 5.1% | 0.1% | 94.8% | 568.3 | 9.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11025.1 | 1378.1 | 5.321 | 0.0 | None | 93.0% | 58.66 |
| load | dm-10 | 2568.7 | 1390.0 | 0.069 | 0.0 | None | 17.6% | 0.18 |
| calibration | ublkb0 | 62945.7 | 244.9 | 0.397 | 244.4 | 1.181 | 91.6% | 25.3 |
| calibration | dm-10 | 4932.7 | 1430.1 | 0.044 | 0.0 | None | 34.7% | 0.38 |
| window-01 | ublkb0 | 39515.6 | 153.8 | 0.728 | 152.8 | 1.375 | 99.2% | 28.99 |
| window-01 | dm-10 | 5697.6 | 1561.5 | 0.041 | 0.0 | None | 41.1% | 0.45 |
| window-02 | ublkb0 | 36206.9 | 140.9 | 0.804 | 140.3 | 1.434 | 99.4% | 29.3 |
| window-02 | dm-10 | 5924.0 | 1519.0 | 0.038 | 0.0 | None | 40.0% | 0.44 |
| window-03 | ublkb0 | 35531.0 | 138.3 | 0.82 | 137.3 | 1.664 | 99.2% | 29.36 |
| window-03 | dm-10 | 5986.1 | 1513.6 | 0.037 | 0.0 | None | 40.4% | 0.44 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.8% | 0.0% |
| calibration | 0.3% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
