# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thinfio`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.66, 'device_write_bytes': 8589934592, 'backing_write_bytes': 17374998528}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['2.57', '3.00', '2.50'], 'mem_available_kib': 51033532, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['4.00', '3.30', '2.62']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 195047.6 | 1024 | 2767 | 2.7023 | 0 | 142 | 367 | 4227 |
| window-01 | 2359296 | 191656.9 | 9216 | 25102 | 2.7238 | 0 | 140 | 578 | 4227 |
| window-02 | 2359296 | 191641.3 | 9216 | 25298 | 2.7451 | 0 | 142 | 461 | 4227 |
| window-03 | 2359296 | 192234.7 | 9216 | 25132 | 2.727 | 0 | 142 | 420 | 4145 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-26 | 35805.2 | 2237.8 | 12.127 | 0.0 | None | 87.3% | 434.2 |
| load | dm-19 | 22481.8 | 4526.5 | 0.024 | 0.0 | None | 54.4% | 0.55 |
| calibration | dm-26 | 137853.7 | 536.4 | 0.012 | 0.0 | None | 54.1% | 1.68 |
| calibration | dm-19 | 150402.4 | 1449.5 | 0.002 | 0.0 | None | 21.8% | 0.24 |
| window-01 | dm-26 | 186667.9 | 726.3 | 0.011 | 0.0 | None | 72.8% | 1.97 |
| window-01 | dm-19 | 208534.1 | 1978.4 | 0.002 | 0.0 | None | 30.3% | 0.32 |
| window-02 | dm-26 | 186783.6 | 726.8 | 0.01 | 0.0 | None | 73.1% | 1.89 |
| window-02 | dm-19 | 208642.7 | 1995.1 | 0.002 | 0.0 | None | 29.9% | 0.32 |
| window-03 | dm-26 | 186882.9 | 727.2 | 0.011 | 0.0 | None | 74.7% | 2.06 |
| window-03 | dm-19 | 208321.3 | 1983.0 | 0.002 | 0.0 | None | 30.2% | 0.32 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 6.6% | 0.0% |
| window-01 | 10.2% | 0.0% |
| window-02 | 9.8% | 0.0% |
| window-03 | 10.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
