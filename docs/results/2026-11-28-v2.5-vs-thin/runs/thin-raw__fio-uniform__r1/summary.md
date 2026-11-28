# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thinfio`, 9152 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.208, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8589934592}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.87', '1.70', '0.90'], 'mem_available_kib': 43020200, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['2.01', '1.75', '0.94']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 293554.3 | 1024 | 1024 | 1.0 | 0 | 111 | 194 | 272 |
| window-01 | 2342912 | 299605.1 | 9152 | 9152 | 1.0 | 0 | 110 | 181 | 230 |
| window-02 | 2342912 | 301068.1 | 9152 | 9152 | 1.0 | 0 | 111 | 177 | 224 |
| window-03 | 2342912 | 296984.7 | 9152 | 9152 | 1.0 | 0 | 112 | 181 | 226 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-18 | 40855.2 | 2553.5 | 10.208 | 0.0 | None | 83.0% | 417.06 |
| load | dm-14 | 40855.2 | 2553.5 | 0.011 | 0.0 | None | 43.4% | 0.43 |
| calibration | dm-18 | 201794.5 | 785.2 | 0.003 | 0.0 | None | 47.4% | 0.7 |
| calibration | dm-14 | 201010.1 | 785.2 | 0.001 | 0.0 | None | 17.5% | 0.19 |
| window-01 | dm-18 | 288081.0 | 1120.9 | 0.004 | 0.0 | None | 66.4% | 1.03 |
| window-01 | dm-14 | 286960.2 | 1120.9 | 0.001 | 0.0 | None | 27.1% | 0.3 |
| window-02 | dm-18 | 288124.1 | 1121.1 | 0.004 | 0.0 | None | 66.9% | 1.04 |
| window-02 | dm-14 | 287003.1 | 1121.1 | 0.001 | 0.0 | None | 28.0% | 0.3 |
| window-03 | dm-18 | 282846.7 | 1100.6 | 0.004 | 0.0 | None | 65.7% | 1.02 |
| window-03 | dm-14 | 281746.3 | 1100.6 | 0.001 | 0.0 | None | 27.9% | 0.31 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 7.8% | 0.0% |
| window-01 | 10.4% | 0.0% |
| window-02 | 11.6% | 0.0% |
| window-03 | 11.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
