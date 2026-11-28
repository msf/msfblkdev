# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 97.407, 'device_write_bytes': 13944209408, 'backing_write_bytes': 30827335680, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.90', '1.89', '2.15'], 'mem_available_kib': 51580664, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.59', '1.89', '2.05']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11217.4 | 126 | 2561 | 20.287 | 5 | 77 | 362 | 3429 |
| window-01 | 1459600 | 12005.9 | 9020 | 173727 | 19.2592 | 12 | 75 | 247 | 4012 |
| window-02 | 1491238 | 11999.1 | 9194 | 177118 | 19.2638 | 0 | 75 | 244 | 4217 |
| window-03 | 1494743 | 12075.6 | 9221 | 177543 | 19.2526 | 5 | 75 | 238 | 4469 |
| window-04 | 1493805 | 12021.6 | 9209 | 177381 | 19.2605 | 5 | 75 | 245 | 4064 |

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
| load | dm-25 | 2991.5 | 136.2 | 0.487 | 0.0 | None | 10.9% | 1.46 |
| load | dm-19 | 1510.3 | 301.2 | 0.028 | 0.0 | None | 4.2% | 0.04 |
| calibration | dm-25 | 16945.2 | 63.1 | 0.018 | 0.0 | None | 30.7% | 0.31 |
| calibration | dm-19 | 18793.6 | 1280.5 | 0.006 | 0.0 | None | 10.5% | 0.11 |
| window-01 | dm-25 | 18218.2 | 69.7 | 0.017 | 0.0 | None | 30.8% | 0.31 |
| window-01 | dm-19 | 20900.3 | 1342.7 | 0.005 | 0.0 | None | 10.5% | 0.11 |
| window-02 | dm-25 | 18154.4 | 69.5 | 0.017 | 0.0 | None | 30.4% | 0.3 |
| window-02 | dm-19 | 20821.3 | 1338.7 | 0.005 | 0.0 | None | 10.5% | 0.11 |
| window-03 | dm-25 | 18277.7 | 70.0 | 0.017 | 0.0 | None | 30.8% | 0.31 |
| window-03 | dm-19 | 20971.2 | 1347.0 | 0.005 | 0.0 | None | 10.6% | 0.11 |
| window-04 | dm-25 | 18172.3 | 69.6 | 0.017 | 0.0 | None | 30.6% | 0.31 |
| window-04 | dm-19 | 20857.5 | 1340.3 | 0.005 | 0.0 | None | 10.6% | 0.11 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.4% | 0.0% |
| window-03 | 0.4% | 0.0% |
| window-04 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
