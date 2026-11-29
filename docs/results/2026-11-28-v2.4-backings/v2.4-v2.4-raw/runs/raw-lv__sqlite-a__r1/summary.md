# ycsb-sqlite a on our device, xfs

Result: **PASS**

- device 8 GiB, backing block-device `/dev/bench/raw`, 9216 MiB
- records 1572800, stop steady
- load {'records': 1572800, 'seconds': 102.287, 'device_write_bytes': 13931610112, 'backing_write_bytes': 22550593536, 'filesystem_used_bytes': 6723112960}
- environment {'commit': 'v2.7-14-g81fa5be', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.68', '1.23', '1.45'], 'mem_available_kib': 50669176, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/sqlite-3.51.3/build/sqlite3': '7ce0bbcb5955521a7d4bea075faf3059e0e0c5bcf62d10ac04bb521fd265631f', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/block-storage-ublk': 'fa5e0402b066a74a0cfbdead0788c031c7c0eff0bb114a89d06c8cf0d402cae2', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.4/blkctl': 'ba68d096875b1cb397fb04a2983575b7ffc9d3814d52a8d083e8aed960de4949'}}, load average at end ['1.60', '1.56', '1.51']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 9641.8 | 127 | 298 | 2.3466 | 37 | 99 | 513 | 7781 |
| window-01 | 1446711 | 9684.8 | 9040 | 26901 | 2.9759 | 33 | 92 | 530 | 9786 |
| window-02 | 1474865 | 9671.2 | 9192 | 28582 | 3.1094 | 33 | 92 | 529 | 9774 |
| window-03 | 1478694 | 9561.2 | 9230 | 28789 | 3.119 | 34 | 93 | 532 | 9775 |
| window-04 | 1476371 | 9579.2 | 9205 | 28700 | 3.1179 | 33 | 92 | 535 | 10059 |
| window-05 | 1478096 | 9573.9 | 9238 | 28516 | 3.0867 | 35 | 93 | 534 | 10039 |
| window-06 | 1474501 | 9581.0 | 9209 | 28968 | 3.1455 | 33 | 93 | 536 | 9979 |

