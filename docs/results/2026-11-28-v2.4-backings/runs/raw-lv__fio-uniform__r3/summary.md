# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.699, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8664121344}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.04', '1.74', '1.80'], 'mem_available_kib': 38117652, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.57', '1.95', '1.89']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 69571.1 | 1024 | 5867 | 5.7303 | 0 | 82 | 4817 | 63177 |
| window-01 | 2359296 | 38903.4 | 9216 | 94044 | 10.2045 | 0 | 81 | 807 | 131596 |
| window-02 | 2359296 | 35883.9 | 9216 | 99635 | 10.8111 | 0 | 83 | 799 | 147849 |
| window-03 | 2359296 | 35327.8 | 9216 | 100808 | 10.9384 | 0 | 84 | 831 | 149946 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 292513 | 69.6% | 0.3% | 30.1% | 1240.5 | 417.6 |
| load | iou-wrk-292513 | 292554 | 20.7% | 0.0% | 79.3% | 1149.6 | 12.6 |
| calibration | block-storage-u | 292513 | 66.0% | 0.0% | 34.0% | 5946.0 | 33.7 |
| calibration | block-storage-c | 292504 | 18.5% | 0.4% | 81.1% | 2280.5 | 6.9 |
| calibration | iou-wrk-292504 | 292586 | 16.9% | 2.6% | 80.4% | 1109.1 | 306.7 |
| calibration | iou-wrk-292513 | 292554 | 16.8% | 0.0% | 83.2% | 1145.2 | 13.2 |
| window-01 | block-storage-u | 292513 | 76.7% | 0.5% | 22.7% | 5192.4 | 47.8 |
| window-01 | iou-wrk-292504 | 292586 | 23.8% | 1.8% | 74.4% | 1489.9 | 83.4 |
| window-01 | block-storage-c | 292504 | 23.2% | 0.3% | 76.4% | 3055.1 | 12.5 |
| window-01 | iou-wrk-292513 | 292554 | 7.1% | 0.0% | 92.8% | 667.3 | 7.2 |
| window-02 | block-storage-u | 292513 | 80.2% | 0.2% | 19.6% | 4879.6 | 22.5 |
| window-02 | iou-wrk-292504 | 292586 | 23.9% | 0.7% | 75.4% | 1471.6 | 48.7 |
| window-02 | block-storage-c | 292504 | 22.6% | 0.2% | 77.2% | 3014.2 | 13.1 |
| window-02 | iou-wrk-292513 | 292554 | 5.1% | 0.0% | 94.8% | 564.5 | 8.3 |
| window-03 | block-storage-u | 292513 | 80.0% | 0.2% | 19.8% | 4950.2 | 26.7 |
| window-03 | iou-wrk-292504 | 292586 | 23.5% | 1.6% | 74.9% | 1459.0 | 152.0 |
| window-03 | block-storage-c | 292504 | 22.3% | 0.3% | 77.3% | 2989.9 | 12.9 |
| window-03 | iou-wrk-292513 | 292554 | 5.2% | 0.0% | 94.8% | 558.6 | 5.3 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11498.9 | 1437.4 | 4.976 | 0.0 | None | 90.9% | 57.22 |
| load | dm-10 | 2680.8 | 1449.8 | 0.052 | 0.0 | None | 13.9% | 0.14 |
| calibration | ublkb0 | 62956.4 | 245.0 | 0.387 | 244.2 | 1.19 | 90.0% | 24.66 |
| calibration | dm-10 | 4908.0 | 1403.7 | 0.043 | 0.0 | None | 34.9% | 0.38 |
| window-01 | ublkb0 | 38711.5 | 150.6 | 0.744 | 150.0 | 1.558 | 99.0% | 29.02 |
| window-01 | dm-10 | 5630.4 | 1537.1 | 0.042 | 0.0 | None | 41.1% | 0.46 |
| window-02 | ublkb0 | 35799.5 | 139.3 | 0.811 | 138.4 | 1.874 | 99.2% | 29.3 |
| window-02 | dm-10 | 5860.4 | 1506.0 | 0.039 | 0.0 | None | 40.8% | 0.45 |
| window-03 | ublkb0 | 35258.9 | 137.2 | 0.825 | 136.3 | 1.456 | 99.2% | 29.27 |
| window-03 | dm-10 | 5938.9 | 1500.7 | 0.038 | 0.0 | None | 40.6% | 0.45 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.7% | 0.0% |
| calibration | 0.3% | 0.0% |
| window-01 | 0.3% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.3% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
