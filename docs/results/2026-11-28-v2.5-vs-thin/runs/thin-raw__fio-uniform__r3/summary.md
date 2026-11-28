# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thinfio`, 9152 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.358, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8589934592}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.71', '3.82', '3.19'], 'mem_available_kib': 50789420, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['4.67', '4.08', '3.30']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 282178.7 | 1024 | 1024 | 1.0 | 0 | 118 | 189 | 239 |
| window-01 | 2342912 | 285407.7 | 9152 | 9152 | 1.0 | 0 | 117 | 185 | 234 |
| window-02 | 2342912 | 284196.0 | 9152 | 9152 | 1.0 | 0 | 117 | 194 | 251 |
| window-03 | 2342912 | 281464.7 | 9152 | 9152 | 1.0 | 0 | 117 | 198 | 251 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-18 | 39026.9 | 2439.2 | 11.116 | 0.0 | None | 86.4% | 433.82 |
| load | dm-14 | 39026.9 | 2439.2 | 0.012 | 0.0 | None | 46.0% | 0.46 |
| calibration | dm-18 | 201890.1 | 785.6 | 0.004 | 0.0 | None | 49.3% | 0.74 |
| calibration | dm-14 | 201105.3 | 785.6 | 0.001 | 0.0 | None | 17.9% | 0.2 |
| window-01 | dm-18 | 271378.6 | 1055.9 | 0.003 | 0.0 | None | 64.2% | 0.94 |
| window-01 | dm-14 | 270322.7 | 1055.9 | 0.001 | 0.0 | None | 24.1% | 0.26 |
| window-02 | dm-18 | 271423.5 | 1056.1 | 0.004 | 0.0 | None | 65.9% | 0.99 |
| window-02 | dm-14 | 270372.0 | 1056.1 | 0.001 | 0.0 | None | 25.4% | 0.27 |
| window-03 | dm-18 | 271460.8 | 1056.3 | 0.004 | 0.0 | None | 65.9% | 1.0 |
| window-03 | dm-14 | 270404.6 | 1056.3 | 0.001 | 0.0 | None | 25.5% | 0.28 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 2.0% | 0.0% |
| calibration | 8.0% | 0.0% |
| window-01 | 9.8% | 0.0% |
| window-02 | 9.6% | 0.0% |
| window-03 | 8.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
