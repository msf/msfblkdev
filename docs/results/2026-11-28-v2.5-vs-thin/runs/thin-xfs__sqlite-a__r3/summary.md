# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 93.901, 'device_write_bytes': 13943992320, 'backing_write_bytes': 14059532288, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.49', '2.06', '1.94'], 'mem_available_kib': 51814672, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.81', '2.67', '2.39']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 14186.5 | 125 | 129 | 1.0309 | 4 | 53 | 195 | 1688 |
| window-01 | 1461762 | 15291.2 | 8940 | 8944 | 1.0004 | 8 | 49 | 124 | 7893 |
| window-02 | 1496288 | 15280.3 | 9127 | 9131 | 1.0004 | 0 | 49 | 126 | 7995 |
| window-03 | 1500244 | 15213.7 | 9163 | 9167 | 1.0004 | 10 | 50 | 127 | 5193 |
| window-04 | 1498393 | 14914.0 | 9149 | 9153 | 1.0004 | 0 | 55 | 120 | 3225 |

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
| load | dm-17 | 3087.7 | 141.3 | 0.527 | 0.0 | None | 6.1% | 1.63 |
| load | dm-14 | 2888.1 | 142.5 | 0.01 | 0.0 | None | 2.8% | 0.03 |
| calibration | dm-17 | 20320.6 | 75.8 | 0.007 | 0.0 | None | 13.2% | 0.13 |
| calibration | dm-14 | 14319.4 | 78.1 | 0.001 | 0.0 | None | 1.6% | 0.02 |
| window-01 | dm-17 | 22562.2 | 86.4 | 0.006 | 0.0 | None | 13.8% | 0.14 |
| window-01 | dm-14 | 15473.9 | 86.4 | 0.001 | 0.0 | None | 1.8% | 0.02 |
| window-02 | dm-17 | 22501.3 | 86.1 | 0.006 | 0.0 | None | 14.2% | 0.14 |
| window-02 | dm-14 | 15431.2 | 86.2 | 0.001 | 0.0 | None | 1.9% | 0.02 |
| window-03 | dm-17 | 22451.5 | 86.0 | 0.006 | 0.0 | None | 14.0% | 0.14 |
| window-03 | dm-14 | 15398.7 | 86.0 | 0.001 | 0.0 | None | 1.9% | 0.02 |
| window-04 | dm-17 | 22017.7 | 84.3 | 0.007 | 0.0 | None | 15.2% | 0.15 |
| window-04 | dm-14 | 15105.0 | 84.3 | 0.001 | 0.0 | None | 2.0% | 0.02 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.9% | 0.0% |
| window-02 | 0.9% | 0.0% |
| window-03 | 0.8% | 0.0% |
| window-04 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
