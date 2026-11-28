# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 202.013, 'device_write_bytes': 23912787968, 'backing_write_bytes': 33986121728, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.5-3-g9dedc2b', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['3.21', '3.80', '3.50'], 'mem_available_kib': 51000020, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/rust/target/profiling/block-storage-ublk': '719b88c6395597211354e19f0b0febb11a85d866a5096d76f36aefb31b262689', '/home/miguel/play/msfblkdev/rust/target/profiling/blkctl': '619ada4750ae8b54af3b3b34bceca1c2d627b3480bf06a870d69462325f3dea9'}}, load average at end ['2.50', '3.84', '3.75']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8719.5 | 180 | 441 | 2.4507 | 508 | 171 | 306 | 1136 |
| window-01 | 1023068 | 7048.5 | 19234 | 24991 | 1.2993 | 117497 | 189 | 330 | 9378 |
| window-02 | 490194 | 6855.7 | 9881 | 13155 | 1.3313 | 60926 | 193 | 340 | 9535 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| consistency_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| consistency_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 417884 | 38.3% | 1.2% | 60.5% | 30524.2 | 218.5 |
| load | iou-wrk-417884 | 417896 | 5.1% | 0.0% | 94.9% | 10150.5 | 7.8 |
| calibration | block-storage-u | 417884 | 29.9% | 0.9% | 69.2% | 21274.0 | 150.7 |
| calibration | iou-wrk-417884 | 417896 | 4.8% | 0.0% | 95.2% | 7037.4 | 3.2 |
| calibration | block-storage-c | 417875 | 2.9% | 0.0% | 97.1% | 243.6 | 0.0 |
| calibration | iou-wrk-417875 | 421930 | 2.2% | 0.1% | 97.7% | 118.1 | 5.3 |
| window-01 | block-storage-u | 417884 | 31.8% | 0.9% | 67.4% | 20713.9 | 169.3 |
| window-01 | iou-wrk-417884 | 417896 | 5.3% | 0.0% | 94.7% | 6867.7 | 5.8 |
| window-01 | block-storage-c | 417875 | 1.1% | 0.0% | 98.9% | 64.3 | 0.8 |
| window-02 | block-storage-u | 417884 | 31.7% | 0.8% | 67.5% | 20144.6 | 167.0 |
| window-02 | iou-wrk-417884 | 417896 | 5.4% | 0.0% | 94.5% | 6678.5 | 5.9 |
| window-02 | block-storage-c | 417875 | 1.4% | 0.0% | 98.6% | 94.3 | 0.8 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb0 | 15505.3 | 109.8 | 0.097 | 10095.6 | 0.038 | 49.2% | 1.96 |
| load | dm-10 | 10614.2 | 156.0 | 0.004 | 0.0 | None | 4.1% | 0.05 |
| calibration | ublkb0 | 10614.9 | 63.1 | 0.055 | 6979.2 | 0.041 | 36.7% | 0.88 |
| calibration | dm-10 | 7371.0 | 154.2 | 0.004 | 0.0 | None | 4.9% | 0.06 |
| window-01 | ublkb0 | 10850.2 | 127.3 | 0.195 | 6786.0 | 0.044 | 41.7% | 2.58 |
| window-01 | dm-10 | 7742.9 | 165.5 | 0.004 | 0.0 | None | 4.0% | 0.04 |
| window-02 | ublkb0 | 10606.8 | 132.8 | 0.221 | 6587.3 | 0.045 | 40.7% | 2.8 |
| window-02 | dm-10 | 7612.0 | 176.8 | 0.005 | 0.0 | None | 4.3% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.7% | 0.0% |
| calibration | 0.5% | 0.0% |
| window-01 | 1.2% | 0.0% |
| window-02 | 0.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
