# ycsb-rocksdb b on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 136.263, 'device_write_bytes': 23912972288, 'backing_write_bytes': 28176351232, 'filesystem_used_bytes': 4492865536}
- environment {'commit': 'v2.7-17-gf837c93', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['2.50', '3.73', '2.84'], 'mem_available_kib': 50515448, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.20', '1.27', '1.67']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 51207.6 | 75 | 79 | 1.0537 | 4 | 110 | 779 | 1322 |
| window-01 | 2421365 | 36476.2 | 3072 | 3543 | 1.1532 | 66 | 119 | 233 | 1197 |
| window-02 | 7211871 | 30661.7 | 14958 | 16368 | 1.0943 | 455 | 125 | 256 | 1954 |
| window-03 | 4412304 | 31654.1 | 7490 | 8348 | 1.1146 | 224 | 124 | 244 | 1720 |
| window-04 | 5391098 | 30690.1 | 10362 | 11415 | 1.1016 | 329 | 125 | 250 | 2152 |
| window-05 | 4761276 | 31572.6 | 10476 | 11402 | 1.0884 | 355 | 124 | 259 | 3492 |
| window-06 | 4159465 | 30798.3 | 7804 | 8613 | 1.1037 | 256 | 125 | 251 | 2329 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| consistency_aged | yes |
| record_count_aged | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-17 | 30675.8 | 160.6 | 0.524 | 0.0 | None | 24.5% | 16.13 |
| load | dm-14 | 23746.3 | 189.3 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| calibration | dm-17 | 5599.0 | 83.9 | 2.18 | 0.0 | None | 6.8% | 12.22 |
| calibration | dm-14 | 4549.3 | 88.4 | 0.004 | 0.0 | None | 2.1% | 0.02 |
| window-01 | dm-17 | 6442.2 | 38.8 | 0.587 | 0.0 | None | 6.5% | 3.8 |
| window-01 | dm-14 | 5007.1 | 44.7 | 0.002 | 0.0 | None | 0.9% | 0.01 |
| window-02 | dm-17 | 5909.4 | 54.7 | 1.235 | 0.0 | None | 6.5% | 7.34 |
| window-02 | dm-14 | 4668.7 | 59.9 | 0.002 | 0.0 | None | 1.1% | 0.01 |
| window-03 | dm-17 | 5891.0 | 46.0 | 0.902 | 0.0 | None | 6.3% | 5.34 |
| window-03 | dm-14 | 4620.5 | 51.3 | 0.002 | 0.0 | None | 1.0% | 0.01 |
| window-04 | dm-17 | 5843.8 | 50.7 | 1.077 | 0.0 | None | 6.3% | 6.33 |
| window-04 | dm-14 | 4603.5 | 55.9 | 0.002 | 0.0 | None | 1.1% | 0.01 |
| window-05 | dm-17 | 6081.1 | 59.5 | 1.34 | 0.0 | None | 6.8% | 8.19 |
| window-05 | dm-14 | 4817.1 | 64.7 | 0.002 | 0.0 | None | 1.2% | 0.01 |
| window-06 | dm-17 | 5826.1 | 49.7 | 1.085 | 0.0 | None | 6.4% | 6.36 |
| window-06 | dm-14 | 4586.0 | 54.8 | 0.002 | 0.0 | None | 1.1% | 0.01 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.4% | 0.0% |
| calibration | 1.1% | 0.0% |
| window-01 | 0.5% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |
| window-05 | 0.5% | 0.0% |
| window-06 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
