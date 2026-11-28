# fio uniform on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thinfio`, 9216 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 3.862, 'device_write_bytes': 8589934592, 'backing_write_bytes': 17382772736}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.97', '1.70', '1.98'], 'mem_available_kib': 51553380, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935'}}, load average at end ['2.65', '2.05', '2.08']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 189959.4 | 1024 | 2702 | 2.6391 | 0 | 138 | 602 | 4227 |
| window-01 | 2359296 | 192863.2 | 9216 | 25061 | 2.7194 | 0 | 140 | 578 | 4227 |
| window-02 | 2359296 | 194806.0 | 9216 | 25473 | 2.7641 | 0 | 138 | 553 | 4293 |
| window-03 | 2359296 | 192816.0 | 9216 | 25214 | 2.736 | 0 | 140 | 618 | 4178 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-26 | 33940.0 | 2121.2 | 12.807 | 0.0 | None | 87.3% | 434.67 |
| load | dm-19 | 19488.7 | 4292.6 | 0.026 | 0.0 | None | 51.1% | 0.51 |
| calibration | dm-26 | 145573.4 | 566.4 | 0.012 | 0.0 | None | 57.6% | 1.74 |
| calibration | dm-19 | 157815.3 | 1494.9 | 0.002 | 0.0 | None | 25.0% | 0.26 |
| window-01 | dm-26 | 186692.9 | 726.4 | 0.011 | 0.0 | None | 72.8% | 2.04 |
| window-01 | dm-19 | 208425.8 | 1975.4 | 0.002 | 0.0 | None | 30.5% | 0.32 |
| window-02 | dm-26 | 186596.0 | 726.1 | 0.011 | 0.0 | None | 71.8% | 2.08 |
| window-02 | dm-19 | 208389.7 | 2006.9 | 0.002 | 0.0 | None | 30.8% | 0.33 |
| window-03 | dm-26 | 186601.1 | 726.1 | 0.011 | 0.0 | None | 71.7% | 2.03 |
| window-03 | dm-19 | 208036.1 | 1986.5 | 0.002 | 0.0 | None | 31.6% | 0.33 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 7.5% | 0.0% |
| window-01 | 11.8% | 0.0% |
| window-02 | 11.6% | 0.0% |
| window-03 | 11.0% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
