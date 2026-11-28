# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 131.505, 'device_write_bytes': 23912804352, 'backing_write_bytes': 28171923456, 'filesystem_used_bytes': 4492865536}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.65', '3.74', '2.96'], 'mem_available_kib': 51369976, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.84', '2.81', '2.80']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 12333.6 | 180 | 218 | 1.2144 | 3 | 106 | 213 | 629 |
| window-01 | 1015985 | 9949.3 | 19192 | 21173 | 1.1032 | 546 | 121 | 235 | 2093 |
| window-02 | 484474 | 9742.7 | 9688 | 10632 | 1.0974 | 312 | 123 | 253 | 2850 |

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
| load | dm-17 | 31747.4 | 166.2 | 0.506 | 0.0 | None | 23.0% | 16.11 |
| load | dm-14 | 24575.3 | 195.9 | 0.001 | 0.0 | None | 3.8% | 0.04 |
| calibration | dm-17 | 18930.9 | 83.7 | 0.282 | 0.0 | None | 16.4% | 5.34 |
| calibration | dm-14 | 14593.3 | 101.6 | 0.001 | 0.0 | None | 2.0% | 0.02 |
| window-01 | dm-17 | 20781.7 | 177.8 | 1.073 | 0.0 | None | 20.0% | 22.47 |
| window-01 | dm-14 | 16360.4 | 196.2 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-02 | dm-17 | 20505.3 | 184.5 | 1.148 | 0.0 | None | 20.2% | 23.7 |
| window-02 | dm-14 | 16178.6 | 202.5 | 0.002 | 0.0 | None | 3.8% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.0% | 0.0% |
| calibration | 1.0% | 0.0% |
| window-01 | 0.9% | 0.0% |
| window-02 | 0.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
