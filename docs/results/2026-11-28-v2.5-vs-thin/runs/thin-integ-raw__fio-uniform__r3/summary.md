# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thinfio`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.662, 'device_write_bytes': 8589934592, 'backing_write_bytes': 17403494400}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.16', '1.91', '1.72'], 'mem_available_kib': 51930700, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['4.43', '2.69', '2.00']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 187379.6 | 1024 | 2732 | 2.6682 | 0 | 142 | 502 | 4227 |
| window-01 | 2359296 | 194037.0 | 9216 | 24990 | 2.7117 | 0 | 140 | 514 | 4145 |
| window-02 | 2359296 | 192894.8 | 9216 | 25321 | 2.7476 | 0 | 140 | 578 | 4112 |
| window-03 | 2359296 | 191953.1 | 9216 | 25461 | 2.7627 | 0 | 140 | 537 | 4293 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-26 | 35791.7 | 2237.0 | 11.675 | 0.0 | None | 84.7% | 417.86 |
| load | dm-19 | 25166.6 | 4532.2 | 0.021 | 0.0 | None | 51.6% | 0.52 |
| calibration | dm-26 | 145300.1 | 565.4 | 0.011 | 0.0 | None | 58.0% | 1.63 |
| calibration | dm-19 | 158698.4 | 1508.5 | 0.002 | 0.0 | None | 25.5% | 0.27 |
| window-01 | dm-26 | 186589.2 | 726.0 | 0.011 | 0.0 | None | 71.8% | 2.01 |
| window-01 | dm-19 | 207866.6 | 1968.7 | 0.002 | 0.0 | None | 30.4% | 0.32 |
| window-02 | dm-26 | 186586.7 | 726.0 | 0.011 | 0.0 | None | 72.8% | 2.04 |
| window-02 | dm-19 | 207877.3 | 1994.8 | 0.002 | 0.0 | None | 31.4% | 0.33 |
| window-03 | dm-26 | 186527.9 | 725.8 | 0.011 | 0.0 | None | 72.6% | 2.02 |
| window-03 | dm-19 | 207897.8 | 2005.2 | 0.002 | 0.0 | None | 31.6% | 0.34 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.4% | 0.0% |
| calibration | 8.8% | 0.0% |
| window-01 | 12.0% | 0.0% |
| window-02 | 10.8% | 0.0% |
| window-03 | 10.2% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
