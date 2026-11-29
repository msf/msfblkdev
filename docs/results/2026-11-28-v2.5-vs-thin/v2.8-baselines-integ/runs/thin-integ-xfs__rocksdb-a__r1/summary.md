# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 187.746, 'device_write_bytes': 23912964096, 'backing_write_bytes': 481808805888, 'filesystem_used_bytes': 4492836864}
- environment {'commit': 'v2.7-17-gf837c93', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.78', '1.08', '1.28'], 'mem_available_kib': 50525948, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['2.23', '2.10', '1.87']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9684.3 | 180 | 4289 | 23.8054 | 4 | 143 | 605 | 804 |
| window-01 | 1023024 | 7842.6 | 19234 | 241194 | 12.5396 | 562 | 162 | 627 | 2976 |
| window-02 | 490171 | 7679.3 | 9881 | 116756 | 11.8154 | 321 | 164 | 637 | 5129 |
| window-03 | 457148 | 7798.5 | 7995 | 106342 | 13.3002 | 243 | 164 | 631 | 2838 |
| window-04 | 526929 | 7664.4 | 10744 | 125492 | 11.68 | 349 | 165 | 635 | 5635 |
| window-05 | 451978 | 7659.3 | 9436 | 108380 | 11.4851 | 311 | 164 | 637 | 5702 |
| window-06 | 441410 | 7683.8 | 8331 | 103921 | 12.4734 | 264 | 165 | 635 | 3444 |
| window-07 | 488273 | 7717.4 | 9726 | 115928 | 11.9194 | 316 | 164 | 635 | 5063 |
| window-08 | 462666 | 7597.6 | 9759 | 111194 | 11.3932 | 315 | 165 | 637 | 5778 |
| window-09 | 436888 | 7690.2 | 8472 | 103446 | 12.2095 | 271 | 164 | 637 | 4361 |
| window-10 | 475224 | 7688.4 | 9559 | 113120 | 11.8335 | 313 | 164 | 635 | 5626 |
| window-11 | 458157 | 7564.1 | 10053 | 110788 | 11.0202 | 339 | 165 | 637 | 7017 |
| window-12 | 420004 | 7737.9 | 7681 | 98558 | 12.8299 | 245 | 164 | 633 | 3307 |
| window-13 | 503877 | 7659.9 | 10825 | 121415 | 11.2155 | 367 | 164 | 635 | 5905 |
| window-14 | 428953 | 7723.3 | 7950 | 100959 | 12.699 | 248 | 164 | 632 | 2916 |
| window-15 | 497250 | 7709.9 | 10326 | 119101 | 11.5337 | 345 | 163 | 632 | 5837 |
| window-16 | 443783 | 7654.9 | 9321 | 106619 | 11.4384 | 316 | 164 | 634 | 5642 |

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
| load | dm-25 | 22500.5 | 117.8 | 1.147 | 0.0 | None | 45.3% | 25.85 |
| load | dm-19 | 24071.0 | 2373.9 | 0.008 | 0.0 | None | 18.3% | 0.18 |
| calibration | dm-25 | 15642.4 | 69.1 | 0.699 | 0.0 | None | 33.1% | 10.93 |
| calibration | dm-19 | 16888.1 | 1646.0 | 0.008 | 0.0 | None | 13.1% | 0.13 |
| window-01 | dm-25 | 16557.3 | 141.1 | 2.343 | 0.0 | None | 37.3% | 38.9 |
| window-01 | dm-19 | 17098.7 | 1769.0 | 0.008 | 0.0 | None | 14.6% | 0.15 |
| window-02 | dm-25 | 16335.4 | 148.0 | 2.354 | 0.0 | None | 37.1% | 38.55 |
| window-02 | dm-19 | 16758.2 | 1748.7 | 0.009 | 0.0 | None | 14.8% | 0.15 |
| window-03 | dm-25 | 16207.2 | 129.9 | 1.994 | 0.0 | None | 36.2% | 32.4 |
| window-03 | dm-19 | 16820.5 | 1728.3 | 0.008 | 0.0 | None | 14.4% | 0.14 |
| window-04 | dm-25 | 16262.1 | 149.1 | 2.515 | 0.0 | None | 37.3% | 40.99 |
| window-04 | dm-19 | 16676.5 | 1741.6 | 0.009 | 0.0 | None | 14.8% | 0.15 |
| window-05 | dm-25 | 16408.6 | 153.1 | 2.573 | 0.0 | None | 37.8% | 42.34 |
| window-05 | dm-19 | 16771.3 | 1758.0 | 0.009 | 0.0 | None | 14.9% | 0.15 |
| window-06 | dm-25 | 16140.1 | 138.3 | 2.277 | 0.0 | None | 36.6% | 36.84 |
| window-06 | dm-19 | 16664.4 | 1724.7 | 0.008 | 0.0 | None | 14.4% | 0.14 |
| window-07 | dm-25 | 16354.6 | 146.8 | 2.477 | 0.0 | None | 37.2% | 40.6 |
| window-07 | dm-19 | 16795.9 | 1750.2 | 0.009 | 0.0 | None | 14.9% | 0.15 |
| window-08 | dm-25 | 16241.7 | 152.8 | 2.618 | 0.0 | None | 37.4% | 42.61 |
| window-08 | dm-19 | 16613.1 | 1741.0 | 0.008 | 0.0 | None | 14.3% | 0.14 |
| window-09 | dm-25 | 16293.4 | 142.7 | 2.264 | 0.0 | None | 36.9% | 36.98 |
| window-09 | dm-19 | 16784.0 | 1742.2 | 0.008 | 0.0 | None | 14.4% | 0.14 |
| window-10 | dm-25 | 16342.9 | 147.8 | 2.528 | 0.0 | None | 37.3% | 41.41 |
| window-10 | dm-19 | 16770.8 | 1749.3 | 0.009 | 0.0 | None | 14.7% | 0.15 |
| window-11 | dm-25 | 16289.3 | 158.6 | 2.665 | 0.0 | None | 37.4% | 43.51 |
| window-11 | dm-19 | 16582.9 | 1748.1 | 0.009 | 0.0 | None | 14.7% | 0.15 |
| window-12 | dm-25 | 16201.3 | 134.8 | 2.123 | 0.0 | None | 36.7% | 34.47 |
| window-12 | dm-19 | 16757.3 | 1729.6 | 0.008 | 0.0 | None | 14.4% | 0.14 |
| window-13 | dm-25 | 16423.0 | 157.1 | 2.683 | 0.0 | None | 37.7% | 44.19 |
| window-13 | dm-19 | 16771.4 | 1761.4 | 0.009 | 0.0 | None | 14.8% | 0.15 |
| window-14 | dm-25 | 16263.5 | 136.8 | 2.162 | 0.0 | None | 36.8% | 35.24 |
| window-14 | dm-19 | 16812.0 | 1736.8 | 0.008 | 0.0 | None | 14.2% | 0.14 |
| window-15 | dm-25 | 16497.8 | 153.3 | 2.515 | 0.0 | None | 37.4% | 41.6 |
| window-15 | dm-19 | 16886.8 | 1767.7 | 0.009 | 0.0 | None | 14.8% | 0.15 |
| window-16 | dm-25 | 16425.8 | 153.9 | 2.5 | 0.0 | None | 37.8% | 41.16 |
| window-16 | dm-19 | 16808.3 | 1760.6 | 0.009 | 0.0 | None | 15.3% | 0.15 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.3% | 0.0% |
| calibration | 1.2% | 0.0% |
| window-01 | 1.6% | 0.0% |
| window-02 | 1.7% | 0.0% |
| window-03 | 1.4% | 0.0% |
| window-04 | 1.6% | 0.0% |
| window-05 | 1.6% | 0.0% |
| window-06 | 1.6% | 0.0% |
| window-07 | 1.6% | 0.0% |
| window-08 | 1.5% | 0.0% |
| window-09 | 1.4% | 0.0% |
| window-10 | 1.5% | 0.0% |
| window-11 | 1.6% | 0.0% |
| window-12 | 1.6% | 0.0% |
| window-13 | 1.6% | 0.0% |
| window-14 | 1.5% | 0.0% |
| window-15 | 1.5% | 0.0% |
| window-16 | 1.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
