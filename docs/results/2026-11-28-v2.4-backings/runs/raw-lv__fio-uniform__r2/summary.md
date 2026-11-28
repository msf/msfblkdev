# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.801, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663916544}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.96', '1.58', '1.66'], 'mem_available_kib': 43503856, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.62', '1.79', '1.75']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 69130.8 | 1024 | 5991 | 5.8509 | 0 | 83 | 4686 | 51118 |
| window-01 | 2359296 | 39403.0 | 9216 | 94164 | 10.2176 | 0 | 84 | 815 | 126353 |
| window-02 | 2359296 | 36539.7 | 9216 | 98859 | 10.7269 | 0 | 82 | 848 | 147849 |
| window-03 | 2359296 | 35558.3 | 9216 | 101246 | 10.986 | 0 | 81 | 799 | 152044 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 277615 | 68.0% | 0.3% | 31.7% | 1237.1 | 409.6 |
| load | iou-wrk-277615 | 277656 | 24.8% | 0.0% | 75.2% | 1130.1 | 9.3 |
| calibration | block-storage-u | 277615 | 64.6% | 0.1% | 35.4% | 6728.4 | 42.4 |
| calibration | iou-wrk-277615 | 277656 | 18.5% | 0.0% | 81.5% | 1152.9 | 8.4 |
| calibration | block-storage-c | 277606 | 17.9% | 0.4% | 81.7% | 2372.3 | 12.0 |
| calibration | iou-wrk-277606 | 277685 | 17.6% | 6.1% | 76.3% | 1152.2 | 671.6 |
| window-01 | block-storage-u | 277615 | 77.8% | 0.1% | 22.1% | 5579.6 | 20.3 |
| window-01 | iou-wrk-277606 | 277685 | 23.9% | 1.2% | 74.9% | 1512.9 | 98.8 |
| window-01 | block-storage-c | 277606 | 23.2% | 0.4% | 76.4% | 3101.4 | 11.5 |
| window-02 | block-storage-u | 277615 | 80.2% | 0.1% | 19.8% | 4908.2 | 12.7 |
| window-02 | iou-wrk-277606 | 277685 | 24.1% | 0.4% | 75.5% | 1489.1 | 30.9 |
| window-02 | block-storage-c | 277606 | 22.4% | 0.2% | 77.4% | 3049.0 | 10.2 |
| window-02 | iou-wrk-277615 | 277852 | 4.9% | 0.1% | 95.0% | 541.0 | 8.0 |
| window-03 | block-storage-u | 277615 | 79.9% | 0.4% | 19.7% | 4778.5 | 40.6 |
| window-03 | iou-wrk-277606 | 277685 | 23.5% | 1.7% | 74.8% | 1480.1 | 130.2 |
| window-03 | block-storage-c | 277606 | 22.3% | 0.3% | 77.5% | 3033.5 | 11.7 |
| window-03 | iou-wrk-277615 | 277852 | 5.1% | 0.0% | 94.8% | 569.4 | 7.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11296.5 | 1412.1 | 5.193 | 0.0 | None | 93.0% | 58.66 |
| load | dm-10 | 2633.1 | 1424.2 | 0.071 | 0.0 | None | 18.8% | 0.19 |
| calibration | ublkb0 | 63054.4 | 245.3 | 0.387 | 243.9 | 1.104 | 90.5% | 24.7 |
| calibration | dm-10 | 5005.0 | 1435.5 | 0.045 | 0.0 | None | 37.0% | 0.4 |
| window-01 | ublkb0 | 39353.7 | 153.1 | 0.732 | 151.7 | 1.339 | 99.3% | 29.0 |
| window-01 | dm-10 | 5710.5 | 1564.6 | 0.041 | 0.0 | None | 40.9% | 0.45 |
| window-02 | ublkb0 | 36485.2 | 142.0 | 0.796 | 141.3 | 1.541 | 99.3% | 29.27 |
| window-02 | dm-10 | 5906.6 | 1522.9 | 0.038 | 0.0 | None | 40.5% | 0.45 |
| window-03 | ublkb0 | 35529.5 | 138.2 | 0.821 | 137.5 | 1.545 | 99.4% | 29.37 |
| window-03 | dm-10 | 6013.0 | 1518.8 | 0.037 | 0.0 | None | 40.1% | 0.44 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 2.1% | 0.0% |
| calibration | 1.0% | 0.0% |
| window-01 | 0.3% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
