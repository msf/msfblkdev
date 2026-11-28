# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 190.648, 'device_write_bytes': 26644090880, 'backing_write_bytes': 484552634368, 'filesystem_used_bytes': 4492869632}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.12', '1.65', '1.34'], 'mem_available_kib': 49206300, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.95', '2.13', '1.79']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9674.2 | 180 | 4288 | 23.8046 | 4 | 142 | 605 | 817 |
| window-01 | 1023068 | 7711.9 | 19234 | 241204 | 12.5401 | 556 | 163 | 634 | 2733 |
| window-02 | 490188 | 7620.3 | 9882 | 116761 | 11.8152 | 313 | 165 | 639 | 3913 |
| window-03 | 457138 | 7649.6 | 7995 | 106335 | 13.2993 | 242 | 167 | 641 | 2039 |
| window-04 | 526915 | 7647.0 | 10744 | 125478 | 11.6789 | 348 | 165 | 637 | 3847 |
| window-05 | 451975 | 7561.8 | 9436 | 108390 | 11.4862 | 310 | 165 | 638 | 4689 |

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
| load | dm-25 | 22385.3 | 129.4 | 1.073 | 0.0 | None | 45.0% | 24.05 |
| load | dm-19 | 23746.1 | 2352.5 | 0.008 | 0.0 | None | 18.2% | 0.18 |
| calibration | dm-25 | 15636.9 | 69.1 | 0.611 | 0.0 | None | 34.0% | 9.57 |
| calibration | dm-19 | 16868.4 | 1645.3 | 0.008 | 0.0 | None | 13.1% | 0.13 |
| window-01 | dm-25 | 16286.9 | 138.8 | 2.296 | 0.0 | None | 37.1% | 37.5 |
| window-01 | dm-19 | 16835.8 | 1740.1 | 0.009 | 0.0 | None | 14.7% | 0.15 |
| window-02 | dm-25 | 16224.3 | 147.0 | 2.334 | 0.0 | None | 37.5% | 38.0 |
| window-02 | dm-19 | 16647.0 | 1736.8 | 0.009 | 0.0 | None | 14.8% | 0.15 |
| window-03 | dm-25 | 15907.2 | 127.5 | 2.001 | 0.0 | None | 36.6% | 31.93 |
| window-03 | dm-19 | 16512.2 | 1696.2 | 0.009 | 0.0 | None | 14.4% | 0.14 |
| window-04 | dm-25 | 16227.7 | 148.8 | 2.545 | 0.0 | None | 37.3% | 41.42 |
| window-04 | dm-19 | 16632.9 | 1737.8 | 0.009 | 0.0 | None | 14.9% | 0.15 |
| window-05 | dm-25 | 16202.4 | 151.1 | 2.657 | 0.0 | None | 37.2% | 43.17 |
| window-05 | dm-19 | 16571.5 | 1736.1 | 0.009 | 0.0 | None | 14.8% | 0.15 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.6% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.7% | 0.0% |
| window-04 | 0.7% | 0.0% |
| window-05 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
