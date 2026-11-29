# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 281.861, 'device_write_bytes': 23912796160, 'backing_write_bytes': 33750396928, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.8-14-g442cdf5-dirty', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.47', '2.15', '2.15'], 'mem_available_kib': 50101440, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.85', '2.22', '2.24']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6113.9 | 180 | 458 | 2.5426 | 508 | 259 | 458 | 2701 |
| window-01 | 990342 | 5108.3 | 18221 | 23673 | 1.2992 | 108274 | 282 | 523 | 11227 |
| window-02 | 484858 | 5126.5 | 8900 | 12029 | 1.3516 | 55992 | 282 | 519 | 11283 |
| window-03 | 485973 | 5096.4 | 9943 | 13228 | 1.3303 | 65430 | 281 | 540 | 12207 |
| window-04 | 435989 | 4947.4 | 9327 | 12175 | 1.3053 | 60172 | 286 | 570 | 12397 |
| window-05 | 416980 | 5102.1 | 7940 | 10576 | 1.3319 | 51534 | 281 | 543 | 11645 |
| window-06 | 468446 | 4908.7 | 9706 | 12652 | 1.3035 | 59752 | 287 | 660 | 12364 |
| window-07 | 430542 | 4979.1 | 9120 | 11827 | 1.2968 | 63161 | 285 | 561 | 12064 |
| window-08 | 421114 | 5128.6 | 7435 | 10128 | 1.3622 | 45305 | 282 | 513 | 11571 |
| window-09 | 505272 | 5051.3 | 10204 | 13470 | 1.32 | 66582 | 282 | 536 | 12055 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| consistency_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| consistency_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 868436 | 27.3% | 0.8% | 71.8% | 29079.0 | 277.3 |
| load | iou-wrk-868436 | 868856 | 2.7% | 0.0% | 97.3% | 3586.8 | 1.6 |
| calibration | block-storage-u | 868436 | 22.3% | 0.6% | 77.1% | 21149.5 | 212.6 |
| calibration | iou-wrk-868436 | 869160 | 10.8% | 0.0% | 89.2% | 11696.7 | 12.7 |
| calibration | iou-wrk-868436 | 868856 | 4.2% | 0.0% | 95.8% | 4147.6 | 2.1 |
| calibration | block-storage-c | 868427 | 3.3% | 0.0% | 96.7% | 90.2 | 0.3 |
| window-01 | block-storage-u | 868436 | 24.2% | 0.6% | 75.2% | 20385.5 | 228.7 |
| window-01 | iou-wrk-868436 | 869506 | 4.5% | 0.0% | 95.5% | 4435.4 | 3.7 |
| window-02 | block-storage-u | 868436 | 24.4% | 0.6% | 75.0% | 20255.2 | 228.2 |
| window-02 | iou-wrk-868436 | 870708 | 10.6% | 0.0% | 89.4% | 11743.3 | 7.2 |
| window-02 | iou-wrk-868436 | 869506 | 2.7% | 0.0% | 97.2% | 2941.5 | 1.9 |
| window-02 | block-storage-c | 868427 | 1.3% | 0.0% | 98.7% | 39.6 | 0.3 |
| window-03 | block-storage-u | 868436 | 24.9% | 0.7% | 74.5% | 20161.8 | 226.3 |
| window-03 | iou-wrk-868436 | 870708 | 8.4% | 0.0% | 91.5% | 9275.8 | 7.2 |
| window-03 | iou-wrk-868436 | 869506 | 5.3% | 0.0% | 94.7% | 5311.8 | 3.2 |
| window-03 | block-storage-c | 868427 | 1.3% | 0.0% | 98.7% | 41.1 | 0.1 |
| window-04 | block-storage-u | 868436 | 24.5% | 0.6% | 74.9% | 19853.7 | 227.6 |
| window-04 | iou-wrk-868436 | 871239 | 9.7% | 0.0% | 90.3% | 10651.8 | 5.2 |
| window-04 | block-storage-c | 868427 | 1.3% | 0.0% | 98.7% | 42.4 | 0.5 |
| window-05 | block-storage-u | 868436 | 24.4% | 0.7% | 74.9% | 20241.8 | 228.0 |
| window-05 | iou-wrk-868436 | 871581 | 8.0% | 0.0% | 92.0% | 8421.5 | 7.0 |
| window-05 | iou-wrk-868436 | 871454 | 5.5% | 0.0% | 94.5% | 6177.3 | 3.3 |
| window-05 | block-storage-c | 868427 | 1.2% | 0.0% | 98.8% | 40.0 | 0.0 |
| window-06 | block-storage-u | 868436 | 24.2% | 0.7% | 75.2% | 19588.9 | 225.6 |
| window-06 | iou-wrk-868436 | 871767 | 7.4% | 0.0% | 92.6% | 8005.5 | 7.3 |
| window-06 | iou-wrk-868436 | 872112 | 3.5% | 0.0% | 96.5% | 3432.9 | 2.4 |
| window-06 | block-storage-c | 868427 | 1.3% | 0.0% | 98.7% | 40.6 | 0.3 |
| window-07 | block-storage-u | 868436 | 24.7% | 0.7% | 74.7% | 19887.0 | 228.7 |
| window-07 | iou-wrk-868436 | 872454 | 11.3% | 0.0% | 88.7% | 11659.1 | 8.4 |
| window-07 | iou-wrk-868436 | 872575 | 1.9% | 0.0% | 98.0% | 2458.1 | 1.4 |
| window-07 | block-storage-c | 868427 | 1.2% | 0.0% | 98.8% | 43.4 | 0.1 |
| window-08 | block-storage-u | 868436 | 24.0% | 0.6% | 75.4% | 20366.3 | 224.5 |
| window-08 | iou-wrk-868436 | 872454 | 13.6% | 0.0% | 86.4% | 14825.8 | 8.7 |
| window-08 | block-storage-c | 868427 | 1.2% | 0.0% | 98.8% | 40.0 | 0.1 |
| window-09 | block-storage-u | 868436 | 24.4% | 0.6% | 74.9% | 20188.6 | 227.7 |
| window-09 | iou-wrk-868436 | 872454 | 9.0% | 0.0% | 90.9% | 9952.2 | 7.7 |
| window-09 | iou-wrk-868436 | 873195 | 1.6% | 0.0% | 98.4% | 1243.7 | 2.2 |
| window-09 | block-storage-c | 868427 | 1.2% | 0.0% | 98.8% | 39.9 | 0.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 11199.0 | 79.3 | 0.151 | 7291.5 | 0.072 | 59.8% | 2.31 |
| load | dm-12 | 48099.3 | 269.8 | 0.001 | 0.0 | None | 6.9% | 0.08 |
| calibration | ublkb13 | 7851.7 | 46.7 | 0.095 | 5162.4 | 0.081 | 50.0% | 1.18 |
| calibration | dm-12 | 36558.4 | 240.2 | 0.002 | 0.0 | None | 7.6% | 0.08 |
| window-01 | ublkb13 | 7921.9 | 91.2 | 0.291 | 4964.3 | 0.084 | 51.1% | 2.93 |
| window-01 | dm-12 | 33923.3 | 228.9 | 0.002 | 0.0 | None | 6.4% | 0.07 |
| window-02 | ublkb13 | 7932.6 | 91.2 | 0.284 | 4971.4 | 0.082 | 50.2% | 2.85 |
| window-02 | dm-12 | 33230.6 | 230.9 | 0.002 | 0.0 | None | 6.5% | 0.07 |
| window-03 | ublkb13 | 7950.9 | 100.9 | 0.323 | 4930.5 | 0.083 | 50.7% | 3.2 |
| window-03 | dm-12 | 32822.2 | 240.0 | 0.002 | 0.0 | None | 6.9% | 0.07 |
| window-04 | ublkb13 | 7733.8 | 102.4 | 0.34 | 4772.7 | 0.086 | 51.4% | 3.27 |
| window-04 | dm-12 | 33263.6 | 241.7 | 0.002 | 0.0 | None | 7.1% | 0.08 |
| window-05 | ublkb13 | 7915.1 | 94.0 | 0.298 | 4943.6 | 0.083 | 50.3% | 2.98 |
| window-05 | dm-12 | 33060.5 | 232.1 | 0.002 | 0.0 | None | 6.8% | 0.07 |
| window-06 | ublkb13 | 7668.6 | 98.5 | 0.329 | 4749.1 | 0.085 | 50.5% | 3.15 |
| window-06 | dm-12 | 32366.1 | 233.3 | 0.002 | 0.0 | None | 6.9% | 0.08 |
| window-07 | ublkb13 | 7795.5 | 102.2 | 0.331 | 4816.4 | 0.085 | 50.9% | 3.24 |
| window-07 | dm-12 | 32623.6 | 237.7 | 0.002 | 0.0 | None | 7.0% | 0.08 |
| window-08 | ublkb13 | 7916.1 | 87.8 | 0.278 | 4978.8 | 0.082 | 50.1% | 2.8 |
| window-08 | dm-12 | 33508.1 | 228.5 | 0.002 | 0.0 | None | 6.7% | 0.07 |
| window-09 | ublkb13 | 7875.4 | 98.7 | 0.316 | 4890.6 | 0.084 | 50.7% | 3.12 |
| window-09 | dm-12 | 33564.2 | 239.2 | 0.002 | 0.0 | None | 6.9% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |
| window-05 | 0.6% | 0.0% |
| window-06 | 0.7% | 0.0% |
| window-07 | 0.7% | 0.0% |
| window-08 | 0.6% | 0.0% |
| window-09 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