Latency columns are UPDATE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| no_read_only_remount | yes |
| device_discards | yes |
| integrity_check_aged | yes |
| record_count_aged | yes |
| filesystem_check | yes |
| blkctl_check | yes |
| integrity_check_restart | yes |
| record_count_restart | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | block-storage-u | 781683 | 12.4% | 0.1% | 87.5% | 1889.3 | 16.8 |
| load | iou-wrk-781683 | 781694 | 3.1% | 0.0% | 96.9% | 496.2 | 1.9 |
| load | iou-wrk-781675 | 781784 | 2.3% | 0.1% | 97.6% | 132.8 | 2.3 |
| load | block-storage-c | 781675 | 1.9% | 0.0% | 98.0% | 272.4 | 0.1 |
| calibration | block-storage-u | 781683 | 26.1% | 0.3% | 73.6% | 16609.2 | 97.2 |
| calibration | iou-wrk-781683 | 781694 | 3.5% | 0.0% | 96.5% | 5432.8 | 1.3 |
| calibration | block-storage-c | 781675 | 1.8% | 0.0% | 98.2% | 173.1 | 0.0 |
| calibration | iou-wrk-781675 | 781784 | 1.6% | 0.0% | 98.4% | 84.0 | 3.4 |
| window-01 | block-storage-u | 781683 | 29.2% | 0.3% | 70.5% | 16972.2 | 112.2 |
| window-01 | iou-wrk-781683 | 781694 | 3.9% | 0.0% | 96.1% | 5559.1 | 1.9 |
| window-01 | block-storage-c | 781675 | 2.7% | 0.0% | 97.2% | 281.6 | 0.5 |
| window-01 | iou-wrk-781675 | 781784 | 2.7% | 0.1% | 97.2% | 136.7 | 10.1 |
| window-02 | block-storage-u | 781683 | 29.9% | 0.3% | 69.8% | 16888.3 | 114.1 |
| window-02 | iou-wrk-781683 | 781694 | 3.8% | 0.0% | 96.2% | 5535.8 | 2.6 |
| window-02 | block-storage-c | 781675 | 2.9% | 0.0% | 97.1% | 302.0 | 0.9 |
| window-02 | iou-wrk-781675 | 781784 | 2.8% | 0.2% | 97.0% | 146.6 | 13.6 |
| window-03 | block-storage-u | 781683 | 29.9% | 0.3% | 69.8% | 16742.7 | 113.7 |
| window-03 | block-storage-c | 781675 | 2.9% | 0.0% | 97.1% | 290.0 | 0.8 |
| window-03 | iou-wrk-781675 | 781784 | 2.8% | 0.2% | 97.0% | 140.8 | 15.7 |
| window-04 | block-storage-u | 781683 | 30.1% | 0.3% | 69.6% | 16740.5 | 114.4 |
| window-04 | iou-wrk-781683 | 782994 | 3.5% | 0.0% | 96.5% | 5487.2 | 2.0 |
| window-04 | iou-wrk-781675 | 781784 | 2.9% | 0.2% | 96.9% | 143.1 | 16.3 |
| window-04 | block-storage-c | 781675 | 2.9% | 0.0% | 97.1% | 294.6 | 0.9 |
| window-05 | block-storage-u | 781683 | 30.1% | 0.3% | 69.6% | 16766.0 | 114.2 |
| window-05 | iou-wrk-781683 | 782994 | 3.6% | 0.0% | 96.4% | 5496.7 | 2.0 |
| window-05 | block-storage-c | 781675 | 2.9% | 0.0% | 97.1% | 287.3 | 0.9 |
| window-05 | iou-wrk-781675 | 781784 | 2.9% | 0.2% | 96.9% | 139.5 | 18.8 |
| window-06 | block-storage-u | 781683 | 30.3% | 0.3% | 69.3% | 16763.5 | 113.6 |
| window-06 | iou-wrk-781683 | 782994 | 3.5% | 0.0% | 96.5% | 5496.4 | 2.0 |
| window-06 | iou-wrk-781675 | 781784 | 2.9% | 0.2% | 96.8% | 143.0 | 19.0 |
| window-06 | block-storage-c | 781675 | 2.9% | 0.0% | 97.1% | 294.3 | 0.7 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 1547.7 | 129.6 | 0.656 | 383.4 | 0.141 | 12.7% | 1.07 |
| load | dm-10 | 786.7 | 209.8 | 0.054 | 0.0 | None | 6.2% | 0.07 |
| calibration | ublkb13 | 13109.2 | 54.1 | 0.067 | 5390.8 | 0.044 | 30.1% | 1.12 |
| calibration | dm-10 | 5737.9 | 126.9 | 0.005 | 0.0 | None | 4.1% | 0.04 |
| window-01 | ublkb13 | 13835.4 | 57.5 | 0.058 | 5504.5 | 0.047 | 33.8% | 1.06 |
| window-01 | dm-10 | 5949.2 | 171.1 | 0.007 | 0.0 | None | 5.8% | 0.07 |
| window-02 | ublkb13 | 13786.0 | 57.3 | 0.061 | 5483.5 | 0.047 | 34.2% | 1.1 |
| window-02 | dm-10 | 5987.1 | 178.1 | 0.007 | 0.0 | None | 6.1% | 0.07 |
| window-03 | ublkb13 | 13644.3 | 56.7 | 0.063 | 5437.5 | 0.048 | 34.2% | 1.13 |
| window-03 | dm-10 | 5948.3 | 177.0 | 0.007 | 0.0 | None | 6.1% | 0.07 |
| window-04 | ublkb13 | 13665.0 | 56.8 | 0.063 | 5438.5 | 0.048 | 34.4% | 1.12 |
| window-04 | dm-10 | 5956.0 | 177.0 | 0.007 | 0.0 | None | 6.2% | 0.07 |
| window-05 | ublkb13 | 13680.1 | 56.9 | 0.062 | 5446.5 | 0.048 | 34.4% | 1.12 |
| window-05 | dm-10 | 5963.7 | 175.5 | 0.007 | 0.0 | None | 6.3% | 0.07 |
| window-06 | ublkb13 | 13689.2 | 56.9 | 0.065 | 5447.7 | 0.048 | 34.5% | 1.15 |
| window-06 | dm-10 | 5979.5 | 178.9 | 0.007 | 0.0 | None | 6.4% | 0.08 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.5% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.6% | 0.0% |
| window-02 | 0.7% | 0.0% |
| window-03 | 0.6% | 0.0% |
| window-04 | 0.6% | 0.0% |
| window-05 | 0.6% | 0.0% |
| window-06 | 0.6% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
