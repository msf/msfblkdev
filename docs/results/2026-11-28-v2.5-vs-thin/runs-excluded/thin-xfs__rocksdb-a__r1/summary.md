# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 130.612, 'device_write_bytes': 23912734720, 'backing_write_bytes': 28179521536, 'filesystem_used_bytes': 4492865536}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.56', '3.26', '2.76'], 'mem_available_kib': 51193536, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['4.86', '4.01', '3.22']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 12515.4 | 180 | 218 | 1.2147 | 4 | 95 | 274 | 588 |
| window-01 | 1015919 | 9786.2 | 19192 | 21172 | 1.1032 | 557 | 114 | 305 | 2427 |
| window-02 | 484455 | 9687.1 | 9808 | 10752 | 1.0963 | 307 | 115 | 306 | 3215 |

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
| load | dm-17 | 31881.9 | 166.9 | 0.552 | 0.0 | None | 22.8% | 17.64 |
| load | dm-14 | 24680.2 | 196.7 | 0.001 | 0.0 | None | 3.8% | 0.04 |
| calibration | dm-17 | 18917.7 | 83.6 | 0.266 | 0.0 | None | 13.8% | 5.04 |
| calibration | dm-14 | 14583.4 | 101.6 | 0.001 | 0.0 | None | 1.6% | 0.02 |
| window-01 | dm-17 | 20419.7 | 174.7 | 1.181 | 0.0 | None | 18.4% | 24.28 |
| window-01 | dm-14 | 16075.3 | 192.7 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-02 | dm-17 | 20395.7 | 185.4 | 1.177 | 0.0 | None | 18.6% | 24.19 |
| window-02 | dm-14 | 16100.0 | 203.3 | 0.002 | 0.0 | None | 3.9% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.6% | 0.0% |
| calibration | 2.1% | 0.0% |
| window-01 | 2.1% | 0.0% |
| window-02 | 2.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
