# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 201.803, 'device_write_bytes': 23912476672, 'backing_write_bytes': 34008182784, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.89', '1.50', '1.52'], 'mem_available_kib': 50505228, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.48', '1.73', '1.72']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8806.5 | 180 | 433 | 2.4036 | 508 | 173 | 277 | 813 |
| window-01 | 1023068 | 7637.0 | 14595 | 20192 | 1.3835 | 79683 | 184 | 277 | 6795 |
| window-02 | 646003 | 7485.4 | 10147 | 14363 | 1.4155 | 60523 | 186 | 286 | 8106 |
| window-03 | 586715 | 7501.8 | 8814 | 12641 | 1.4342 | 51540 | 186 | 286 | 7398 |
| window-04 | 613458 | 7504.5 | 9999 | 13884 | 1.3885 | 61267 | 185 | 287 | 9241 |
| window-05 | 565385 | 7417.7 | 9795 | 13516 | 1.3798 | 59472 | 186 | 292 | 9262 |
| window-06 | 531910 | 7492.6 | 8675 | 12187 | 1.4049 | 55634 | 185 | 288 | 8223 |
| window-07 | 565060 | 7549.0 | 8828 | 12514 | 1.4176 | 51792 | 185 | 283 | 8077 |
| window-08 | 589885 | 7514.7 | 9553 | 13265 | 1.3885 | 58025 | 184 | 284 | 8606 |
| window-09 | 569022 | 7464.5 | 9434 | 13245 | 1.4039 | 57203 | 186 | 287 | 8583 |
| window-10 | 555840 | 7591.0 | 8859 | 12483 | 1.4091 | 54487 | 183 | 280 | 8275 |
| window-11 | 578221 | 7499.3 | 8862 | 12840 | 1.4488 | 52607 | 186 | 286 | 7853 |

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
| load | block-storage-u | 746260 | 37.6% | 1.1% | 61.3% | 30623.0 | 176.9 |
| load | iou-wrk-746260 | 746271 | 5.2% | 0.0% | 94.8% | 10166.4 | 4.6 |
| load | block-storage-c | 746252 | 1.0% | 0.0% | 99.0% | 35.1 | 0.6 |
| calibration | block-storage-u | 746260 | 29.3% | 0.7% | 70.0% | 21284.3 | 142.7 |
| calibration | iou-wrk-746260 | 746271 | 5.0% | 0.0% | 95.0% | 7034.6 | 1.1 |
| calibration | block-storage-c | 746252 | 2.8% | 0.0% | 97.1% | 241.5 | 0.7 |
| calibration | iou-wrk-746252 | 746634 | 2.0% | 0.3% | 97.7% | 117.4 | 13.3 |
| window-01 | block-storage-u | 746260 | 31.7% | 0.8% | 67.4% | 22287.1 | 168.2 |
| window-01 | block-storage-c | 746252 | 1.1% | 0.0% | 99.0% | 62.9 | 0.7 |
| window-02 | block-storage-u | 746260 | 32.0% | 0.8% | 67.2% | 21830.2 | 166.5 |
| window-02 | iou-wrk-746260 | 747168 | 5.2% | 0.0% | 94.8% | 7241.9 | 4.3 |
| window-02 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 85.7 | 1.1 |
| window-03 | block-storage-u | 746260 | 31.8% | 0.8% | 67.4% | 21858.3 | 166.2 |
| window-03 | iou-wrk-746260 | 747168 | 5.1% | 0.0% | 94.9% | 7243.0 | 3.9 |
| window-03 | block-storage-c | 746252 | 1.4% | 0.0% | 98.6% | 89.5 | 0.9 |
| window-04 | block-storage-u | 746260 | 32.0% | 0.8% | 67.2% | 21802.9 | 168.0 |
| window-04 | iou-wrk-746260 | 747168 | 5.2% | 0.0% | 94.8% | 7228.2 | 4.9 |
| window-04 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 91.0 | 0.7 |
| window-05 | block-storage-u | 746260 | 32.3% | 0.8% | 66.9% | 21680.2 | 165.4 |
| window-05 | iou-wrk-746260 | 747849 | 4.7% | 0.0% | 95.3% | 6597.5 | 3.6 |
| window-05 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 93.4 | 0.8 |
| window-06 | block-storage-u | 746260 | 32.2% | 0.8% | 67.0% | 21844.0 | 166.2 |
| window-06 | iou-wrk-746260 | 747849 | 5.2% | 0.0% | 94.8% | 7242.6 | 3.4 |
| window-06 | block-storage-c | 746252 | 1.4% | 0.0% | 98.6% | 98.9 | 0.8 |
| window-07 | block-storage-u | 746260 | 32.1% | 0.8% | 67.1% | 21986.8 | 168.2 |
| window-07 | iou-wrk-746260 | 747849 | 5.2% | 0.0% | 94.8% | 7295.6 | 3.7 |
| window-07 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 82.9 | 0.7 |
| window-08 | block-storage-u | 746260 | 32.2% | 0.8% | 67.0% | 21974.1 | 168.2 |
| window-08 | iou-wrk-746260 | 747849 | 5.1% | 0.0% | 94.9% | 7281.6 | 4.1 |
| window-08 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 87.0 | 0.9 |
| window-09 | block-storage-u | 746260 | 32.3% | 0.8% | 66.9% | 21808.6 | 166.2 |
| window-09 | iou-wrk-746260 | 749675 | 4.0% | 0.0% | 96.0% | 5140.4 | 3.7 |
| window-09 | block-storage-c | 746252 | 1.4% | 0.0% | 98.6% | 96.3 | 0.8 |
| window-10 | block-storage-u | 746260 | 32.1% | 0.8% | 67.0% | 22121.4 | 167.6 |
| window-10 | iou-wrk-746260 | 749675 | 5.2% | 0.0% | 94.8% | 7334.0 | 4.7 |
| window-10 | block-storage-c | 746252 | 1.3% | 0.0% | 98.7% | 91.1 | 0.9 |
| window-11 | block-storage-u | 746260 | 31.7% | 0.8% | 67.5% | 21841.6 | 163.8 |
| window-11 | iou-wrk-746260 | 749675 | 5.1% | 0.0% | 94.9% | 7235.7 | 5.3 |
| window-11 | block-storage-c | 746252 | 1.4% | 0.0% | 98.6% | 101.1 | 1.0 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 15530.1 | 109.9 | 0.104 | 10111.3 | 0.037 | 49.8% | 2.08 |
| load | dm-10 | 10630.7 | 156.3 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| calibration | ublkb13 | 10617.1 | 63.1 | 0.054 | 6980.6 | 0.04 | 37.4% | 0.86 |
| calibration | dm-10 | 7367.2 | 151.8 | 0.005 | 0.0 | None | 5.1% | 0.06 |
| window-01 | ublkb13 | 11450.9 | 104.3 | 0.152 | 7326.9 | 0.042 | 41.5% | 2.17 |
| window-01 | dm-10 | 8032.7 | 144.4 | 0.004 | 0.0 | None | 4.0% | 0.04 |
| window-02 | ublkb13 | 11287.6 | 112.7 | 0.173 | 7168.1 | 0.042 | 41.4% | 2.39 |
| window-02 | dm-10 | 8007.2 | 159.5 | 0.005 | 0.0 | None | 4.4% | 0.05 |
| window-03 | ublkb13 | 11255.6 | 107.8 | 0.162 | 7172.9 | 0.042 | 41.1% | 2.25 |
| window-03 | dm-10 | 7962.1 | 154.6 | 0.005 | 0.0 | None | 4.4% | 0.05 |
| window-04 | ublkb13 | 11298.3 | 117.0 | 0.184 | 7152.0 | 0.042 | 41.4% | 2.52 |
| window-04 | dm-10 | 8039.0 | 162.4 | 0.004 | 0.0 | None | 4.5% | 0.05 |
| window-05 | ublkb13 | 11281.3 | 123.0 | 0.193 | 7106.6 | 0.043 | 41.7% | 2.63 |
| window-05 | dm-10 | 8037.4 | 169.8 | 0.005 | 0.0 | None | 4.6% | 0.05 |
| window-06 | ublkb13 | 11317.5 | 117.0 | 0.18 | 7165.1 | 0.042 | 41.8% | 2.49 |
| window-06 | dm-10 | 8090.1 | 164.3 | 0.005 | 0.0 | None | 4.6% | 0.05 |
| window-07 | ublkb13 | 11367.8 | 113.0 | 0.175 | 7221.9 | 0.042 | 41.4% | 2.42 |
| window-07 | dm-10 | 8053.5 | 160.2 | 0.005 | 0.0 | None | 4.5% | 0.05 |
| window-08 | ublkb13 | 11375.0 | 116.6 | 0.177 | 7206.4 | 0.042 | 41.7% | 2.47 |
| window-08 | dm-10 | 8083.0 | 162.0 | 0.005 | 0.0 | None | 4.5% | 0.05 |
| window-09 | ublkb13 | 11314.2 | 118.6 | 0.187 | 7153.5 | 0.043 | 42.0% | 2.56 |
| window-09 | dm-10 | 8053.0 | 166.6 | 0.005 | 0.0 | None | 4.6% | 0.05 |
| window-10 | ublkb13 | 11443.0 | 115.8 | 0.174 | 7258.5 | 0.042 | 41.5% | 2.44 |
| window-10 | dm-10 | 8140.0 | 163.1 | 0.004 | 0.0 | None | 4.4% | 0.05 |
| window-11 | ublkb13 | 11256.8 | 109.8 | 0.164 | 7162.4 | 0.042 | 40.9% | 2.28 |
| window-11 | dm-10 | 7980.9 | 159.1 | 0.004 | 0.0 | None | 4.5% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.8% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.8% | 0.0% |
| window-04 | 0.8% | 0.0% |
| window-05 | 0.8% | 0.0% |
| window-06 | 0.8% | 0.0% |
| window-07 | 0.8% | 0.0% |
| window-08 | 0.8% | 0.0% |
| window-09 | 0.8% | 0.0% |
| window-10 | 0.8% | 0.0% |
| window-11 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
