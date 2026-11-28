# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 97.957, 'device_write_bytes': 13944274944, 'backing_write_bytes': 30868000768, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.57', '3.46', '3.63'], 'mem_available_kib': 51116388, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['2.83', '3.00', '3.20']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11393.7 | 126 | 2567 | 20.3132 | 5 | 76 | 331 | 3512 |
| window-01 | 1458382 | 11945.5 | 9016 | 173748 | 19.2709 | 6 | 75 | 246 | 4601 |
| window-02 | 1490714 | 11982.3 | 9192 | 177106 | 19.2674 | 6 | 75 | 253 | 6749 |
| window-03 | 1494599 | 11957.3 | 9225 | 177774 | 19.2698 | 10 | 75 | 250 | 7476 |
| window-04 | 1493052 | 11981.7 | 9207 | 177432 | 19.27 | 0 | 75 | 251 | 4962 |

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
| load | dm-25 | 2960.2 | 135.4 | 0.471 | 0.0 | None | 10.8% | 1.39 |
| load | dm-19 | 1532.5 | 299.8 | 0.027 | 0.0 | None | 4.2% | 0.04 |
| calibration | dm-25 | 16942.2 | 63.1 | 0.016 | 0.0 | None | 26.5% | 0.28 |
| calibration | dm-19 | 18880.3 | 1281.8 | 0.005 | 0.0 | None | 8.9% | 0.09 |
| window-01 | dm-25 | 18116.3 | 69.4 | 0.017 | 0.0 | None | 30.2% | 0.3 |
| window-01 | dm-19 | 20822.6 | 1336.4 | 0.005 | 0.0 | None | 10.4% | 0.1 |
| window-02 | dm-25 | 18132.9 | 69.4 | 0.017 | 0.0 | None | 29.9% | 0.3 |
| window-02 | dm-19 | 20836.6 | 1337.8 | 0.005 | 0.0 | None | 10.5% | 0.11 |
| window-03 | dm-25 | 18106.6 | 69.3 | 0.017 | 0.0 | None | 29.9% | 0.3 |
| window-03 | dm-19 | 20823.1 | 1336.1 | 0.005 | 0.0 | None | 10.3% | 0.1 |
| window-04 | dm-25 | 18120.1 | 69.4 | 0.017 | 0.0 | None | 30.3% | 0.3 |
| window-04 | dm-19 | 20826.3 | 1337.1 | 0.005 | 0.0 | None | 10.5% | 0.11 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.3% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 1.5% | 0.0% |
| window-04 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
