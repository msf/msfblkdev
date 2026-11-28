# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8819 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.794, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663801856}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.94', '1.76', '2.30'], 'mem_available_kib': 43417476, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.87', '1.82', '2.07']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 32862.5 | 1024 | 12061 | 11.779 | 0 | 83 | 3293 | 189792 |
| window-01 | 2257664 | 17798.0 | 8819 | 159213 | 18.0534 | 0 | 81 | 2245 | 312476 |
| window-02 | 2257664 | 14154.8 | 8819 | 172067 | 19.511 | 0 | 81 | 3031 | 396362 |
| window-03 | 2257664 | 12851.6 | 8819 | 174043 | 19.7351 | 0 | 81 | 3588 | 434110 |
| window-04 | 2257664 | 12514.4 | 8819 | 175297 | 19.8772 | 0 | 81 | 3719 | 467665 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 250421 | 64.2% | 0.3% | 35.5% | 1780.8 | 409.9 |
| load | iou-wrk-250421 | 250462 | 25.6% | 0.0% | 74.4% | 1825.8 | 12.9 |
| calibration | block-storage-u | 250421 | 42.3% | 0.0% | 57.7% | 6411.1 | 9.5 |
| calibration | block-storage-c | 250412 | 34.6% | 0.0% | 65.4% | 1459.3 | 14.3 |
| calibration | iou-wrk-250421 | 250462 | 20.9% | 0.1% | 79.1% | 2521.1 | 21.9 |
| calibration | iou-wrk-250421 | 250511 | 14.3% | 0.0% | 85.6% | 1761.5 | 17.5 |
| window-01 | block-storage-u | 250421 | 41.2% | 0.0% | 58.8% | 6602.9 | 13.7 |
| window-01 | block-storage-c | 250412 | 31.0% | 0.1% | 68.9% | 1323.9 | 15.5 |
| window-01 | iou-wrk-250421 | 250650 | 21.0% | 0.1% | 78.9% | 2631.0 | 20.0 |
| window-01 | iou-wrk-250412 | 250495 | 1.7% | 0.1% | 98.2% | 69.4 | 11.9 |
| window-02 | block-storage-u | 250421 | 38.8% | 0.0% | 61.2% | 5928.7 | 11.8 |
| window-02 | block-storage-c | 250412 | 27.2% | 0.1% | 72.6% | 1182.0 | 15.5 |
| window-02 | iou-wrk-250421 | 250917 | 24.1% | 0.1% | 75.7% | 2849.2 | 21.0 |
| window-02 | iou-wrk-250412 | 250495 | 4.9% | 0.2% | 94.9% | 129.6 | 20.0 |
| window-03 | block-storage-u | 250421 | 36.3% | 0.0% | 63.7% | 5511.9 | 11.3 |
| window-03 | block-storage-c | 250412 | 25.4% | 0.2% | 74.4% | 1129.6 | 15.8 |
| window-03 | iou-wrk-250421 | 251844 | 17.9% | 0.1% | 82.0% | 2045.9 | 11.0 |
| window-03 | iou-wrk-250412 | 250495 | 7.9% | 0.3% | 91.9% | 219.1 | 22.8 |
| window-04 | block-storage-u | 250421 | 35.6% | 0.0% | 64.3% | 5436.6 | 11.0 |
| window-04 | block-storage-c | 250412 | 25.1% | 0.2% | 74.6% | 1121.4 | 16.8 |
| window-04 | iou-wrk-250412 | 250495 | 8.4% | 0.3% | 91.3% | 246.8 | 23.6 |
| window-04 | iou-wrk-250421 | 252389 | 5.8% | 0.0% | 94.2% | 650.7 | 2.8 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11309.6 | 1413.7 | 5.186 | 0.0 | None | 93.1% | 58.65 |
| load | dm-11 | 2713.2 | 1426.2 | 0.062 | 0.0 | None | 16.7% | 0.17 |
| calibration | ublkb0 | 31699.7 | 123.3 | 0.89 | 121.5 | 2.072 | 96.0% | 28.47 |
| calibration | dm-11 | 4612.0 | 1455.0 | 0.045 | 0.0 | None | 38.5% | 0.39 |
| window-01 | ublkb0 | 17818.2 | 69.3 | 1.715 | 68.9 | 3.233 | 99.6% | 30.78 |
| window-01 | dm-11 | 4869.7 | 1255.2 | 0.035 | 0.0 | None | 35.3% | 0.36 |
| window-02 | ublkb0 | 14175.0 | 55.2 | 2.175 | 54.8 | 3.789 | 99.7% | 31.04 |
| window-02 | dm-11 | 4674.9 | 1083.2 | 0.033 | 0.0 | None | 32.9% | 0.34 |
| window-03 | ublkb0 | 12863.8 | 50.1 | 2.404 | 49.8 | 4.517 | 99.6% | 31.15 |
| window-03 | dm-11 | 4689.0 | 999.5 | 0.032 | 0.0 | None | 32.4% | 0.33 |
| window-04 | ublkb0 | 12530.7 | 48.8 | 2.471 | 48.5 | 4.336 | 99.7% | 31.17 |
| window-04 | dm-11 | 4706.7 | 981.8 | 0.032 | 0.0 | None | 32.9% | 0.34 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 2.2% | 0.0% |
| calibration | 0.3% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |
| window-04 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
