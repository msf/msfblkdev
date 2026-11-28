# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 133.186, 'device_write_bytes': 23912689664, 'backing_write_bytes': 28178886656, 'filesystem_used_bytes': 4492832768}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['2.47', '2.39', '1.92'], 'mem_available_kib': 51927640, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.97', '2.21', '1.98']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 12411.8 | 180 | 218 | 1.2147 | 3 | 104 | 212 | 657 |
| window-01 | 1015963 | 10011.1 | 19192 | 21173 | 1.1032 | 553 | 120 | 238 | 2145 |
| window-02 | 484467 | 9929.6 | 9733 | 10677 | 1.097 | 306 | 119 | 237 | 2852 |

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
| load | dm-17 | 31342.2 | 164.1 | 0.508 | 0.0 | None | 23.7% | 15.95 |
| load | dm-14 | 24262.3 | 193.4 | 0.001 | 0.0 | None | 3.9% | 0.04 |
| calibration | dm-17 | 18909.5 | 83.6 | 0.275 | 0.0 | None | 15.2% | 5.2 |
| calibration | dm-14 | 14577.0 | 101.5 | 0.001 | 0.0 | None | 1.7% | 0.02 |
| window-01 | dm-17 | 20898.1 | 178.8 | 1.06 | 0.0 | None | 19.7% | 22.28 |
| window-01 | dm-14 | 16452.0 | 197.3 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-02 | dm-17 | 20869.5 | 188.5 | 1.102 | 0.0 | None | 19.6% | 23.2 |
| window-02 | dm-14 | 16469.0 | 206.8 | 0.002 | 0.0 | None | 3.7% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 0.7% | 0.0% |
| window-02 | 0.7% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
