# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 100.914, 'device_write_bytes': 13945081856, 'backing_write_bytes': 30890442752, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.7-17-gf837c93', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.29', '1.89', '1.80'], 'mem_available_kib': 50442224, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.45', '1.49', '1.54']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11280.8 | 126 | 2567 | 20.3244 | 5 | 77 | 340 | 3649 |
| window-01 | 1458878 | 12102.9 | 9011 | 173433 | 19.2452 | 5 | 75 | 227 | 4248 |
| window-02 | 1491939 | 12075.9 | 9195 | 177024 | 19.252 | 14 | 75 | 229 | 3668 |
| window-03 | 1495328 | 12092.9 | 9224 | 177553 | 19.2487 | 0 | 75 | 229 | 3808 |
| window-04 | 1493997 | 12124.3 | 9206 | 177187 | 19.2458 | 7 | 74 | 227 | 3800 |
| window-05 | 1495532 | 12042.0 | 9240 | 177908 | 19.2535 | 7 | 75 | 229 | 5034 |
| window-06 | 1491599 | 12052.8 | 9210 | 177336 | 19.2533 | 7 | 75 | 227 | 3746 |
| window-07 | 1492454 | 12112.1 | 9195 | 176999 | 19.2484 | 8 | 75 | 226 | 4437 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| integrity_check_aged | yes |
| record_count_aged | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-25 | 2874.0 | 131.5 | 0.608 | 0.0 | None | 11.9% | 1.75 |
| load | dm-19 | 1464.2 | 291.3 | 0.032 | 0.0 | None | 4.7% | 0.05 |
| calibration | dm-25 | 16919.7 | 63.1 | 0.018 | 0.0 | None | 30.6% | 0.31 |
| calibration | dm-19 | 18831.4 | 1282.1 | 0.006 | 0.0 | None | 10.9% | 0.11 |
| window-01 | dm-25 | 18340.3 | 70.2 | 0.017 | 0.0 | None | 31.2% | 0.31 |
| window-01 | dm-19 | 21030.1 | 1350.7 | 0.005 | 0.0 | None | 11.0% | 0.11 |
| window-02 | dm-25 | 18254.8 | 69.9 | 0.017 | 0.0 | None | 31.5% | 0.32 |
| window-02 | dm-19 | 20950.5 | 1345.3 | 0.005 | 0.0 | None | 10.8% | 0.11 |
| window-03 | dm-25 | 18304.3 | 70.0 | 0.017 | 0.0 | None | 31.5% | 0.31 |
| window-03 | dm-19 | 20989.0 | 1348.3 | 0.005 | 0.0 | None | 10.9% | 0.11 |
| window-04 | dm-25 | 18328.8 | 70.1 | 0.017 | 0.0 | None | 31.5% | 0.31 |
| window-04 | dm-19 | 21017.9 | 1349.9 | 0.005 | 0.0 | None | 10.9% | 0.11 |
| window-05 | dm-25 | 18246.1 | 69.8 | 0.017 | 0.0 | None | 31.3% | 0.31 |
| window-05 | dm-19 | 20933.4 | 1344.8 | 0.005 | 0.0 | None | 10.9% | 0.11 |
| window-06 | dm-25 | 18268.8 | 69.9 | 0.017 | 0.0 | None | 31.2% | 0.31 |
| window-06 | dm-19 | 20966.0 | 1346.0 | 0.005 | 0.0 | None | 10.8% | 0.11 |
| window-07 | dm-25 | 18289.5 | 70.0 | 0.017 | 0.0 | None | 31.5% | 0.32 |
| window-07 | dm-19 | 20976.5 | 1347.6 | 0.005 | 0.0 | None | 10.9% | 0.11 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.8% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.6% | 0.0% |
| window-03 | 0.6% | 0.0% |
| window-04 | 0.6% | 0.0% |
| window-05 | 0.6% | 0.0% |
| window-06 | 0.5% | 0.0% |
| window-07 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
