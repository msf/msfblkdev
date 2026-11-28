# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thinfio`, 9152 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.159, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8589934592}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.11', '1.76', '2.13'], 'mem_available_kib': 51542940, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['1.58', '1.82', '2.13']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 252304.1 | 1024 | 1024 | 1.0 | 0 | 121 | 257 | 840 |
| window-01 | 2342912 | 281566.2 | 9152 | 9152 | 1.0 | 0 | 117 | 196 | 245 |
| window-02 | 2342912 | 281295.7 | 9152 | 9152 | 1.0 | 0 | 117 | 191 | 251 |
| window-03 | 2342912 | 287262.4 | 9152 | 9152 | 1.0 | 0 | 117 | 181 | 237 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-18 | 41485.3 | 2592.8 | 10.332 | 0.0 | None | 85.3% | 428.62 |
| load | dm-14 | 41485.3 | 2592.8 | 0.011 | 0.0 | None | 44.2% | 0.44 |
| calibration | dm-18 | 180807.6 | 703.5 | 0.004 | 0.0 | None | 46.7% | 0.72 |
| calibration | dm-14 | 180104.7 | 703.5 | 0.001 | 0.0 | None | 17.9% | 0.2 |
| window-01 | dm-18 | 271362.1 | 1055.9 | 0.004 | 0.0 | None | 66.5% | 1.02 |
| window-01 | dm-14 | 270306.4 | 1055.9 | 0.001 | 0.0 | None | 26.1% | 0.28 |
| window-02 | dm-18 | 271436.3 | 1056.2 | 0.004 | 0.0 | None | 66.2% | 1.02 |
| window-02 | dm-14 | 270380.3 | 1056.2 | 0.001 | 0.0 | None | 25.8% | 0.28 |
| window-03 | dm-18 | 271528.6 | 1056.5 | 0.004 | 0.0 | None | 65.8% | 1.03 |
| window-03 | dm-14 | 270472.2 | 1056.5 | 0.001 | 0.0 | None | 26.9% | 0.29 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 5.5% | 0.0% |
| window-01 | 9.0% | 0.0% |
| window-02 | 9.2% | 0.0% |
| window-03 | 9.5% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
