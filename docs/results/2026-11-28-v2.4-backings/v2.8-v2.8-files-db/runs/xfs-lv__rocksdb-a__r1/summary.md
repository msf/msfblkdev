# ycsb-rocksdb a on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/xfs/aged.img`, 8946 MiB
- records 1048576, stop steady
- load {'records': 1048576, 'seconds': 242.542, 'device_write_bytes': 23912898560, 'backing_write_bytes': 33802776576, 'filesystem_used_bytes': 4492447744}
- environment {'commit': 'v2.7-18-g7d7a2ea', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['1.22', '1.86', '1.86'], 'mem_available_kib': 50146116, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/home/miguel/play/msfblkdev/tools/build/go-ycsb-8633137/bin/go-ycsb': 'bda2fc33c21a1483f443805616964d4083ec7906fb910ab98edc4b6f857d95f2', '/home/miguel/play/msfblkdev/tools/build/rocksdb-9.11.2/build/tools/ldb': '1d485a5c420ce168ae102293789afd85777b46b004698f3ef5eb0aebac831f4e', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.76', '1.90', '1.94']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 20000 | 6461.3 | 180 | 462 | 2.5677 | 508 | 253 | 391 | 919 |
| window-01 | 993203 | 6278.5 | 18504 | 24083 | 1.3015 | 110711 | 252 | 373 | 8914 |
| window-02 | 480172 | 5979.6 | 8616 | 11947 | 1.3865 | 53646 | 262 | 386 | 8904 |
| window-03 | 498533 | 6178.6 | 10053 | 13510 | 1.3439 | 65688 | 252 | 386 | 9247 |
| window-04 | 443630 | 5875.0 | 9619 | 12574 | 1.3071 | 64265 | 264 | 396 | 9818 |
| window-05 | 412565 | 6130.8 | 7742 | 10499 | 1.3561 | 48281 | 255 | 395 | 9321 |
| window-06 | 476711 | 5860.3 | 9844 | 13083 | 1.329 | 64508 | 267 | 402 | 9653 |
| window-07 | 433201 | 5975.4 | 7991 | 10916 | 1.366 | 49380 | 265 | 396 | 8959 |
| window-08 | 484929 | 6010.0 | 9372 | 12664 | 1.3513 | 59528 | 262 | 393 | 9452 |
| window-09 | 462870 | 6001.6 | 10415 | 13555 | 1.3014 | 70558 | 258 | 404 | 10015 |
| window-10 | 397556 | 6046.6 | 7764 | 10467 | 1.3481 | 48890 | 261 | 393 | 9486 |
| window-11 | 458043 | 6127.6 | 9974 | 13111 | 1.3145 | 66770 | 249 | 397 | 10088 |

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
| load | msfblkd | 850097 | 19.4% | 0.8% | 79.8% | 32518.7 | 228.8 |
| load | iou-wrk-850097 | 850619 | 1.6% | 0.0% | 98.4% | 1988.3 | 1.3 |
| calibration | msfblkd | 850097 | 17.0% | 0.6% | 82.5% | 22955.3 | 233.7 |
| calibration | iou-wrk-850097 | 850715 | 15.1% | 0.3% | 84.6% | 13988.9 | 9.3 |
| calibration | iou-wrk-850097 | 850619 | 8.9% | 0.2% | 90.9% | 8258.2 | 4.7 |
| calibration | msfblk-cleaner | 850088 | 3.2% | 0.0% | 96.8% | 95.0 | 0.3 |
| window-01 | msfblkd | 850097 | 19.0% | 0.7% | 80.3% | 23052.1 | 203.0 |
| window-01 | iou-wrk-850097 | 850619 | 7.9% | 0.1% | 91.9% | 7502.9 | 5.5 |
| window-02 | msfblkd | 850097 | 18.2% | 0.6% | 81.2% | 22826.9 | 210.6 |
| window-02 | iou-wrk-850097 | 851110 | 10.0% | 0.2% | 89.8% | 9982.6 | 5.7 |
| window-02 | iou-wrk-850097 | 851205 | 9.0% | 0.2% | 90.8% | 8961.4 | 5.8 |
| window-02 | msfblk-cleaner | 850088 | 1.3% | 0.0% | 98.7% | 43.1 | 0.2 |
| window-03 | msfblkd | 850097 | 19.1% | 0.7% | 80.3% | 22848.5 | 203.1 |
| window-03 | iou-wrk-850097 | 851314 | 8.0% | 0.2% | 91.8% | 8392.0 | 5.5 |
| window-03 | msfblk-cleaner | 850088 | 1.2% | 0.0% | 98.8% | 43.9 | 0.2 |
| window-04 | msfblkd | 850097 | 18.9% | 0.6% | 80.5% | 22493.1 | 212.9 |
| window-04 | iou-wrk-850097 | 851568 | 13.5% | 0.3% | 86.3% | 12898.0 | 7.7 |
| window-04 | iou-wrk-850097 | 851314 | 6.2% | 0.1% | 93.7% | 5887.0 | 3.8 |
| window-04 | msfblk-cleaner | 850088 | 1.2% | 0.0% | 98.8% | 44.3 | 0.1 |
| window-05 | msfblkd | 850097 | 18.6% | 0.7% | 80.7% | 22780.0 | 208.1 |
| window-05 | iou-wrk-850097 | 851735 | 7.1% | 0.1% | 92.7% | 7476.9 | 4.6 |
| window-05 | iou-wrk-850097 | 852832 | 3.9% | 0.1% | 96.0% | 3423.2 | 2.4 |
| window-05 | msfblk-cleaner | 850088 | 1.1% | 0.0% | 98.8% | 39.9 | 1.1 |
| window-06 | msfblkd | 850097 | 18.3% | 0.6% | 81.1% | 22356.7 | 212.4 |
| window-06 | iou-wrk-850097 | 852832 | 17.8% | 0.4% | 81.8% | 16579.3 | 9.9 |
| window-06 | iou-wrk-850097 | 852989 | 2.2% | 0.0% | 97.8% | 2003.1 | 1.9 |
| window-06 | msfblk-cleaner | 850088 | 1.1% | 0.0% | 98.9% | 43.7 | 0.1 |
| window-07 | msfblkd | 850097 | 18.1% | 0.6% | 81.2% | 22547.3 | 214.5 |
| window-07 | iou-wrk-850097 | 852832 | 14.7% | 0.3% | 85.0% | 13969.2 | 15.2 |
| window-07 | iou-wrk-850097 | 852989 | 4.8% | 0.1% | 95.1% | 4640.9 | 3.1 |
| window-07 | msfblk-cleaner | 850088 | 1.2% | 0.0% | 98.8% | 41.5 | 0.2 |
| window-08 | msfblkd | 850097 | 18.8% | 0.7% | 80.6% | 22686.8 | 211.3 |
| window-08 | iou-wrk-850097 | 852989 | 12.3% | 0.2% | 87.4% | 11527.4 | 8.4 |
| window-08 | iou-wrk-850097 | 852832 | 7.1% | 0.1% | 92.8% | 6747.8 | 6.2 |
| window-08 | msfblk-cleaner | 850088 | 1.1% | 0.0% | 98.9% | 41.8 | 0.1 |
| window-09 | msfblkd | 850097 | 19.1% | 0.7% | 80.2% | 22329.1 | 207.5 |
| window-09 | iou-wrk-850097 | 853644 | 4.8% | 0.1% | 95.1% | 4485.5 | 3.3 |
| window-09 | msfblk-cleaner | 850088 | 1.2% | 0.0% | 98.8% | 46.6 | 0.2 |
| window-10 | msfblkd | 850097 | 18.7% | 0.7% | 80.6% | 22969.7 | 214.2 |
| window-10 | iou-wrk-850097 | 853680 | 10.7% | 0.2% | 89.1% | 10128.3 | 7.2 |
| window-10 | iou-wrk-850097 | 853644 | 8.8% | 0.2% | 91.1% | 8202.6 | 8.5 |
| window-10 | msfblk-cleaner | 850088 | 1.5% | 0.0% | 98.6% | 49.8 | 0.1 |
| window-11 | msfblkd | 850097 | 19.3% | 0.7% | 80.1% | 22708.9 | 202.7 |
| window-11 | iou-wrk-850097 | 853951 | 8.9% | 0.2% | 90.9% | 9001.1 | 5.1 |
| window-11 | iou-wrk-850097 | 854271 | 2.2% | 0.0% | 97.8% | 1565.6 | 2.5 |
| window-11 | msfblk-cleaner | 850088 | 1.1% | 0.0% | 98.9% | 44.0 | 0.2 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 12978.2 | 91.9 | 0.114 | 8450.0 | 0.058 | 57.6% | 2.05 |
| load | dm-11 | 15285.0 | 162.4 | 0.002 | 0.0 | None | 4.2% | 0.04 |
| calibration | ublkb13 | 8289.4 | 49.3 | 0.081 | 5450.2 | 0.08 | 50.6% | 1.12 |
| calibration | dm-11 | 11359.0 | 169.2 | 0.004 | 0.0 | None | 5.1% | 0.06 |
| window-01 | ublkb13 | 9691.6 | 112.8 | 0.215 | 6066.3 | 0.062 | 46.5% | 2.6 |
| window-01 | dm-11 | 10728.9 | 174.1 | 0.003 | 0.0 | None | 3.9% | 0.04 |
| window-02 | ublkb13 | 9187.9 | 103.5 | 0.211 | 5770.0 | 0.068 | 47.2% | 2.49 |
| window-02 | dm-11 | 10855.6 | 172.1 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-03 | ublkb13 | 9575.9 | 120.0 | 0.236 | 5946.8 | 0.063 | 45.8% | 2.81 |
| window-03 | dm-11 | 10643.8 | 188.4 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-04 | ublkb13 | 9176.2 | 123.0 | 0.257 | 5654.6 | 0.07 | 48.7% | 2.92 |
| window-04 | dm-11 | 10905.8 | 191.9 | 0.003 | 0.0 | None | 4.5% | 0.05 |
| window-05 | ublkb13 | 9451.8 | 110.8 | 0.219 | 5911.5 | 0.064 | 46.2% | 2.61 |
| window-05 | dm-11 | 10602.1 | 178.3 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-06 | ublkb13 | 9122.9 | 116.8 | 0.246 | 5651.8 | 0.07 | 47.5% | 2.81 |
| window-06 | dm-11 | 10719.3 | 188.4 | 0.003 | 0.0 | None | 4.3% | 0.04 |
| window-07 | ublkb13 | 9180.2 | 106.3 | 0.221 | 5749.4 | 0.068 | 47.0% | 2.56 |
| window-07 | dm-11 | 10691.4 | 175.8 | 0.003 | 0.0 | None | 4.2% | 0.04 |
| window-08 | ublkb13 | 9315.3 | 112.1 | 0.228 | 5810.2 | 0.066 | 47.0% | 2.7 |
| window-08 | dm-11 | 10653.1 | 181.1 | 0.003 | 0.0 | None | 4.4% | 0.05 |
| window-09 | ublkb13 | 9423.6 | 130.1 | 0.268 | 5786.2 | 0.065 | 46.8% | 3.08 |
| window-09 | dm-11 | 10561.0 | 197.8 | 0.003 | 0.0 | None | 4.6% | 0.05 |
| window-10 | ublkb13 | 9350.3 | 113.9 | 0.234 | 5824.3 | 0.066 | 47.7% | 2.77 |
| window-10 | dm-11 | 10659.3 | 182.0 | 0.003 | 0.0 | None | 4.5% | 0.05 |
| window-11 | ublkb13 | 9593.0 | 128.7 | 0.256 | 5910.9 | 0.062 | 46.1% | 3.04 |
| window-11 | dm-11 | 10526.7 | 195.6 | 0.003 | 0.0 | None | 4.3% | 0.04 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 0.7% | 0.0% |
| calibration | 0.7% | 0.0% |
| window-01 | 0.8% | 0.0% |
| window-02 | 0.8% | 0.0% |
| window-03 | 0.9% | 0.0% |
| window-04 | 0.9% | 0.0% |
| window-05 | 0.8% | 0.0% |
| window-06 | 0.9% | 0.0% |
| window-07 | 0.8% | 0.0% |
| window-08 | 0.9% | 0.0% |
| window-09 | 0.9% | 0.0% |
| window-10 | 0.8% | 0.0% |
| window-11 | 0.9% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
