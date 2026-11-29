# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/bench/thin`, 9152 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 136.424, 'device_write_bytes': 24315854848, 'backing_write_bytes': 28580020224, 'filesystem_used_bytes': 4492865536}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.80', '1.20', '1.68'], 'mem_available_kib': 50665344, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['1.51', '1.54', '1.60']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 12363.4 | 180 | 218 | 1.2147 | 4 | 106 | 211 | 568 |
| window-01 | 1015897 | 10603.4 | 14552 | 16530 | 1.1359 | 382 | 117 | 234 | 1167 |
| window-02 | 638886 | 10418.0 | 10053 | 11295 | 1.1235 | 301 | 119 | 238 | 1599 |
| window-03 | 581607 | 10390.8 | 8966 | 10096 | 1.126 | 267 | 119 | 238 | 1505 |
| window-04 | 593671 | 10131.9 | 10055 | 11207 | 1.1145 | 312 | 121 | 241 | 2371 |
| window-05 | 540318 | 10395.5 | 8162 | 9213 | 1.1288 | 248 | 119 | 239 | 1614 |
| window-06 | 605824 | 10375.9 | 10727 | 11906 | 1.1098 | 350 | 117 | 237 | 2775 |
| window-07 | 516826 | 10401.2 | 8399 | 9403 | 1.1195 | 261 | 119 | 238 | 2083 |
| window-08 | 563096 | 10449.8 | 8910 | 10006 | 1.123 | 277 | 118 | 237 | 1549 |
| window-09 | 578350 | 10437.8 | 9505 | 10630 | 1.1184 | 307 | 118 | 236 | 2050 |
| window-10 | 556854 | 10393.6 | 8396 | 9478 | 1.1289 | 251 | 119 | 237 | 1681 |
| window-11 | 606971 | 10455.8 | 9882 | 11064 | 1.1196 | 298 | 118 | 235 | 2111 |
| window-12 | 562100 | 10347.7 | 9383 | 10479 | 1.1168 | 284 | 119 | 239 | 1891 |
| window-13 | 548244 | 10384.2 | 9451 | 10519 | 1.113 | 320 | 118 | 236 | 2027 |
| window-14 | 530875 | 9813.7 | 8200 | 9235 | 1.1263 | 242 | 126 | 246 | 1598 |
| window-15 | 592491 | 10359.8 | 10069 | 11221 | 1.1144 | 339 | 119 | 238 | 2200 |
| window-16 | 538522 | 10472.8 | 8046 | 9094 | 1.1303 | 231 | 118 | 236 | 1357 |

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
| load | dm-17 | 30695.4 | 163.2 | 0.521 | 0.0 | None | 24.5% | 16.04 |
| load | dm-14 | 23771.3 | 191.8 | 0.002 | 0.0 | None | 4.1% | 0.04 |
| calibration | dm-17 | 18917.3 | 83.6 | 0.298 | 0.0 | None | 16.4% | 5.64 |
| calibration | dm-14 | 14583.2 | 101.6 | 0.001 | 0.0 | None | 2.2% | 0.02 |
| window-01 | dm-17 | 21342.5 | 143.2 | 0.684 | 0.0 | None | 20.0% | 14.68 |
| window-01 | dm-14 | 16646.3 | 162.7 | 0.002 | 0.0 | None | 3.2% | 0.03 |
| window-02 | dm-17 | 21176.7 | 154.8 | 0.809 | 0.0 | None | 19.9% | 17.23 |
| window-02 | dm-14 | 16567.2 | 173.9 | 0.002 | 0.0 | None | 3.5% | 0.03 |
| window-03 | dm-17 | 21029.5 | 150.9 | 0.783 | 0.0 | None | 19.8% | 16.58 |
| window-03 | dm-14 | 16441.0 | 169.9 | 0.002 | 0.0 | None | 3.4% | 0.03 |
| window-04 | dm-17 | 20696.3 | 161.7 | 0.892 | 0.0 | None | 19.4% | 18.57 |
| window-04 | dm-14 | 16232.7 | 180.3 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| window-05 | dm-17 | 21067.1 | 148.3 | 0.74 | 0.0 | None | 19.9% | 15.69 |
| window-05 | dm-14 | 16459.2 | 167.5 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| window-06 | dm-17 | 21353.9 | 173.2 | 0.925 | 0.0 | None | 20.4% | 19.88 |
| window-06 | dm-14 | 16773.3 | 192.2 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-07 | dm-17 | 21147.8 | 159.1 | 0.842 | 0.0 | None | 20.0% | 17.89 |
| window-07 | dm-14 | 16562.7 | 178.2 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-08 | dm-17 | 21187.5 | 155.5 | 0.825 | 0.0 | None | 20.3% | 17.61 |
| window-08 | dm-14 | 16577.9 | 174.6 | 0.002 | 0.0 | None | 3.5% | 0.04 |
| window-09 | dm-17 | 21310.2 | 161.8 | 0.848 | 0.0 | None | 20.6% | 18.18 |
| window-09 | dm-14 | 16695.5 | 180.9 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-10 | dm-17 | 20964.8 | 147.5 | 0.726 | 0.0 | None | 20.0% | 15.3 |
| window-10 | dm-14 | 16379.0 | 166.6 | 0.002 | 0.0 | None | 3.2% | 0.03 |
| window-11 | dm-17 | 21280.6 | 160.1 | 0.811 | 0.0 | None | 20.4% | 17.36 |
| window-11 | dm-14 | 16666.6 | 179.3 | 0.002 | 0.0 | None | 3.5% | 0.03 |
| window-12 | dm-17 | 21196.5 | 162.7 | 0.859 | 0.0 | None | 20.1% | 18.34 |
| window-12 | dm-14 | 16613.6 | 181.8 | 0.002 | 0.0 | None | 3.7% | 0.04 |
| window-13 | dm-17 | 21349.8 | 168.8 | 0.905 | 0.0 | None | 20.6% | 19.46 |
| window-13 | dm-14 | 16752.8 | 187.9 | 0.002 | 0.0 | None | 3.8% | 0.04 |
| window-14 | dm-17 | 19951.2 | 143.0 | 0.815 | 0.0 | None | 18.4% | 16.37 |
| window-14 | dm-14 | 15597.2 | 161.1 | 0.002 | 0.0 | None | 3.4% | 0.03 |
| window-15 | dm-17 | 21252.9 | 166.2 | 0.891 | 0.0 | None | 20.4% | 19.07 |
| window-15 | dm-14 | 16669.4 | 185.2 | 0.002 | 0.0 | None | 3.6% | 0.04 |
| window-16 | dm-17 | 21191.2 | 147.7 | 0.744 | 0.0 | None | 19.9% | 15.87 |
| window-16 | dm-14 | 16550.0 | 166.9 | 0.002 | 0.0 | None | 3.4% | 0.03 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.4% | 0.0% |
| calibration | 1.2% | 0.0% |
| window-01 | 1.1% | 0.0% |
| window-02 | 1.2% | 0.0% |
| window-03 | 1.2% | 0.0% |
| window-04 | 1.2% | 0.0% |
| window-05 | 1.1% | 0.0% |
| window-06 | 1.2% | 0.0% |
| window-07 | 1.2% | 0.0% |
| window-08 | 1.2% | 0.0% |
| window-09 | 1.2% | 0.0% |
| window-10 | 1.1% | 0.0% |
| window-11 | 1.1% | 0.0% |
| window-12 | 1.2% | 0.0% |
| window-13 | 1.2% | 0.0% |
| window-14 | 1.2% | 0.0% |
| window-15 | 1.2% | 0.0% |
| window-16 | 1.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
