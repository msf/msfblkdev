# ycsb-sqlite a on baseline

Result: **PASS**

- device 8 GiB, backing baseline `/dev/benchi/thin`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 99.772, 'device_write_bytes': 13944139776, 'backing_write_bytes': 30902366208, 'filesystem_used_bytes': 6723530752}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.33', '1.60', '0.92'], 'mem_available_kib': 43171640, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f'}}, load average at end ['1.93', '1.84', '1.38']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 11289.2 | 126 | 2568 | 20.3269 | 4 | 77 | 352 | 3450 |
| window-01 | 1458787 | 12022.4 | 9014 | 173562 | 19.2544 | 3 | 75 | 239 | 4195 |
| window-02 | 1491457 | 12052.0 | 9194 | 177052 | 19.2572 | 10 | 75 | 239 | 6497 |
| window-03 | 1495012 | 12081.2 | 9222 | 177518 | 19.2487 | 0 | 74 | 233 | 4575 |
| window-04 | 1493984 | 12037.6 | 9210 | 177378 | 19.2587 | 5 | 75 | 241 | 4331 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| integrity_check_aged | yes |
| record_count_aged | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | dm-25 | 2908.5 | 133.0 | 0.571 | 0.0 | None | 11.4% | 1.66 |
| load | dm-19 | 1468.1 | 294.7 | 0.027 | 0.0 | None | 4.0% | 0.04 |
| calibration | dm-25 | 16912.8 | 63.1 | 0.016 | 0.0 | None | 27.6% | 0.28 |
| calibration | dm-19 | 18808.9 | 1282.2 | 0.005 | 0.0 | None | 8.6% | 0.09 |
| window-01 | dm-25 | 18212.2 | 69.7 | 0.017 | 0.0 | None | 30.7% | 0.31 |
| window-01 | dm-19 | 20897.4 | 1342.8 | 0.005 | 0.0 | None | 10.6% | 0.11 |
| window-02 | dm-25 | 18222.3 | 69.8 | 0.017 | 0.0 | None | 30.9% | 0.31 |
| window-02 | dm-19 | 20913.6 | 1343.7 | 0.005 | 0.0 | None | 10.7% | 0.11 |
| window-03 | dm-25 | 18268.1 | 70.0 | 0.017 | 0.0 | None | 31.0% | 0.31 |
| window-03 | dm-19 | 20946.7 | 1346.5 | 0.005 | 0.0 | None | 10.7% | 0.11 |
| window-04 | dm-25 | 18187.7 | 69.6 | 0.017 | 0.0 | None | 30.5% | 0.3 |
| window-04 | dm-19 | 20865.3 | 1340.9 | 0.005 | 0.0 | None | 10.4% | 0.1 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.3% | 0.0% |
| calibration | 0.4% | 0.0% |
| window-01 | 0.4% | 0.0% |
| window-02 | 0.4% | 0.0% |
| window-03 | 0.4% | 0.0% |
| window-04 | 0.4% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
