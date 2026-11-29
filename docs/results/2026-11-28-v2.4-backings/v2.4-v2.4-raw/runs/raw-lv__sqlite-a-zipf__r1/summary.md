# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.319, 'device_write_bytes': 13931610112, 'backing_write_bytes': 22539948032, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.08', '1.86', '1.84'], 'mem_available_kib': 50701516, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.53', '1.61', '1.69']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9934.5 | 121 | 258 | 2.137 | 37 | 93 | 369 | 6631 |
| window-01 | 1520900 | 9902.9 | 9041 | 22030 | 2.4365 | 33 | 92 | 519 | 8086 |
| window-02 | 1550175 | 9818.6 | 9192 | 26313 | 2.8626 | 33 | 93 | 531 | 8597 |
| window-03 | 1554221 | 9837.6 | 9228 | 25399 | 2.7522 | 34 | 92 | 526 | 8639 |
| window-04 | 1552089 | 9826.3 | 9207 | 25327 | 2.7506 | 33 | 92 | 526 | 8568 |
| window-05 | 1553455 | 9729.8 | 9239 | 26681 | 2.8879 | 68 | 93 | 533 | 8650 |
| window-06 | 1549582 | 9725.7 | 9210 | 26402 | 2.8667 | 0 | 93 | 528 | 8844 |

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
| load | block-storage-u | 769302 | 12.6% | 0.1% | 87.3% | 1883.0 | 18.1 |
| load | iou-wrk-769302 | 769313 | 3.1% | 0.0% | 96.8% | 496.4 | 2.3 |
| load | iou-wrk-769294 | 769414 | 2.4% | 0.2% | 97.4% | 132.6 | 3.3 |
| load | block-storage-c | 769294 | 1.9% | 0.0% | 98.0% | 272.2 | 0.2 |
| calibration | block-storage-u | 769302 | 26.4% | 0.3% | 73.3% | 17232.5 | 103.3 |
| calibration | iou-wrk-769302 | 769313 | 3.4% | 0.0% | 96.7% | 5643.8 | 0.4 |
| calibration | iou-wrk-769294 | 769414 | 1.4% | 0.1% | 98.5% | 67.0 | 4.0 |
| calibration | block-storage-c | 769294 | 1.3% | 0.1% | 98.7% | 137.5 | 0.0 |
| window-01 | block-storage-u | 769302 | 28.1% | 0.3% | 71.6% | 17264.7 | 102.6 |
| window-01 | iou-wrk-769302 | 769313 | 3.7% | 0.0% | 96.3% | 5658.1 | 1.7 |
| window-01 | block-storage-c | 769294 | 2.1% | 0.0% | 97.9% | 213.0 | 0.4 |
| window-01 | iou-wrk-769294 | 769414 | 2.0% | 0.1% | 97.9% | 103.3 | 8.6 |
| window-02 | block-storage-u | 769302 | 29.5% | 0.3% | 70.2% | 17082.4 | 108.8 |
| window-02 | iou-wrk-769302 | 769313 | 3.6% | 0.0% | 96.4% | 5600.6 | 1.8 |
| window-02 | block-storage-c | 769294 | 2.7% | 0.0% | 97.3% | 266.1 | 0.7 |
| window-02 | iou-wrk-769294 | 769414 | 2.7% | 0.2% | 97.1% | 129.1 | 13.7 |
| window-03 | block-storage-u | 769302 | 29.4% | 0.3% | 70.3% | 17132.6 | 106.4 |
| window-03 | iou-wrk-769302 | 769313 | 3.5% | 0.0% | 96.4% | 5613.2 | 2.0 |
| window-03 | block-storage-c | 769294 | 2.6% | 0.0% | 97.4% | 257.8 | 0.5 |
| window-03 | iou-wrk-769294 | 769414 | 2.6% | 0.2% | 97.3% | 125.1 | 12.1 |
| window-04 | block-storage-u | 769302 | 29.3% | 0.3% | 70.3% | 17096.1 | 109.6 |
| window-04 | iou-wrk-769302 | 770687 | 3.4% | 0.0% | 96.6% | 5603.7 | 1.9 |
| window-04 | iou-wrk-769294 | 769414 | 2.5% | 0.2% | 97.3% | 122.6 | 14.7 |
| window-04 | block-storage-c | 769294 | 2.5% | 0.0% | 97.5% | 252.3 | 0.6 |
| window-05 | block-storage-u | 769302 | 29.7% | 0.3% | 70.0% | 16992.9 | 108.5 |
| window-05 | iou-wrk-769302 | 770687 | 3.3% | 0.0% | 96.7% | 5571.2 | 1.9 |
| window-05 | iou-wrk-769294 | 769414 | 2.7% | 0.2% | 97.1% | 128.6 | 14.4 |
| window-05 | block-storage-c | 769294 | 2.6% | 0.0% | 97.4% | 264.9 | 0.6 |
| window-06 | block-storage-u | 769302 | 29.9% | 0.3% | 69.8% | 16968.6 | 110.5 |
| window-06 | iou-wrk-769302 | 770687 | 3.4% | 0.0% | 96.6% | 5564.1 | 2.2 |
| window-06 | iou-wrk-769294 | 769414 | 2.7% | 0.2% | 97.1% | 127.2 | 16.2 |
| window-06 | block-storage-c | 769294 | 2.6% | 0.0% | 97.3% | 262.1 | 0.8 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1547.8 | 129.6 | 0.678 | 383.4 | 0.143 | 13.2% | 1.11 |
| load | dm-10 | 787.1 | 209.7 | 0.055 | 0.0 | None | 6.4% | 0.07 |
| calibration | ublkb13 | 13019.9 | 53.8 | 0.063 | 5613.2 | 0.044 | 31.4% | 1.07 |
| calibration | dm-10 | 5891.3 | 113.4 | 0.004 | 0.0 | None | 3.4% | 0.04 |
| window-01 | ublkb13 | 13405.6 | 55.9 | 0.052 | 5620.5 | 0.046 | 33.2% | 0.96 |
| window-01 | dm-10 | 5958.9 | 136.1 | 0.005 | 0.0 | None | 4.7% | 0.05 |
| window-02 | ublkb13 | 13260.1 | 55.3 | 0.054 | 5562.9 | 0.047 | 34.0% | 0.98 |
| window-02 | dm-10 | 5968.1 | 158.2 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-03 | ublkb13 | 13296.4 | 55.4 | 0.055 | 5577.8 | 0.047 | 33.8% | 0.99 |
| window-03 | dm-10 | 5976.7 | 152.6 | 0.007 | 0.0 | None | 5.6% | 0.07 |
| window-04 | ublkb13 | 13278.2 | 55.3 | 0.056 | 5567.6 | 0.047 | 33.6% | 1.0 |
| window-04 | dm-10 | 5975.7 | 152.2 | 0.006 | 0.0 | None | 5.5% | 0.07 |
| window-05 | ublkb13 | 13175.9 | 55.0 | 0.059 | 5533.7 | 0.047 | 33.8% | 1.04 |
| window-05 | dm-10 | 5968.5 | 158.7 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-06 | ublkb13 | 13164.9 | 54.9 | 0.059 | 5528.0 | 0.048 | 34.1% | 1.05 |
| window-06 | dm-10 | 5962.4 | 157.3 | 0.007 | 0.0 | None | 5.9% | 0.07 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |
| window-03 | 0.6% | 0.0% |
| window-04 | 0.6% | 0.0% |
| window-05 | 0.7% | 0.0% |
| window-06 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
