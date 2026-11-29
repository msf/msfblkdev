# ycsb-sqlite b on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 100.537, 'device_write_bytes': 13931237376, 'backing_write_bytes': 22112706560, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.76', '1.46', '1.75'], 'mem_available_kib': 50190244, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.48', '1.37', '1.39']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 26158.8 | 15 | 67 | 4.26 | 37 | 146 | 531 | 1149 |
| window-01 | 11717388 | 25118.5 | 8355 | 35746 | 4.2783 | 66 | 161 | 805 | 8486 |
| window-02 | 12924291 | 25278.7 | 9211 | 37390 | 4.059 | 34 | 160 | 811 | 8614 |
| window-03 | 12930227 | 25257.9 | 9202 | 44043 | 4.7863 | 34 | 160 | 862 | 8836 |
| window-04 | 12949740 | 25340.0 | 9209 | 47337 | 5.1399 | 34 | 160 | 884 | 9005 |
| window-05 | 12958457 | 25223.8 | 9219 | 48963 | 5.3109 | 34 | 159 | 913 | 9301 |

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
| load | msfblkd | 717727 | 14.0% | 0.1% | 85.9% | 2521.0 | 18.0 |
| load | iou-wrk-717719 | 717833 | 2.3% | 0.1% | 97.6% | 130.9 | 3.7 |
| load | msfblk-cleaner | 717719 | 1.9% | 0.0% | 98.1% | 267.8 | 0.3 |
| calibration | msfblkd | 717727 | 7.6% | 0.3% | 92.1% | 7126.7 | 52.0 |
| calibration | iou-wrk-717727 | 717738 | 1.1% | 0.0% | 98.9% | 2031.6 | 0.0 |
| window-01 | msfblkd | 717727 | 8.0% | 0.2% | 91.8% | 6535.1 | 37.1 |
| window-01 | iou-wrk-717727 | 717738 | 1.1% | 0.0% | 98.9% | 1836.3 | 0.3 |
| window-01 | msfblk-cleaner | 717719 | 1.1% | 0.0% | 98.9% | 107.6 | 0.2 |
| window-02 | msfblkd | 717727 | 7.8% | 0.2% | 92.0% | 6442.7 | 37.1 |
| window-02 | msfblk-cleaner | 717719 | 1.1% | 0.0% | 98.9% | 102.6 | 0.4 |
| window-02 | iou-wrk-717727 | 717738 | 1.1% | 0.0% | 98.9% | 1840.7 | 0.5 |
| window-03 | msfblkd | 717727 | 8.3% | 0.2% | 91.6% | 6316.6 | 37.7 |
| window-03 | msfblk-cleaner | 717719 | 1.4% | 0.0% | 98.6% | 124.3 | 0.3 |
| window-03 | iou-wrk-717719 | 717833 | 1.1% | 0.2% | 98.7% | 60.3 | 15.8 |
| window-03 | iou-wrk-717727 | 717738 | 1.1% | 0.0% | 98.9% | 1840.0 | 0.5 |
| window-04 | msfblkd | 717727 | 8.6% | 0.2% | 91.2% | 6256.8 | 37.8 |
| window-04 | msfblk-cleaner | 717719 | 1.4% | 0.0% | 98.6% | 132.2 | 0.4 |
| window-04 | iou-wrk-717719 | 717833 | 1.2% | 0.2% | 98.6% | 64.1 | 15.3 |
| window-05 | msfblkd | 717727 | 8.8% | 0.2% | 91.1% | 6239.5 | 37.4 |
| window-05 | msfblk-cleaner | 717719 | 1.5% | 0.0% | 98.5% | 137.1 | 0.4 |
| window-05 | iou-wrk-717719 | 717833 | 1.3% | 0.2% | 98.5% | 66.3 | 17.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1577.5 | 131.9 | 0.755 | 389.3 | 0.113 | 11.7% | 1.23 |
| load | dm-10 | 2331.7 | 209.3 | 0.019 | 0.0 | None | 6.1% | 0.07 |
| calibration | ublkb13 | 4025.2 | 15.7 | 0.034 | 2019.6 | 0.028 | 8.6% | 0.2 |
| calibration | dm-10 | 2578.0 | 67.1 | 0.005 | 0.0 | None | 2.0% | 0.02 |
| window-01 | ublkb13 | 3341.6 | 15.8 | 0.056 | 1829.2 | 0.031 | 8.7% | 0.25 |
| window-01 | dm-10 | 2364.2 | 67.7 | 0.005 | 0.0 | None | 1.9% | 0.02 |
| window-02 | ublkb13 | 3360.1 | 15.9 | 0.06 | 1835.3 | 0.031 | 8.7% | 0.26 |
| window-02 | dm-10 | 2333.1 | 64.6 | 0.005 | 0.0 | None | 1.9% | 0.02 |
| window-03 | ublkb13 | 3354.3 | 15.9 | 0.058 | 1832.9 | 0.031 | 8.9% | 0.25 |
| window-03 | dm-10 | 2460.6 | 76.0 | 0.006 | 0.0 | None | 2.2% | 0.03 |
| window-04 | ublkb13 | 3364.0 | 15.9 | 0.061 | 1833.8 | 0.031 | 9.3% | 0.26 |
| window-04 | dm-10 | 2521.5 | 81.8 | 0.006 | 0.0 | None | 2.4% | 0.03 |
| window-05 | ublkb13 | 3350.1 | 15.9 | 0.06 | 1827.7 | 0.031 | 9.3% | 0.26 |
| window-05 | dm-10 | 2544.7 | 84.2 | 0.007 | 0.0 | None | 2.5% | 0.03 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 1.2% | 0.0% |
| window-01 | 0.9% | 0.0% |
| window-02 | 1.0% | 0.0% |
| window-03 | 1.0% | 0.0% |
| window-04 | 1.0% | 0.0% |
| window-05 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
