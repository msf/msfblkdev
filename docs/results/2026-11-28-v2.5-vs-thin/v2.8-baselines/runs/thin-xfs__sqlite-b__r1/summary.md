# ycsb-sqlite b on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 95.046, 'device_write_bytes': 13946327040, 'backing_write_bytes': 14055182336, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.98', '1.40', '1.55'], 'mem_available_kib': 50709284, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.06', '1.16', '1.26']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 25463.5 | 15 | 19 | 1.2449 | 5 | 134 | 707 | 1719 |
| window-01 | 11569936 | 27747.6 | 8117 | 8121 | 1.0005 | 13 | 104 | 504 | 4310 |
| window-02 | 13044945 | 31682.5 | 9021 | 9025 | 1.0004 | 7 | 81 | 180 | 3957 |
| window-03 | 13233154 | 31645.0 | 9138 | 9141 | 1.0004 | 7 | 81 | 177 | 4537 |
| window-04 | 13253174 | 31777.0 | 9155 | 9159 | 1.0004 | 7 | 80 | 177 | 3975 |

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
| load | dm-17 | 3051.2 | 139.6 | 0.596 | 0.0 | None | 6.5% | 1.82 |
| load | dm-14 | 2852.9 | 140.7 | 0.01 | 0.0 | None | 2.9% | 0.03 |
| calibration | dm-17 | 5043.8 | 15.9 | 0.009 | 0.0 | None | 4.3% | 0.05 |
| calibration | dm-14 | 4092.4 | 19.7 | 0.001 | 0.0 | None | 0.5% | 0.01 |
| window-01 | dm-17 | 4430.9 | 17.0 | 0.008 | 0.0 | None | 3.7% | 0.04 |
| window-01 | dm-14 | 3213.7 | 17.0 | 0.002 | 0.0 | None | 0.5% | 0.01 |
| window-02 | dm-17 | 4907.3 | 18.8 | 0.007 | 0.0 | None | 3.6% | 0.04 |
| window-02 | dm-14 | 3540.4 | 18.8 | 0.001 | 0.0 | None | 0.5% | 0.0 |
| window-03 | dm-17 | 4892.4 | 18.8 | 0.007 | 0.0 | None | 3.6% | 0.04 |
| window-03 | dm-14 | 3530.0 | 18.8 | 0.001 | 0.0 | None | 0.4% | 0.0 |
| window-04 | dm-17 | 4913.2 | 18.8 | 0.007 | 0.0 | None | 3.6% | 0.04 |
| window-04 | dm-14 | 3544.4 | 18.9 | 0.001 | 0.0 | None | 0.4% | 0.0 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 1.7% | 0.0% |
| window-01 | 1.0% | 0.0% |
| window-02 | 1.0% | 0.0% |
| window-03 | 1.0% | 0.0% |
| window-04 | 1.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
