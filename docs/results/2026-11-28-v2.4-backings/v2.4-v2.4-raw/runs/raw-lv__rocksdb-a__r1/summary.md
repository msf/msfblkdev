# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 202.046, 'device_write_bytes': 23912550400, 'backing_write_bytes': 34058657792, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.88', '1.55', '1.66'], 'mem_available_kib': 50350852, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.68', '1.80', '1.79']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 8733.9 | 180 | 344 | 1.9101 | 508 | 173 | 277 | 892 |
| window-01 | 1023068 | 7046.1 | 19234 | 25036 | 1.3017 | 117497 | 192 | 292 | 9552 |
| window-02 | 490198 | 6913.5 | 9882 | 13332 | 1.3491 | 63519 | 194 | 306 | 9867 |
| window-03 | 457155 | 7040.1 | 7995 | 11282 | 1.4111 | 48351 | 193 | 300 | 9425 |
| window-04 | 526940 | 6885.4 | 10743 | 14349 | 1.3356 | 69598 | 194 | 307 | 9718 |
| window-05 | 452016 | 6906.1 | 9436 | 12820 | 1.3585 | 62080 | 193 | 306 | 9857 |
| window-06 | 441440 | 6952.7 | 8331 | 11504 | 1.3808 | 52358 | 194 | 305 | 9707 |
| window-07 | 488294 | 6937.4 | 9726 | 13115 | 1.3484 | 63010 | 194 | 303 | 9873 |
| window-08 | 462676 | 6849.1 | 9759 | 13057 | 1.338 | 64152 | 194 | 312 | 10165 |
| window-09 | 436912 | 6936.1 | 8472 | 11471 | 1.354 | 53198 | 194 | 312 | 9634 |
| window-10 | 475266 | 6928.8 | 9559 | 12685 | 1.327 | 61823 | 193 | 308 | 9910 |
| window-11 | 458187 | 6817.3 | 10053 | 13299 | 1.3229 | 66939 | 193 | 315 | 10263 |
| window-12 | 420023 | 7005.9 | 7681 | 10646 | 1.3859 | 48085 | 193 | 302 | 9399 |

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
| load | block-storage-u | 750764 | 37.8% | 1.0% | 61.2% | 30582.9 | 180.9 |
| load | iou-wrk-750764 | 750775 | 5.1% | 0.0% | 94.9% | 10153.0 | 5.1 |
| load | block-storage-c | 750755 | 1.0% | 0.1% | 98.8% | 35.7 | 0.7 |
| calibration | block-storage-u | 750764 | 28.6% | 0.8% | 70.6% | 21253.5 | 135.7 |
| calibration | iou-wrk-750764 | 750775 | 4.4% | 0.0% | 95.6% | 7024.8 | 1.4 |
| calibration | block-storage-c | 750755 | 1.5% | 0.0% | 98.5% | 128.7 | 0.0 |
| calibration | iou-wrk-750755 | 751072 | 1.3% | 0.1% | 98.6% | 62.4 | 3.9 |
| window-01 | block-storage-u | 750764 | 31.5% | 0.8% | 67.8% | 20704.8 | 164.3 |
| window-01 | iou-wrk-750764 | 750775 | 5.3% | 0.0% | 94.7% | 6866.3 | 6.7 |
| window-01 | block-storage-c | 750755 | 1.1% | 0.0% | 98.9% | 61.3 | 0.7 |
| window-02 | block-storage-u | 750764 | 31.6% | 0.8% | 67.6% | 20301.1 | 161.5 |
| window-02 | iou-wrk-750764 | 750775 | 5.5% | 0.0% | 94.5% | 6735.4 | 4.6 |
| window-02 | block-storage-c | 750755 | 1.4% | 0.0% | 98.6% | 101.5 | 0.7 |
| window-03 | block-storage-u | 750764 | 31.0% | 0.8% | 68.3% | 20558.6 | 159.1 |
| window-03 | block-storage-c | 750755 | 1.4% | 0.0% | 98.6% | 92.6 | 0.7 |
| window-03 | iou-wrk-750764 | 752227 | 1.0% | 0.0% | 99.0% | 1250.9 | 1.4 |
| window-04 | block-storage-u | 750764 | 31.6% | 0.8% | 67.7% | 20145.0 | 158.4 |
| window-04 | iou-wrk-750764 | 752227 | 5.2% | 0.0% | 94.8% | 6680.0 | 5.6 |
| window-04 | block-storage-c | 750755 | 1.4% | 0.0% | 98.6% | 88.4 | 0.8 |
| window-05 | block-storage-u | 750764 | 31.9% | 0.8% | 67.3% | 20343.3 | 161.4 |
| window-05 | iou-wrk-750764 | 752227 | 5.4% | 0.0% | 94.6% | 6747.7 | 3.6 |
| window-05 | block-storage-c | 750755 | 1.5% | 0.0% | 98.5% | 116.9 | 1.0 |
| window-05 | iou-wrk-750755 | 751072 | 1.0% | 0.0% | 99.0% | 56.4 | 2.9 |
| window-06 | block-storage-u | 750764 | 31.3% | 0.8% | 67.9% | 20328.6 | 161.6 |
| window-06 | iou-wrk-750764 | 752227 | 5.1% | 0.0% | 94.9% | 6742.0 | 4.6 |
| window-06 | block-storage-c | 750755 | 1.5% | 0.0% | 98.5% | 95.4 | 1.0 |
| window-07 | block-storage-u | 750764 | 31.6% | 0.8% | 67.6% | 20319.7 | 163.8 |
| window-07 | iou-wrk-750764 | 752910 | 2.2% | 0.0% | 97.8% | 2883.2 | 2.2 |
| window-07 | block-storage-c | 750755 | 1.3% | 0.0% | 98.7% | 94.2 | 0.7 |
| window-08 | block-storage-u | 750764 | 31.7% | 0.8% | 67.5% | 20124.4 | 158.6 |
| window-08 | iou-wrk-750764 | 752910 | 5.4% | 0.0% | 94.6% | 6674.0 | 4.0 |
| window-08 | block-storage-c | 750755 | 1.5% | 0.0% | 98.5% | 105.2 | 0.9 |
| window-09 | block-storage-u | 750764 | 31.4% | 0.8% | 67.8% | 20394.3 | 160.6 |
| window-09 | iou-wrk-750764 | 753196 | 4.3% | 0.0% | 95.7% | 5624.3 | 2.7 |
| window-09 | block-storage-c | 750755 | 1.4% | 0.0% | 98.6% | 95.6 | 1.0 |
| window-10 | block-storage-u | 750764 | 31.6% | 0.8% | 67.6% | 20331.2 | 162.6 |
| window-10 | iou-wrk-750764 | 753196 | 5.2% | 0.0% | 94.8% | 6742.9 | 5.3 |
| window-10 | block-storage-c | 750755 | 1.4% | 0.0% | 98.6% | 99.0 | 1.1 |
| window-11 | block-storage-u | 750764 | 32.1% | 0.8% | 67.1% | 20044.9 | 160.4 |
| window-11 | iou-wrk-750764 | 753196 | 5.4% | 0.0% | 94.6% | 6649.9 | 4.2 |
| window-11 | block-storage-c | 750755 | 1.5% | 0.0% | 98.5% | 103.6 | 0.9 |
| window-12 | block-storage-u | 750764 | 31.0% | 0.8% | 68.3% | 20528.6 | 157.5 |
| window-12 | iou-wrk-750764 | 753196 | 5.1% | 0.0% | 94.9% | 6799.2 | 4.2 |
| window-12 | block-storage-c | 750755 | 1.3% | 0.0% | 98.7% | 106.2 | 0.6 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 15509.3 | 109.8 | 0.103 | 10097.8 | 0.037 | 49.9% | 2.06 |
| load | dm-10 | 10617.3 | 156.4 | 0.004 | 0.0 | None | 4.7% | 0.05 |
| calibration | ublkb13 | 10621.8 | 63.2 | 0.056 | 6983.7 | 0.04 | 36.9% | 0.89 |
| calibration | dm-10 | 7297.9 | 120.7 | 0.004 | 0.0 | None | 4.2% | 0.05 |
| window-01 | ublkb13 | 10850.0 | 127.3 | 0.213 | 6785.3 | 0.044 | 41.1% | 2.76 |
| window-01 | dm-10 | 7741.5 | 165.7 | 0.005 | 0.0 | None | 4.3% | 0.05 |
| window-02 | ublkb13 | 10695.0 | 133.9 | 0.225 | 6641.9 | 0.044 | 41.0% | 2.88 |
| window-02 | dm-10 | 7714.1 | 180.6 | 0.005 | 0.0 | None | 4.7% | 0.05 |
| window-03 | ublkb13 | 10698.7 | 117.8 | 0.196 | 6733.2 | 0.043 | 39.6% | 2.53 |
| window-03 | dm-10 | 7632.2 | 166.3 | 0.005 | 0.0 | None | 4.5% | 0.05 |
| window-04 | ublkb13 | 10621.3 | 134.7 | 0.234 | 6587.2 | 0.044 | 40.6% | 2.95 |
| window-04 | dm-10 | 7669.1 | 179.8 | 0.005 | 0.0 | None | 4.7% | 0.05 |
| window-05 | ublkb13 | 10741.5 | 138.7 | 0.237 | 6647.9 | 0.044 | 41.0% | 3.02 |
| window-05 | dm-10 | 7785.0 | 188.4 | 0.005 | 0.0 | None | 4.9% | 0.05 |
| window-06 | ublkb13 | 10647.7 | 125.7 | 0.214 | 6654.5 | 0.043 | 40.0% | 2.73 |
| window-06 | dm-10 | 7644.0 | 173.5 | 0.005 | 0.0 | None | 4.7% | 0.05 |
| window-07 | ublkb13 | 10694.7 | 132.6 | 0.227 | 6649.1 | 0.044 | 40.2% | 2.89 |
| window-07 | dm-10 | 7714.8 | 178.8 | 0.005 | 0.0 | None | 4.5% | 0.05 |
| window-08 | ublkb13 | 10636.2 | 138.6 | 0.239 | 6576.1 | 0.044 | 40.6% | 3.02 |
| window-08 | dm-10 | 7707.4 | 185.4 | 0.005 | 0.0 | None | 4.9% | 0.05 |
| window-09 | ublkb13 | 10707.6 | 129.3 | 0.217 | 6675.7 | 0.043 | 40.2% | 2.78 |
| window-09 | dm-10 | 7688.8 | 175.1 | 0.005 | 0.0 | None | 4.7% | 0.05 |
| window-10 | ublkb13 | 10707.8 | 133.8 | 0.228 | 6651.5 | 0.044 | 40.7% | 2.9 |
| window-10 | dm-10 | 7722.5 | 177.6 | 0.005 | 0.0 | None | 4.6% | 0.05 |
| window-11 | ublkb13 | 10637.7 | 143.7 | 0.252 | 6548.7 | 0.044 | 41.3% | 3.16 |
| window-11 | dm-10 | 7733.8 | 190.1 | 0.005 | 0.0 | None | 5.1% | 0.06 |
| window-12 | ublkb13 | 10710.0 | 122.6 | 0.203 | 6714.7 | 0.043 | 39.4% | 2.61 |
| window-12 | dm-10 | 7674.0 | 169.9 | 0.004 | 0.0 | None | 4.3% | 0.05 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.6% | 0.0% |
| window-01 | 0.9% | 0.0% |
| window-02 | 0.9% | 0.0% |
| window-03 | 0.8% | 0.0% |
| window-04 | 0.8% | 0.0% |
| window-05 | 0.9% | 0.0% |
| window-06 | 0.8% | 0.0% |
| window-07 | 0.9% | 0.0% |
| window-08 | 1.0% | 0.0% |
| window-09 | 0.8% | 0.0% |
| window-10 | 0.9% | 0.0% |
| window-11 | 1.0% | 0.0% |
| window-12 | 0.8% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
