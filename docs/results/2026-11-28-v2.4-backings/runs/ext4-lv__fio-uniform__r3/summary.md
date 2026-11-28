# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.943, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8663764992}
- environment {'commit': 'v2.5-0-g15cf817', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.97', '1.63', '1.85'], 'mem_available_kib': 43445708, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': 'e54fbe1eb3344f6532e0697b9ff3ca9d59edfea0f9e0cce33c7a5a9c42f18282', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '79e92e878c02f72c38e80d6e778b51bd04b20a8881e24d16766942456bcc8272'}}, load average at end ['1.71', '1.77', '1.87']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 39930.5 | 1024 | 10788 | 10.5361 | 0 | 83 | 7111 | 145752 |
| window-01 | 2283776 | 25370.8 | 8921 | 133707 | 14.988 | 0 | 82 | 2474 | 212861 |
| window-02 | 2283776 | 22328.4 | 8921 | 142601 | 15.9849 | 0 | 82 | 2966 | 240124 |
| window-03 | 2283776 | 21635.9 | 8921 | 144960 | 16.2493 | 0 | 81 | 2703 | 256901 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 254853 | 62.7% | 0.2% | 37.1% | 1726.1 | 402.6 |
| load | iou-wrk-254853 | 254895 | 26.6% | 0.0% | 73.4% | 1684.6 | 14.3 |
| calibration | block-storage-u | 254853 | 46.1% | 0.0% | 53.9% | 7675.8 | 25.1 |
| calibration | block-storage-c | 254844 | 33.0% | 0.1% | 67.0% | 1508.9 | 14.9 |
| calibration | iou-wrk-254853 | 254895 | 31.0% | 0.1% | 68.9% | 4061.0 | 32.2 |
| calibration | iou-wrk-254853 | 254938 | 7.9% | 0.1% | 92.0% | 1012.7 | 8.2 |
| window-01 | block-storage-u | 254853 | 48.4% | 0.1% | 51.5% | 8232.5 | 20.4 |
| window-01 | block-storage-c | 254844 | 32.8% | 0.1% | 67.2% | 1544.1 | 13.9 |
| window-01 | iou-wrk-254853 | 256143 | 3.2% | 0.0% | 96.8% | 493.0 | 0.7 |
| window-02 | block-storage-u | 254853 | 48.8% | 0.1% | 51.1% | 7970.8 | 17.4 |
| window-02 | block-storage-c | 254844 | 31.3% | 0.1% | 68.6% | 1459.9 | 13.2 |
| window-02 | iou-wrk-254853 | 256349 | 5.4% | 0.0% | 94.6% | 809.6 | 1.9 |
| window-03 | block-storage-u | 254853 | 49.4% | 0.0% | 50.6% | 7852.9 | 14.9 |
| window-03 | block-storage-c | 254844 | 30.8% | 0.1% | 69.1% | 1428.4 | 12.7 |
| window-03 | iou-wrk-254853 | 256479 | 23.2% | 0.0% | 76.8% | 3585.7 | 15.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 11026.8 | 1378.3 | 5.154 | 0.0 | None | 90.1% | 56.83 |
| load | dm-12 | 3085.3 | 1391.8 | 0.058 | 0.0 | None | 17.9% | 0.18 |
| calibration | ublkb0 | 37948.1 | 147.7 | 0.727 | 146.8 | 1.553 | 94.6% | 27.8 |
| calibration | dm-12 | 6994.7 | 1563.3 | 0.038 | 0.0 | None | 42.7% | 0.49 |
| window-01 | ublkb0 | 25380.4 | 98.8 | 1.181 | 98.2 | 1.912 | 99.5% | 30.16 |
| window-01 | dm-12 | 9242.0 | 1490.6 | 0.026 | 0.0 | None | 41.1% | 0.46 |
| window-02 | ublkb0 | 22327.5 | 86.9 | 1.352 | 86.4 | 2.695 | 99.5% | 30.41 |
| window-02 | dm-12 | 10309.1 | 1401.2 | 0.021 | 0.0 | None | 39.0% | 0.43 |
| window-03 | ublkb0 | 21640.9 | 84.2 | 1.397 | 83.8 | 2.597 | 99.5% | 30.46 |
| window-03 | dm-12 | 10542.7 | 1381.2 | 0.02 | 0.0 | None | 39.0% | 0.43 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.6% | 0.0% |
| calibration | 0.2% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.2% | 0.0% |
| window-03 | 0.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
