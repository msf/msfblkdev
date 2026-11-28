# ycsb-rocksdb a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 191.6, 'device_write_bytes': 23913123840, 'backing_write_bytes': 481823985664, 'filesystem_used_bytes': 4492869632}
- environment {'commit': 'v2.6-0-g5a32d00', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['2.05', '3.08', '3.31'], 'mem_available_kib': 49977248, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e'}}, load average at end ['2.33', '3.06', '3.32']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9146.5 | 180 | 4286 | 23.774 | 4 | 147 | 637 | 1443 |
| window-01 | 1022292 | 7499.0 | 19230 | 241048 | 12.5348 | 561 | 164 | 652 | 4035 |
| window-02 | 489927 | 7515.8 | 9875 | 116713 | 11.8191 | 321 | 166 | 645 | 5336 |
| window-03 | 457232 | 7043.6 | 7993 | 106352 | 13.3041 | 243 | 174 | 657 | 3276 |
| window-04 | 527133 | 7511.9 | 10820 | 125677 | 11.6145 | 353 | 166 | 644 | 4595 |
| window-05 | 448958 | 7523.0 | 9415 | 107747 | 11.4435 | 312 | 165 | 644 | 5870 |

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
| load | dm-25 | 22023.4 | 115.3 | 1.072 | 0.0 | None | 45.2% | 23.64 |
| load | dm-19 | 23594.1 | 2323.6 | 0.008 | 0.0 | None | 18.6% | 0.19 |
| calibration | dm-25 | 15077.1 | 66.7 | 0.528 | 0.0 | None | 34.2% | 7.97 |
| calibration | dm-19 | 16282.9 | 1584.5 | 0.008 | 0.0 | None | 13.5% | 0.13 |
| window-01 | dm-25 | 15859.2 | 135.2 | 2.315 | 0.0 | None | 36.7% | 36.79 |
| window-01 | dm-19 | 16403.3 | 1694.5 | 0.009 | 0.0 | None | 14.7% | 0.15 |
| window-02 | dm-25 | 16016.7 | 145.1 | 2.363 | 0.0 | None | 36.8% | 37.94 |
| window-02 | dm-19 | 16444.2 | 1714.9 | 0.009 | 0.0 | None | 14.7% | 0.15 |
| window-03 | dm-25 | 14686.1 | 117.7 | 2.025 | 0.0 | None | 33.6% | 29.8 |
| window-03 | dm-19 | 15250.0 | 1566.1 | 0.009 | 0.0 | None | 13.6% | 0.14 |
| window-04 | dm-25 | 15957.8 | 147.2 | 2.546 | 0.0 | None | 36.6% | 40.73 |
| window-04 | dm-19 | 16341.4 | 1709.1 | 0.009 | 0.0 | None | 14.6% | 0.15 |
| window-05 | dm-25 | 16137.1 | 151.1 | 2.584 | 0.0 | None | 37.0% | 41.8 |
| window-05 | dm-19 | 16496.6 | 1729.4 | 0.009 | 0.0 | None | 14.8% | 0.15 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.3% | 0.0% |
| calibration | 1.8% | 0.0% |
| window-01 | 1.6% | 0.0% |
| window-02 | 0.9% | 0.0% |
| window-03 | 0.9% | 0.0% |
| window-04 | 0.8% | 0.0% |
| window-05 | 0.8% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
