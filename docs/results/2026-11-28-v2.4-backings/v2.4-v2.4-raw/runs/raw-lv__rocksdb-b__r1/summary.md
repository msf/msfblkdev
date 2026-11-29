# ycsb-rocksdb b on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 201.83, 'device_write_bytes': 23912460288, 'backing_write_bytes': 34081394688, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.70', '1.39', '1.61'], 'mem_available_kib': 50694096, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.22', '1.38', '1.51']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 43867.5 | 75 | 134 | 1.7813 | 508 | 172 | 479 | 1329 |
| window-01 | 2437793 | 30795.2 | 3081 | 5526 | 1.7933 | 13503 | 186 | 678 | 5022 |
| window-02 | 7290935 | 25543.4 | 15013 | 25408 | 1.6923 | 96745 | 206 | 807 | 9793 |
| window-03 | 4475384 | 26221.9 | 7863 | 13785 | 1.7531 | 47053 | 202 | 787 | 9146 |
| window-04 | 5245109 | 25426.6 | 10009 | 17102 | 1.7086 | 63042 | 208 | 805 | 9518 |
| window-05 | 4829094 | 26046.5 | 10057 | 16568 | 1.6474 | 66288 | 202 | 805 | 10014 |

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
| load | block-storage-u | 776872 | 37.5% | 1.1% | 61.5% | 30616.7 | 179.1 |
| load | iou-wrk-776872 | 777346 | 1.7% | 0.0% | 98.3% | 3275.3 | 1.3 |
| load | block-storage-c | 776864 | 1.0% | 0.0% | 99.0% | 34.9 | 0.7 |
| calibration | block-storage-u | 776872 | 13.3% | 0.3% | 86.4% | 6572.6 | 90.3 |
| calibration | block-storage-c | 776864 | 3.3% | 0.0% | 96.6% | 252.7 | 1.0 |
| calibration | iou-wrk-776872 | 777346 | 3.0% | 0.0% | 97.0% | 2104.0 | 1.0 |
| calibration | iou-wrk-776864 | 777164 | 2.1% | 0.4% | 97.5% | 122.3 | 6.0 |
| window-01 | block-storage-u | 776872 | 12.1% | 0.3% | 87.5% | 8403.3 | 69.0 |
| window-01 | iou-wrk-776872 | 777346 | 2.0% | 0.0% | 98.0% | 2674.5 | 1.5 |
| window-02 | block-storage-u | 776872 | 12.0% | 0.3% | 87.7% | 7285.6 | 67.1 |
| window-02 | iou-wrk-776872 | 777346 | 2.2% | 0.0% | 97.8% | 2297.8 | 1.3 |
| window-02 | block-storage-c | 776864 | 1.1% | 0.0% | 98.9% | 99.4 | 0.2 |
| window-03 | block-storage-u | 776872 | 11.8% | 0.3% | 88.0% | 7405.2 | 66.6 |
| window-03 | iou-wrk-776872 | 777346 | 2.0% | 0.0% | 98.0% | 2337.3 | 1.7 |
| window-03 | block-storage-c | 776864 | 1.1% | 0.0% | 98.9% | 89.8 | 0.3 |
| window-04 | block-storage-u | 776872 | 11.7% | 0.3% | 88.0% | 7248.2 | 66.8 |
| window-04 | block-storage-c | 776864 | 1.1% | 0.0% | 98.9% | 91.6 | 0.2 |
| window-05 | block-storage-u | 776872 | 12.2% | 0.3% | 87.5% | 7366.1 | 68.0 |
| window-05 | iou-wrk-776872 | 780236 | 2.1% | 0.0% | 97.9% | 2326.1 | 1.6 |
| window-05 | block-storage-c | 776864 | 1.1% | 0.0% | 98.9% | 100.5 | 0.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 15525.4 | 109.9 | 0.105 | 10108.4 | 0.037 | 49.7% | 2.09 |
| load | dm-10 | 10628.3 | 156.6 | 0.004 | 0.0 | None | 4.8% | 0.05 |
| calibration | ublkb13 | 3535.0 | 75.8 | 0.212 | 2027.8 | 0.042 | 16.2% | 0.87 |
| calibration | dm-10 | 2813.0 | 135.1 | 0.01 | 0.0 | None | 4.2% | 0.05 |
| window-01 | ublkb13 | 4106.8 | 33.5 | 0.134 | 2649.5 | 0.044 | 15.3% | 0.7 |
| window-01 | dm-10 | 2878.8 | 60.0 | 0.005 | 0.0 | None | 1.9% | 0.02 |
| window-02 | ublkb13 | 3639.3 | 46.3 | 0.243 | 2255.8 | 0.047 | 15.0% | 1.05 |
| window-02 | dm-10 | 2674.1 | 78.4 | 0.006 | 0.0 | None | 2.4% | 0.03 |
| window-03 | ublkb13 | 3659.6 | 40.5 | 0.204 | 2302.3 | 0.046 | 14.8% | 0.9 |
| window-03 | dm-10 | 2647.7 | 70.9 | 0.006 | 0.0 | None | 2.2% | 0.03 |
| window-04 | ublkb13 | 3597.7 | 42.8 | 0.222 | 2246.8 | 0.046 | 14.7% | 0.96 |
| window-04 | dm-10 | 2626.6 | 73.1 | 0.006 | 0.0 | None | 2.3% | 0.03 |
| window-05 | ublkb13 | 3690.5 | 47.7 | 0.25 | 2283.6 | 0.046 | 15.2% | 1.09 |
| window-05 | dm-10 | 2716.4 | 78.6 | 0.007 | 0.0 | None | 2.5% | 0.03 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.9% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.4% | 0.0% |
| window-03 | 0.4% | 0.0% |
| window-04 | 0.4% | 0.0% |
| window-05 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
