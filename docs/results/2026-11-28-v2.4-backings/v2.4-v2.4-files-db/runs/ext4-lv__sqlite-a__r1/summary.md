# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 107.716, 'device_write_bytes': 13931974656, 'backing_write_bytes': 22660284416, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.8-14-g442cdf5-dirty', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.70', '2.52', '2.47'], 'mem_available_kib': 48886776, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.79', '1.94', '2.07']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 7212.3 | 129 | 294 | 2.2678 | 37 | 155 | 401 | 10992 |
| window-01 | 1375976 | 7327.3 | 8757 | 26800 | 3.0602 | 66 | 145 | 491 | 11554 |
| window-02 | 1401592 | 7287.9 | 8901 | 27976 | 3.1429 | 0 | 145 | 546 | 11834 |
| window-03 | 1404678 | 7153.3 | 8936 | 28750 | 3.2172 | 33 | 147 | 589 | 12141 |
| window-04 | 1402249 | 7116.4 | 8914 | 29277 | 3.2844 | 33 | 147 | 596 | 12243 |
| window-05 | 1403341 | 7055.5 | 8950 | 29791 | 3.3283 | 67 | 148 | 607 | 12296 |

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
| load | block-storage-u | 880211 | 10.2% | 0.1% | 89.8% | 2305.0 | 22.9 |
| load | iou-wrk-880211 | 880475 | 5.0% | 0.0% | 95.0% | 943.2 | 1.7 |
| load | block-storage-c | 880202 | 3.7% | 0.0% | 96.3% | 153.0 | 0.2 |
| calibration | block-storage-u | 880211 | 22.5% | 0.3% | 77.2% | 18289.3 | 148.2 |
| calibration | iou-wrk-880211 | 880475 | 7.0% | 0.0% | 92.9% | 8565.4 | 3.3 |
| calibration | iou-wrk-880211 | 880698 | 5.2% | 0.0% | 94.8% | 4971.5 | 5.0 |
| calibration | block-storage-c | 880202 | 2.0% | 0.0% | 98.0% | 56.8 | 0.0 |
| window-01 | block-storage-u | 880211 | 23.3% | 0.3% | 76.4% | 18381.6 | 162.3 |
| window-01 | block-storage-c | 880202 | 3.9% | 0.0% | 96.1% | 124.2 | 0.3 |
| window-01 | iou-wrk-880211 | 881341 | 3.0% | 0.0% | 97.0% | 2459.0 | 1.5 |
| window-02 | block-storage-u | 880211 | 23.4% | 0.3% | 76.3% | 18266.4 | 166.7 |
| window-02 | block-storage-c | 880202 | 4.1% | 0.0% | 95.9% | 128.3 | 0.5 |
| window-02 | iou-wrk-880211 | 881812 | 1.6% | 0.0% | 98.4% | 1235.4 | 0.8 |
| window-03 | block-storage-u | 880211 | 23.7% | 0.3% | 76.0% | 18032.0 | 166.9 |
| window-03 | iou-wrk-880211 | 882266 | 4.3% | 0.0% | 95.6% | 3860.9 | 2.2 |
| window-03 | block-storage-c | 880202 | 4.2% | 0.0% | 95.8% | 127.9 | 0.5 |
| window-04 | block-storage-u | 880211 | 23.8% | 0.3% | 75.9% | 17959.1 | 167.9 |
| window-04 | block-storage-c | 880202 | 4.3% | 0.0% | 95.7% | 131.2 | 0.5 |
| window-04 | iou-wrk-880211 | 882781 | 2.8% | 0.0% | 97.2% | 2311.7 | 1.1 |
| window-05 | block-storage-u | 880211 | 23.9% | 0.3% | 75.8% | 17891.7 | 167.6 |
| window-05 | iou-wrk-880211 | 883234 | 5.2% | 0.0% | 94.8% | 4587.5 | 2.6 |
| window-05 | block-storage-c | 880202 | 4.3% | 0.0% | 95.7% | 131.9 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1471.8 | 123.1 | 0.81 | 365.0 | 0.243 | 17.2% | 1.28 |
| load | dm-12 | 3001.8 | 208.9 | 0.017 | 0.0 | None | 8.2% | 0.09 |
| calibration | ublkb13 | 10267.0 | 43.1 | 0.1 | 4414.5 | 0.089 | 42.6% | 1.42 |
| calibration | dm-12 | 31233.7 | 201.4 | 0.001 | 0.0 | None | 5.4% | 0.06 |
| window-01 | ublkb13 | 10584.2 | 44.8 | 0.09 | 4421.9 | 0.091 | 45.2% | 1.35 |
| window-01 | dm-12 | 31470.4 | 241.3 | 0.002 | 0.0 | None | 7.9% | 0.09 |
| window-02 | ublkb13 | 10505.7 | 44.5 | 0.113 | 4389.2 | 0.091 | 46.3% | 1.59 |
| window-02 | dm-12 | 31291.0 | 243.3 | 0.002 | 0.0 | None | 8.4% | 0.09 |
| window-03 | ublkb13 | 10323.7 | 43.7 | 0.111 | 4326.0 | 0.093 | 46.3% | 1.55 |
| window-03 | dm-12 | 30872.9 | 242.9 | 0.002 | 0.0 | None | 8.7% | 0.09 |
| window-04 | ublkb13 | 10263.2 | 43.5 | 0.115 | 4303.3 | 0.093 | 46.3% | 1.58 |
| window-04 | dm-12 | 30747.0 | 244.5 | 0.002 | 0.0 | None | 8.8% | 0.1 |
| window-05 | ublkb13 | 10207.3 | 43.3 | 0.118 | 4285.1 | 0.094 | 46.8% | 1.61 |
| window-05 | dm-12 | 30627.8 | 245.3 | 0.002 | 0.0 | None | 9.0% | 0.1 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |
| window-05 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
