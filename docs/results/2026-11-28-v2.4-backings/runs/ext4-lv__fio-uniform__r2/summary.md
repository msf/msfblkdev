# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.788, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663646208}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.03', '1.54', '1.75'], 'mem_available_kib': 43486960, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.35', '1.64', '1.78']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 41276.0 | 1024 | 10397 | 10.1538 | 0 | 81 | 5865 | 139461 |
| window-01 | 2283776 | 25395.9 | 8921 | 133448 | 14.9589 | 0 | 81 | 2441 | 217055 |
| window-02 | 2283776 | 22341.3 | 8921 | 142908 | 16.0193 | 0 | 80 | 2933 | 240124 |
| window-03 | 2283776 | 21543.4 | 8921 | 145006 | 16.2545 | 0 | 81 | 2769 | 258998 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 272610 | 64.4% | 0.2% | 35.4% | 1791.9 | 406.3 |
| load | iou-wrk-272610 | 272871 | 28.9% | 0.0% | 71.0% | 1729.9 | 11.6 |
| calibration | block-storage-u | 272610 | 45.5% | 0.1% | 54.4% | 7524.7 | 19.6 |
| calibration | iou-wrk-272610 | 272871 | 39.2% | 0.1% | 60.7% | 4997.1 | 30.2 |
| calibration | block-storage-c | 272599 | 33.1% | 0.1% | 66.9% | 1522.5 | 15.6 |
| window-01 | block-storage-u | 272610 | 48.7% | 0.0% | 51.3% | 8200.6 | 16.8 |
| window-01 | iou-wrk-272610 | 273744 | 34.3% | 0.0% | 65.7% | 5427.7 | 22.3 |
| window-01 | block-storage-c | 272599 | 33.2% | 0.1% | 66.8% | 1544.5 | 12.6 |
| window-02 | block-storage-u | 272610 | 48.9% | 0.0% | 51.1% | 7950.1 | 15.6 |
| window-02 | iou-wrk-272610 | 273956 | 33.6% | 0.0% | 66.3% | 5152.3 | 21.5 |
| window-02 | block-storage-c | 272599 | 31.1% | 0.1% | 68.8% | 1464.0 | 12.5 |
| window-03 | block-storage-u | 272610 | 48.9% | 0.0% | 51.0% | 7820.5 | 14.0 |
| window-03 | block-storage-c | 272599 | 30.5% | 0.1% | 69.5% | 1430.5 | 11.8 |
| window-03 | iou-wrk-272610 | 274249 | 17.3% | 0.0% | 82.7% | 2665.2 | 11.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11322.0 | 1415.3 | 5.241 | 0.0 | None | 94.2% | 59.34 |
| load | dm-12 | 3173.4 | 1429.1 | 0.057 | 0.0 | None | 18.2% | 0.18 |
| calibration | ublkb0 | 39381.4 | 153.2 | 0.701 | 152.2 | 1.739 | 94.9% | 27.86 |
| calibration | dm-12 | 6960.5 | 1563.5 | 0.037 | 0.0 | None | 41.9% | 0.48 |
| window-01 | ublkb0 | 25381.4 | 98.8 | 1.18 | 98.1 | 2.296 | 99.4% | 30.17 |
| window-01 | dm-12 | 9303.0 | 1487.9 | 0.025 | 0.0 | None | 41.0% | 0.46 |
| window-02 | ublkb0 | 22327.8 | 86.9 | 1.352 | 86.5 | 2.546 | 99.4% | 30.4 |
| window-02 | dm-12 | 10334.8 | 1404.2 | 0.021 | 0.0 | None | 38.8% | 0.43 |
| window-03 | ublkb0 | 21562.4 | 83.9 | 1.404 | 83.1 | 2.951 | 99.6% | 30.53 |
| window-03 | dm-12 | 10537.2 | 1376.7 | 0.02 | 0.0 | None | 38.9% | 0.43 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.8% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
