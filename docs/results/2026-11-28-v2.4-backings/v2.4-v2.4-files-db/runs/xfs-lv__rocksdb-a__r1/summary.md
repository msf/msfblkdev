# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 315.052, 'device_write_bytes': 23912947712, 'backing_write_bytes': 33747259392, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.8-14-g442cdf5-dirty', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.20', '2.02', '2.17'], 'mem_available_kib': 50044724, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['2.56', '2.75', '2.54']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 5602.9 | 180 | 344 | 1.9135 | 508 | 290 | 515 | 1174 |
| window-01 | 993031 | 4708.3 | 18481 | 24008 | 1.299 | 110711 | 314 | 552 | 12173 |
| window-02 | 480671 | 4732.5 | 8618 | 11644 | 1.3512 | 53463 | 314 | 548 | 12757 |
| window-03 | 498960 | 4617.8 | 10059 | 13258 | 1.3181 | 65714 | 317 | 576 | 12322 |
| window-04 | 443750 | 4576.3 | 9624 | 12299 | 1.278 | 64301 | 321 | 563 | 11871 |
| window-05 | 412475 | 4564.2 | 7742 | 10358 | 1.3379 | 48292 | 323 | 575 | 11704 |
| window-06 | 476597 | 4605.3 | 9843 | 12910 | 1.3116 | 64499 | 320 | 568 | 12819 |
| window-07 | 433136 | 4609.5 | 7990 | 10967 | 1.3726 | 49376 | 318 | 605 | 10910 |
| window-08 | 484933 | 4487.7 | 9371 | 12471 | 1.3308 | 59523 | 325 | 640 | 12031 |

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
| load | block-storage-u | 873777 | 26.2% | 0.8% | 73.0% | 26294.7 | 278.8 |
| load | iou-wrk-873777 | 873834 | 14.1% | 0.4% | 85.5% | 15466.0 | 13.7 |
| calibration | block-storage-u | 873777 | 21.5% | 0.6% | 78.0% | 19557.3 | 250.3 |
| calibration | iou-wrk-873777 | 874903 | 15.4% | 0.4% | 84.2% | 14734.5 | 13.7 |
| calibration | iou-wrk-873777 | 873834 | 5.1% | 0.1% | 94.8% | 4612.7 | 3.1 |
| calibration | block-storage-c | 873768 | 1.5% | 0.0% | 98.5% | 38.5 | 0.2 |
| window-01 | block-storage-u | 873777 | 23.6% | 0.6% | 75.8% | 18899.5 | 242.6 |
| window-01 | iou-wrk-873777 | 875355 | 3.8% | 0.1% | 96.1% | 3164.9 | 2.8 |
| window-02 | block-storage-u | 873777 | 23.4% | 0.6% | 76.0% | 18864.5 | 239.3 |
| window-02 | iou-wrk-873777 | 875551 | 20.5% | 0.4% | 79.1% | 17931.2 | 17.0 |
| window-02 | block-storage-c | 873768 | 1.1% | 0.0% | 98.9% | 35.3 | 0.1 |
| window-03 | block-storage-u | 873777 | 23.8% | 0.6% | 75.6% | 18499.4 | 242.6 |
| window-03 | iou-wrk-873777 | 875551 | 10.9% | 0.2% | 88.9% | 8910.0 | 10.4 |
| window-03 | iou-wrk-873777 | 875954 | 7.5% | 0.2% | 92.3% | 6399.3 | 6.8 |
| window-03 | block-storage-c | 873768 | 1.2% | 0.0% | 98.8% | 35.8 | 0.1 |
| window-04 | block-storage-u | 873777 | 23.7% | 0.6% | 75.7% | 18398.3 | 241.3 |
| window-04 | iou-wrk-873777 | 876563 | 20.0% | 0.4% | 79.6% | 16885.1 | 14.2 |
| window-04 | iou-wrk-873777 | 875954 | 1.3% | 0.0% | 98.7% | 742.6 | 0.6 |
| window-04 | block-storage-c | 873768 | 1.1% | 0.0% | 98.9% | 37.6 | 0.2 |
| window-05 | block-storage-u | 873777 | 22.9% | 0.6% | 76.5% | 18463.3 | 245.2 |
| window-05 | iou-wrk-873777 | 876563 | 21.6% | 0.4% | 78.0% | 17786.4 | 16.4 |
| window-05 | block-storage-c | 873768 | 1.2% | 0.0% | 98.8% | 36.2 | 0.1 |
| window-06 | block-storage-u | 873777 | 23.3% | 0.6% | 76.1% | 18416.3 | 241.9 |
| window-06 | iou-wrk-873777 | 875954 | 13.5% | 0.3% | 86.3% | 11116.6 | 12.7 |
| window-06 | block-storage-c | 873768 | 1.1% | 0.0% | 98.9% | 36.7 | 0.1 |
| window-07 | block-storage-u | 873777 | 23.0% | 0.6% | 76.4% | 18515.3 | 244.8 |
| window-07 | iou-wrk-873777 | 875954 | 15.3% | 0.3% | 84.4% | 13057.2 | 10.6 |
| window-07 | iou-wrk-873777 | 878482 | 6.4% | 0.1% | 93.5% | 4828.0 | 6.3 |
| window-07 | block-storage-c | 873768 | 1.2% | 0.0% | 98.8% | 35.5 | 0.3 |
| window-08 | block-storage-u | 873777 | 23.4% | 0.6% | 76.0% | 17990.0 | 240.6 |
| window-08 | iou-wrk-873777 | 875954 | 9.2% | 0.2% | 90.6% | 7339.4 | 7.7 |
| window-08 | block-storage-c | 873768 | 1.1% | 0.0% | 98.9% | 36.0 | 0.1 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 10033.7 | 71.0 | 0.166 | 6532.9 | 0.086 | 65.3% | 2.33 |
| load | dm-11 | 13082.4 | 131.9 | 0.003 | 0.0 | None | 4.5% | 0.05 |
| calibration | ublkb13 | 7283.1 | 43.3 | 0.102 | 4787.9 | 0.097 | 51.0% | 1.22 |
| calibration | dm-11 | 9784.3 | 119.4 | 0.003 | 0.0 | None | 3.9% | 0.04 |
| window-01 | ublkb13 | 7328.2 | 85.2 | 0.323 | 4587.4 | 0.1 | 55.3% | 3.05 |
| window-01 | dm-11 | 9587.9 | 143.7 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| window-02 | ublkb13 | 7318.5 | 82.4 | 0.317 | 4596.2 | 0.099 | 54.9% | 3.0 |
| window-02 | dm-11 | 9518.6 | 144.4 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| window-03 | ublkb13 | 7218.3 | 90.4 | 0.349 | 4483.0 | 0.102 | 55.9% | 3.23 |
| window-03 | dm-11 | 9421.4 | 150.8 | 0.004 | 0.0 | None | 5.0% | 0.05 |
| window-04 | ublkb13 | 7192.3 | 96.4 | 0.354 | 4431.9 | 0.104 | 56.5% | 3.29 |
| window-04 | dm-11 | 9412.7 | 156.6 | 0.004 | 0.0 | None | 5.1% | 0.05 |
| window-05 | ublkb13 | 7094.1 | 83.2 | 0.319 | 4436.8 | 0.105 | 56.2% | 2.97 |
| window-05 | dm-11 | 9389.6 | 145.9 | 0.004 | 0.0 | None | 4.8% | 0.05 |
| window-06 | ublkb13 | 7212.7 | 92.4 | 0.355 | 4468.4 | 0.103 | 55.9% | 3.28 |
| window-06 | dm-11 | 9414.2 | 154.6 | 0.004 | 0.0 | None | 4.9% | 0.05 |
| window-07 | ublkb13 | 7132.4 | 82.6 | 0.301 | 4467.1 | 0.104 | 55.7% | 2.84 |
| window-07 | dm-11 | 9399.1 | 149.2 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| window-08 | ublkb13 | 7010.9 | 84.4 | 0.322 | 4373.0 | 0.104 | 55.5% | 2.96 |
| window-08 | dm-11 | 9052.2 | 144.9 | 0.004 | 0.0 | None | 4.9% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.6% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.8% | 0.0% |
| window-05 | 0.7% | 0.0% |
| window-06 | 0.7% | 0.0% |
| window-07 | 0.7% | 0.0% |
| window-08 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
