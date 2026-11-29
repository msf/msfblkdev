# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 94.985, 'device_write_bytes': 13945098240, 'backing_write_bytes': 14052708352, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.82', '2.87', '2.69'], 'mem_available_kib': 50745828, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.13', '1.30', '1.73']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 14164.6 | 119 | 122 | 1.0315 | 4 | 55 | 195 | 1697 |
| window-01 | 1536437 | 15040.4 | 8937 | 8941 | 1.0004 | 6 | 54 | 112 | 3661 |
| window-02 | 1573243 | 15024.1 | 9126 | 9130 | 1.0004 | 4 | 54 | 112 | 3553 |
| window-03 | 1577566 | 15071.2 | 9164 | 9168 | 1.0004 | 6 | 54 | 111 | 3505 |
| window-04 | 1575363 | 14960.0 | 9146 | 9150 | 1.0004 | 11 | 55 | 112 | 3417 |
| window-05 | 1576340 | 14979.4 | 9170 | 9174 | 1.0004 | 4 | 54 | 112 | 3512 |
| window-06 | 1573189 | 15034.2 | 9144 | 9147 | 1.0004 | 0 | 54 | 111 | 3314 |
| window-07 | 1574546 | 15001.1 | 9135 | 9139 | 1.0004 | 4 | 54 | 112 | 3801 |
| window-08 | 1577429 | 15024.2 | 9155 | 9159 | 1.0004 | 6 | 54 | 112 | 3399 |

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
| load | dm-17 | 3051.8 | 139.7 | 0.605 | 0.0 | None | 6.4% | 1.85 |
| load | dm-14 | 2853.2 | 140.7 | 0.01 | 0.0 | None | 2.9% | 0.03 |
| calibration | dm-17 | 19413.8 | 72.1 | 0.007 | 0.0 | None | 12.8% | 0.13 |
| calibration | dm-14 | 13409.0 | 74.4 | 0.002 | 0.0 | None | 2.1% | 0.02 |
| window-01 | dm-17 | 21168.4 | 81.0 | 0.007 | 0.0 | None | 15.4% | 0.15 |
| window-01 | dm-14 | 14182.7 | 81.0 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-02 | dm-17 | 21094.9 | 80.6 | 0.007 | 0.0 | None | 15.3% | 0.15 |
| window-02 | dm-14 | 14137.2 | 80.7 | 0.002 | 0.0 | None | 2.1% | 0.02 |
| window-03 | dm-17 | 21180.8 | 81.0 | 0.007 | 0.0 | None | 15.2% | 0.15 |
| window-03 | dm-14 | 14192.3 | 81.0 | 0.001 | 0.0 | None | 2.0% | 0.02 |
| window-04 | dm-17 | 21029.2 | 80.4 | 0.008 | 0.0 | None | 16.1% | 0.16 |
| window-04 | dm-14 | 14095.0 | 80.4 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-05 | dm-17 | 21089.9 | 80.7 | 0.007 | 0.0 | None | 15.6% | 0.16 |
| window-05 | dm-14 | 14128.2 | 80.7 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-06 | dm-17 | 21131.5 | 80.8 | 0.007 | 0.0 | None | 15.2% | 0.15 |
| window-06 | dm-14 | 14155.1 | 80.9 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-07 | dm-17 | 21060.4 | 80.5 | 0.007 | 0.0 | None | 15.3% | 0.15 |
| window-07 | dm-14 | 14110.4 | 80.6 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-08 | dm-17 | 21102.1 | 80.7 | 0.007 | 0.0 | None | 15.4% | 0.15 |
| window-08 | dm-14 | 14137.8 | 80.7 | 0.001 | 0.0 | None | 2.1% | 0.02 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.8% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |
| window-05 | 0.5% | 0.0% |
| window-06 | 0.5% | 0.0% |
| window-07 | 0.5% | 0.0% |
| window-08 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
