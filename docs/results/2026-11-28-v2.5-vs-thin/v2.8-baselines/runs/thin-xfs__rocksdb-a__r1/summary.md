# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 136.836, 'device_write_bytes': 23912759296, 'backing_write_bytes': 28176007168, 'filesystem_used_bytes': 4492832768}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.97', '1.40', '1.45'], 'mem_available_kib': 50548400, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.58', '1.59', '1.55']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 12054.2 | 180 | 218 | 1.2147 | 4 | 108 | 216 | 822 |
| window-01 | 1015919 | 9724.7 | 19192 | 21172 | 1.1032 | 562 | 126 | 238 | 2463 |
| window-02 | 484442 | 9607.8 | 9642 | 10586 | 1.0979 | 311 | 127 | 240 | 3026 |
| window-03 | 459779 | 9681.9 | 8153 | 9047 | 1.1097 | 247 | 127 | 240 | 2173 |
| window-04 | 516073 | 9640.5 | 10292 | 11295 | 1.0974 | 339 | 126 | 240 | 3064 |
| window-05 | 458880 | 9464.4 | 9668 | 10563 | 1.0926 | 321 | 128 | 241 | 3096 |
| window-06 | 434367 | 9523.1 | 8929 | 9775 | 1.0947 | 286 | 127 | 242 | 3302 |
| window-07 | 445173 | 9592.3 | 8992 | 9857 | 1.0963 | 296 | 127 | 240 | 3014 |
| window-08 | 453089 | 9452.6 | 10078 | 10962 | 1.0877 | 348 | 127 | 242 | 3511 |
| window-09 | 411426 | 9563.9 | 8209 | 9012 | 1.0978 | 265 | 127 | 241 | 2961 |
| window-10 | 458653 | 9655.7 | 8095 | 8987 | 1.1102 | 242 | 126 | 241 | 2114 |
| window-11 | 518482 | 9576.0 | 10302 | 11312 | 1.098 | 336 | 127 | 241 | 3081 |
| window-12 | 460582 | 9512.2 | 10041 | 10940 | 1.0895 | 340 | 127 | 241 | 3539 |
| window-13 | 419765 | 9673.8 | 7588 | 8404 | 1.1075 | 237 | 127 | 241 | 2159 |
| window-14 | 506268 | 9545.7 | 10539 | 11528 | 1.0938 | 369 | 127 | 240 | 3090 |
| window-15 | 439611 | 9512.7 | 9697 | 10553 | 1.0883 | 333 | 127 | 242 | 3829 |
| window-16 | 414901 | 9622.6 | 7752 | 8560 | 1.1042 | 240 | 127 | 241 | 2182 |
| window-17 | 489794 | 9565.0 | 10103 | 11058 | 1.0946 | 332 | 127 | 244 | 3139 |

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
| load | dm-17 | 30560.9 | 160.0 | 0.519 | 0.0 | None | 24.3% | 15.9 |
| load | dm-14 | 23657.2 | 188.6 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| calibration | dm-17 | 18503.4 | 81.8 | 0.315 | 0.0 | None | 15.6% | 5.83 |
| calibration | dm-14 | 14264.2 | 99.3 | 0.002 | 0.0 | None | 2.4% | 0.02 |
| window-01 | dm-17 | 20339.3 | 174.0 | 1.096 | 0.0 | None | 20.0% | 22.41 |
| window-01 | dm-14 | 16012.1 | 192.0 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-02 | dm-17 | 20223.9 | 181.2 | 1.119 | 0.0 | None | 19.9% | 22.79 |
| window-02 | dm-14 | 15953.7 | 199.0 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-03 | dm-17 | 19961.1 | 162.0 | 0.989 | 0.0 | None | 19.7% | 19.84 |
| window-03 | dm-14 | 15679.6 | 179.7 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| window-04 | dm-17 | 20249.2 | 182.3 | 1.151 | 0.0 | None | 20.2% | 23.47 |
| window-04 | dm-14 | 15977.0 | 200.0 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-05 | dm-17 | 20042.3 | 188.4 | 1.247 | 0.0 | None | 20.3% | 25.15 |
| window-05 | dm-14 | 15845.2 | 205.8 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| window-06 | dm-17 | 20129.2 | 185.5 | 1.196 | 0.0 | None | 19.8% | 24.21 |
| window-06 | dm-14 | 15899.4 | 203.1 | 0.002 | 0.0 | None | 3.9% | 0.04 |
| window-07 | dm-17 | 20169.8 | 183.3 | 1.19 | 0.0 | None | 20.2% | 24.13 |
| window-07 | dm-14 | 15921.5 | 201.0 | 0.002 | 0.0 | None | 4.0% | 0.04 |
| window-08 | dm-17 | 20193.5 | 198.8 | 1.369 | 0.0 | None | 20.2% | 27.85 |
| window-08 | dm-14 | 16000.1 | 216.2 | 0.002 | 0.0 | None | 4.2% | 0.04 |
| window-09 | dm-17 | 20047.2 | 179.9 | 1.165 | 0.0 | None | 19.6% | 23.49 |
| window-09 | dm-14 | 15815.5 | 197.5 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-10 | dm-17 | 19930.9 | 161.1 | 0.99 | 0.0 | None | 19.1% | 19.85 |
| window-10 | dm-14 | 15653.4 | 178.8 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| window-11 | dm-17 | 20047.5 | 179.5 | 1.106 | 0.0 | None | 20.1% | 22.29 |
| window-11 | dm-14 | 15814.0 | 197.1 | 0.002 | 0.0 | None | 6.4% | 0.04 |
| window-12 | dm-17 | 20245.1 | 195.8 | 1.3 | 0.0 | None | 20.8% | 26.46 |
| window-12 | dm-14 | 16027.0 | 213.3 | 0.002 | 0.0 | None | 4.0% | 0.04 |
| window-13 | dm-17 | 20039.7 | 165.5 | 0.991 | 0.0 | None | 19.6% | 19.98 |
| window-13 | dm-14 | 15752.8 | 183.3 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-14 | dm-17 | 20202.1 | 187.7 | 1.257 | 0.0 | None | 20.7% | 25.55 |
| window-14 | dm-14 | 15963.0 | 205.3 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| window-15 | dm-17 | 20276.1 | 198.4 | 1.302 | 0.0 | None | 20.3% | 26.55 |
| window-15 | dm-14 | 16060.7 | 215.9 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| window-16 | dm-17 | 20053.1 | 170.1 | 1.133 | 0.0 | None | 20.0% | 22.84 |
| window-16 | dm-14 | 15780.9 | 187.8 | 0.002 | 0.0 | None | 3.7% | 0.04 |
| window-17 | dm-17 | 20209.8 | 186.4 | 1.213 | 0.0 | None | 20.5% | 24.65 |
| window-17 | dm-14 | 15963.6 | 204.1 | 0.002 | 0.0 | None | 3.9% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.4% | 0.0% |
| calibration | 1.0% | 0.0% |
| window-01 | 1.2% | 0.0% |
| window-02 | 1.2% | 0.0% |
| window-03 | 1.1% | 0.0% |
| window-04 | 1.1% | 0.0% |
| window-05 | 1.1% | 0.0% |
| window-06 | 1.2% | 0.0% |
| window-07 | 1.1% | 0.0% |
| window-08 | 1.1% | 0.0% |
| window-09 | 1.1% | 0.0% |
| window-10 | 1.1% | 0.0% |
| window-11 | 1.1% | 0.0% |
| window-12 | 1.2% | 0.0% |
| window-13 | 1.2% | 0.0% |
| window-14 | 1.2% | 0.0% |
| window-15 | 1.2% | 0.0% |
| window-16 | 1.1% | 0.0% |
| window-17 | 1.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
