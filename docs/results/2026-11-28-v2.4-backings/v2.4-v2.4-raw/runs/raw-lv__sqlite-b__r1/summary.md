# ycsb-sqlite b on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.521, 'device_write_bytes': 13931548672, 'backing_write_bytes': 22542819328, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.81', '1.52', '1.76'], 'mem_available_kib': 50593484, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.43', '1.33', '1.35']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 24804.6 | 15 | 52 | 3.3534 | 37 | 184 | 554 | 6920 |
| window-01 | 11717388 | 24223.1 | 8409 | 36408 | 4.3294 | 66 | 197 | 903 | 8579 |
| window-02 | 12840977 | 24261.9 | 9216 | 40686 | 4.4146 | 34 | 197 | 899 | 8672 |
| window-03 | 12840591 | 24202.4 | 9204 | 43017 | 4.6734 | 34 | 197 | 920 | 8684 |
| window-04 | 12856318 | 24452.2 | 9206 | 41612 | 4.5198 | 34 | 196 | 901 | 8738 |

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
| load | block-storage-u | 758273 | 12.5% | 0.1% | 87.4% | 1878.5 | 16.4 |
| load | iou-wrk-758273 | 758284 | 3.2% | 0.0% | 96.8% | 495.0 | 2.5 |
| load | iou-wrk-758265 | 758385 | 2.4% | 0.1% | 97.6% | 132.6 | 1.2 |
| load | block-storage-c | 758265 | 2.0% | 0.0% | 98.0% | 272.1 | 0.1 |
| calibration | block-storage-u | 758273 | 9.2% | 0.3% | 90.5% | 6228.2 | 74.4 |
| calibration | iou-wrk-758273 | 758284 | 1.2% | 0.0% | 98.8% | 1939.0 | 0.0 |
| window-01 | block-storage-u | 758273 | 10.0% | 0.2% | 89.8% | 5913.6 | 53.8 |
| window-01 | iou-wrk-758273 | 758284 | 1.5% | 0.0% | 98.5% | 1824.6 | 1.1 |
| window-01 | block-storage-c | 758265 | 1.1% | 0.0% | 98.9% | 111.9 | 0.2 |
| window-02 | block-storage-u | 758273 | 10.2% | 0.2% | 89.5% | 5907.6 | 55.6 |
| window-02 | iou-wrk-758273 | 758284 | 1.4% | 0.0% | 98.6% | 1819.9 | 0.9 |
| window-02 | block-storage-c | 758265 | 1.1% | 0.0% | 98.8% | 117.6 | 0.3 |
| window-02 | iou-wrk-758265 | 758385 | 1.1% | 0.2% | 98.7% | 57.1 | 9.2 |
| window-03 | block-storage-u | 758273 | 10.4% | 0.2% | 89.4% | 5897.8 | 54.9 |
| window-03 | iou-wrk-758273 | 758284 | 1.4% | 0.0% | 98.6% | 1816.0 | 1.0 |
| window-03 | block-storage-c | 758265 | 1.2% | 0.0% | 98.7% | 129.7 | 0.2 |
| window-03 | iou-wrk-758265 | 758385 | 1.2% | 0.2% | 98.6% | 63.1 | 9.8 |
| window-04 | block-storage-u | 758273 | 10.5% | 0.2% | 89.3% | 5927.3 | 54.9 |
| window-04 | iou-wrk-758273 | 758284 | 1.5% | 0.0% | 98.6% | 1826.9 | 1.0 |
| window-04 | block-storage-c | 758265 | 1.2% | 0.0% | 98.8% | 121.9 | 0.3 |
| window-04 | iou-wrk-758265 | 758385 | 1.1% | 0.2% | 98.7% | 59.2 | 10.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1542.6 | 129.3 | 0.675 | 382.5 | 0.143 | 12.9% | 1.1 |
| load | dm-10 | 784.0 | 209.3 | 0.058 | 0.0 | None | 6.6% | 0.07 |
| calibration | ublkb13 | 3836.1 | 15.0 | 0.046 | 1924.7 | 0.044 | 11.1% | 0.27 |
| calibration | dm-10 | 2117.4 | 50.3 | 0.004 | 0.0 | None | 0.9% | 0.01 |
| window-01 | ublkb13 | 3236.8 | 15.4 | 0.064 | 1797.3 | 0.047 | 11.2% | 0.29 |
| window-01 | dm-10 | 1991.2 | 66.8 | 0.007 | 0.0 | None | 2.1% | 0.02 |
| window-02 | ublkb13 | 3240.3 | 15.4 | 0.066 | 1797.5 | 0.047 | 11.3% | 0.3 |
| window-02 | dm-10 | 1995.6 | 68.2 | 0.007 | 0.0 | None | 2.2% | 0.03 |
| window-03 | ublkb13 | 3229.3 | 15.4 | 0.064 | 1793.3 | 0.047 | 11.4% | 0.29 |
| window-03 | dm-10 | 2004.7 | 72.0 | 0.007 | 0.0 | None | 2.3% | 0.03 |
| window-04 | ublkb13 | 3260.2 | 15.5 | 0.067 | 1804.3 | 0.048 | 11.6% | 0.31 |
| window-04 | dm-10 | 2018.5 | 70.2 | 0.008 | 0.0 | None | 2.3% | 0.03 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 1.2% | 0.0% |
| window-01 | 1.1% | 0.0% |
| window-02 | 1.0% | 0.0% |
| window-03 | 1.0% | 0.0% |
| window-04 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
