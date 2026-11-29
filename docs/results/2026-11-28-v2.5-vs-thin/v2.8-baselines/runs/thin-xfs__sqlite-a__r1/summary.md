# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 94.95, 'device_write_bytes': 13944381440, 'backing_write_bytes': 14050156544, 'filesystem_used_bytes': 6723530752}
- environment {'commit': 'v2.7-17-gf837c93', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.78', '1.16', '1.62'], 'mem_available_kib': 50602392, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.09', '1.16', '1.31']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 13867.7 | 125 | 129 | 1.0309 | 5 | 55 | 205 | 1611 |
| window-01 | 1461398 | 14578.8 | 8949 | 8953 | 1.0004 | 9 | 56 | 116 | 3683 |
| window-02 | 1494384 | 14603.8 | 9130 | 9134 | 1.0004 | 0 | 55 | 115 | 3761 |
| window-03 | 1497871 | 14604.4 | 9160 | 9164 | 1.0004 | 6 | 56 | 115 | 3500 |
| window-04 | 1496483 | 14577.7 | 9144 | 9147 | 1.0004 | 11 | 56 | 115 | 3493 |
| window-05 | 1497784 | 14727.7 | 9170 | 9173 | 1.0004 | 0 | 55 | 114 | 3420 |
| window-06 | 1494828 | 14707.1 | 9146 | 9150 | 1.0004 | 6 | 55 | 115 | 3510 |
| window-07 | 1495660 | 14780.3 | 9130 | 9134 | 1.0004 | 5 | 55 | 114 | 3881 |
| window-08 | 1499112 | 14704.9 | 9162 | 9166 | 1.0004 | 6 | 55 | 114 | 4038 |
| window-09 | 1497370 | 14734.8 | 9149 | 9153 | 1.0004 | 11 | 55 | 114 | 3676 |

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
| load | dm-17 | 3070.5 | 139.7 | 0.603 | 0.0 | None | 6.6% | 1.85 |
| load | dm-14 | 2871.5 | 140.8 | 0.01 | 0.0 | None | 2.9% | 0.03 |
| calibration | dm-17 | 20361.8 | 75.9 | 0.007 | 0.0 | None | 15.0% | 0.15 |
| calibration | dm-14 | 14349.7 | 78.3 | 0.002 | 0.0 | None | 2.5% | 0.03 |
| window-01 | dm-17 | 21645.8 | 82.8 | 0.007 | 0.0 | None | 15.3% | 0.15 |
| window-01 | dm-14 | 14856.0 | 82.9 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-02 | dm-17 | 21636.8 | 82.8 | 0.007 | 0.0 | None | 15.3% | 0.15 |
| window-02 | dm-14 | 14850.8 | 82.8 | 0.001 | 0.0 | None | 2.0% | 0.02 |
| window-03 | dm-17 | 21651.8 | 82.9 | 0.007 | 0.0 | None | 15.8% | 0.16 |
| window-03 | dm-14 | 14858.6 | 82.9 | 0.001 | 0.0 | None | 2.0% | 0.02 |
| window-04 | dm-17 | 21605.3 | 82.7 | 0.007 | 0.0 | None | 15.5% | 0.15 |
| window-04 | dm-14 | 14828.7 | 82.7 | 0.001 | 0.0 | None | 2.2% | 0.02 |
| window-05 | dm-17 | 21843.3 | 83.6 | 0.007 | 0.0 | None | 15.3% | 0.15 |
| window-05 | dm-14 | 14989.4 | 83.6 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-06 | dm-17 | 21808.9 | 83.5 | 0.007 | 0.0 | None | 15.6% | 0.16 |
| window-06 | dm-14 | 14963.6 | 83.5 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-07 | dm-17 | 21859.4 | 83.7 | 0.007 | 0.0 | None | 15.4% | 0.15 |
| window-07 | dm-14 | 14999.4 | 83.7 | 0.001 | 0.0 | None | 2.2% | 0.02 |
| window-08 | dm-17 | 21772.2 | 83.4 | 0.007 | 0.0 | None | 15.7% | 0.16 |
| window-08 | dm-14 | 14939.4 | 83.4 | 0.001 | 0.0 | None | 2.1% | 0.02 |
| window-09 | dm-17 | 21818.2 | 83.5 | 0.007 | 0.0 | None | 15.4% | 0.15 |
| window-09 | dm-14 | 14971.6 | 83.5 | 0.001 | 0.0 | None | 2.1% | 0.02 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.8% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |
| window-05 | 0.5% | 0.0% |
| window-06 | 0.5% | 0.0% |
| window-07 | 0.5% | 0.0% |
| window-08 | 0.5% | 0.0% |
| window-09 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
