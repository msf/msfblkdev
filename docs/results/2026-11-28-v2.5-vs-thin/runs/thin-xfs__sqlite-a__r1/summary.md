# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 90.586, 'device_write_bytes': 13942915072, 'backing_write_bytes': 14075822080, 'filesystem_used_bytes': 6723563520}
- environment {'commit': 'v2.6-0-g5a32d00', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.94', '2.76', '3.11'], 'mem_available_kib': 51054316, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['2.40', '3.44', '3.43']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 14361.0 | 125 | 129 | 1.0309 | 9 | 50 | 214 | 1448 |
| window-01 | 1461443 | 15212.1 | 8939 | 8943 | 1.0004 | 0 | 49 | 132 | 4706 |
| window-02 | 1496140 | 15309.9 | 9126 | 9130 | 1.0004 | 6 | 49 | 129 | 4748 |
| window-03 | 1500287 | 15265.8 | 9162 | 9166 | 1.0004 | 5 | 48 | 141 | 4831 |
| window-04 | 1498559 | 15324.4 | 9141 | 9145 | 1.0004 | 7 | 52 | 111 | 3556 |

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
| load | dm-17 | 3217.1 | 146.4 | 0.447 | 0.0 | None | 5.5% | 1.44 |
| load | dm-14 | 3013.1 | 147.8 | 0.009 | 0.0 | None | 2.6% | 0.03 |
| calibration | dm-17 | 20293.4 | 75.6 | 0.007 | 0.0 | None | 14.7% | 0.15 |
| calibration | dm-14 | 14305.4 | 77.9 | 0.001 | 0.0 | None | 1.4% | 0.01 |
| window-01 | dm-17 | 22426.3 | 85.8 | 0.006 | 0.0 | None | 13.8% | 0.14 |
| window-01 | dm-14 | 15385.8 | 85.8 | 0.001 | 0.0 | None | 1.8% | 0.02 |
| window-02 | dm-17 | 22541.5 | 86.3 | 0.006 | 0.0 | None | 13.2% | 0.13 |
| window-02 | dm-14 | 15458.6 | 86.3 | 0.001 | 0.0 | None | 1.8% | 0.02 |
| window-03 | dm-17 | 22511.4 | 86.1 | 0.006 | 0.0 | None | 13.4% | 0.13 |
| window-03 | dm-14 | 15443.5 | 86.2 | 0.001 | 0.0 | None | 1.7% | 0.02 |
| window-04 | dm-17 | 22560.5 | 86.4 | 0.006 | 0.0 | None | 13.5% | 0.14 |
| window-04 | dm-14 | 15470.6 | 86.4 | 0.001 | 0.0 | None | 1.8% | 0.02 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 1.2% | 0.0% |
| window-02 | 0.5% | 0.0% |
| window-03 | 0.5% | 0.0% |
| window-04 | 0.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
