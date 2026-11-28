# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.796, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8664027136}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.98', '1.52', '1.62'], 'mem_available_kib': 43455324, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.60', '1.76', '1.72']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 40711.9 | 1024 | 10566 | 10.3191 | 0 | 81 | 6455 | 156238 |
| window-01 | 2283776 | 25263.3 | 8921 | 133148 | 14.9253 | 0 | 82 | 2605 | 214958 |
| window-02 | 2283776 | 22538.0 | 8921 | 142808 | 16.0081 | 0 | 81 | 3097 | 235930 |
| window-03 | 2283776 | 21878.0 | 8921 | 145077 | 16.2625 | 0 | 81 | 2736 | 252707 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 276742 | 64.4% | 0.2% | 35.4% | 1784.2 | 409.9 |
| load | iou-wrk-276742 | 276786 | 29.1% | 0.0% | 70.9% | 1729.0 | 15.0 |
| calibration | block-storage-u | 276742 | 46.1% | 0.0% | 53.9% | 8069.6 | 18.4 |
| calibration | iou-wrk-276742 | 276786 | 39.2% | 0.0% | 60.8% | 5017.3 | 17.8 |
| calibration | block-storage-c | 276733 | 32.8% | 0.0% | 67.2% | 1512.3 | 19.0 |
| window-01 | block-storage-u | 276742 | 48.5% | 0.0% | 51.4% | 8290.7 | 15.3 |
| window-01 | block-storage-c | 276733 | 32.3% | 0.1% | 67.6% | 1531.8 | 13.2 |
| window-01 | iou-wrk-276742 | 276997 | 10.1% | 0.0% | 89.9% | 1573.6 | 9.7 |
| window-02 | block-storage-u | 276742 | 49.5% | 0.1% | 50.5% | 8036.2 | 15.2 |
| window-02 | block-storage-c | 276733 | 31.0% | 0.1% | 68.9% | 1473.6 | 12.0 |
| window-02 | iou-wrk-276742 | 277241 | 2.4% | 0.0% | 97.6% | 363.7 | 0.4 |
| window-03 | block-storage-u | 276742 | 49.3% | 0.1% | 50.7% | 8059.9 | 16.0 |
| window-03 | block-storage-c | 276733 | 30.4% | 0.1% | 69.5% | 1446.6 | 12.4 |
| window-03 | iou-wrk-276742 | 277430 | 9.2% | 0.0% | 90.8% | 1425.1 | 6.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11306.2 | 1413.3 | 5.262 | 0.0 | None | 94.4% | 59.49 |
| load | dm-12 | 3168.0 | 1427.1 | 0.059 | 0.0 | None | 18.8% | 0.19 |
| calibration | ublkb0 | 38783.8 | 150.9 | 0.711 | 150.5 | 1.526 | 94.8% | 27.81 |
| calibration | dm-12 | 6960.7 | 1564.7 | 0.038 | 0.0 | None | 41.7% | 0.48 |
| window-01 | ublkb0 | 25239.3 | 98.2 | 1.186 | 97.8 | 2.207 | 99.4% | 30.14 |
| window-01 | dm-12 | 9141.1 | 1476.1 | 0.026 | 0.0 | None | 40.8% | 0.46 |
| window-02 | ublkb0 | 22549.3 | 87.7 | 1.34 | 87.4 | 2.56 | 99.6% | 30.43 |
| window-02 | dm-12 | 10411.2 | 1417.1 | 0.021 | 0.0 | None | 38.9% | 0.43 |
| window-03 | ublkb0 | 21847.6 | 85.0 | 1.382 | 84.2 | 2.228 | 99.4% | 30.37 |
| window-03 | dm-12 | 10666.2 | 1395.5 | 0.02 | 0.0 | None | 38.7% | 0.43 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.9% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
