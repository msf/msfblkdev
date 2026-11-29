# fio uniform on our device, xfs

Result: **PASS**

- device 8 GiB, backing regular-file `/mnt/bench/ext4/aged.img`, 8921 MiB
- records 2097152, stop steady
- load {'bytes': 8589934592, 'seconds': 5.692, 'device_write_bytes': 8589934592, 'backing_write_bytes': 8655785984}
- environment {'commit': 'v2.7-17-gf837c93', 'kernel': '7.0.0-44-generic', 'cpu': 'AMD Ryzen AI 9 HX 370 w/ Radeon 890M', 'governors': ['powersave'], 'boost': '0', 'loadavg': ['0.81', '1.32', '1.49'], 'mem_available_kib': 50393080, 'daemon_cpus': '2,3', 'client_cpus': '0,1', 'sha256': {'/usr/bin/fio': 'ba881229b0b185e1b8b19325b546f2c0057cb88d4d8aeb6ec8eaa6d92ef5f935', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkd': '89dc04b2742a89630a37fea6854cd03afe04a3cb68ed4ceaf61dabee82c77551', '/home/miguel/play/msfblkdev/evidence/night-2026-11-29/bin/v2.8/msfblkctl': '22af9be6d4d1cf2f43aaee185626fba3dc43e484d9ee5d9454a0a6f14b7e1ad5'}}, load average at end ['1.57', '1.64', '1.63']

| phase | units | units/s | device MiB | medium MiB | WA | discards | p50 us | p99 us | p99.9 us |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| calibration | 262144 | 35206.0 | 1024 | 11607 | 11.3357 | 0 | 86 | 15532 | 46399 |
| window-01 | 2283776 | 24087.7 | 8921 | 147894 | 16.5783 | 0 | 88 | 29753 | 130548 |
| window-02 | 2283776 | 22671.6 | 8921 | 150424 | 16.8618 | 0 | 86 | 32637 | 147849 |
| window-03 | 2283776 | 21605.6 | 8921 | 153243 | 17.1778 | 0 | 86 | 33423 | 162529 |
| window-04 | 2283776 | 21694.0 | 8921 | 150885 | 16.9135 | 0 | 83 | 34341 | 156238 |
| window-05 | 2283776 | 21636.3 | 8921 | 152381 | 17.0812 | 0 | 84 | 33817 | 154141 |
| window-06 | 2283776 | 20985.0 | 8921 | 154616 | 17.3318 | 0 | 83 | 33817 | 181404 |
| window-07 | 2283776 | 21543.2 | 8921 | 151084 | 16.9359 | 0 | 83 | 34341 | 154141 |
| window-08 | 2283776 | 21004.1 | 8921 | 154377 | 17.3049 | 0 | 83 | 33817 | 166724 |
| window-09 | 2283776 | 20933.4 | 8921 | 153241 | 17.1776 | 0 | 84 | 34865 | 170918 |

Latency columns are WRITE in microseconds. Per-second series are in <phase>-series.csv.

| gate | pass |
|---|---|
| blkctl_check | yes |

## Where the time went

Daemon threads, as fractions of the phase's wall time. Off-CPU is blocked or sleeping.

| phase | thread | tid | on-CPU | run queue | off-CPU | voluntary cs/s | involuntary cs/s |
|---|---|---:|---:|---:|---:|---:|---:|
| load | msfblkd | 830099 | 61.3% | 0.2% | 38.5% | 1455.8 | 408.0 |
| load | iou-wrk-830099 | 830149 | 30.5% | 0.0% | 69.5% | 1402.9 | 6.5 |
| calibration | msfblkd | 830099 | 42.5% | 0.0% | 57.5% | 7526.8 | 12.1 |
| calibration | iou-wrk-830099 | 830149 | 41.7% | 0.0% | 58.3% | 5190.3 | 3.9 |
| calibration | msfblk-cleaner | 830090 | 32.5% | 0.0% | 67.5% | 1249.3 | 6.2 |
| window-01 | msfblkd | 830099 | 48.1% | 0.0% | 51.9% | 5247.0 | 11.5 |
| window-01 | msfblk-cleaner | 830090 | 34.0% | 0.1% | 65.9% | 1509.9 | 10.2 |
| window-01 | iou-wrk-830099 | 830258 | 30.7% | 0.0% | 69.2% | 2815.6 | 14.9 |
| window-02 | msfblkd | 830099 | 49.5% | 0.0% | 50.5% | 4836.7 | 14.4 |
| window-02 | iou-wrk-830099 | 830258 | 40.5% | 0.0% | 59.4% | 3346.2 | 20.9 |
| window-02 | msfblk-cleaner | 830090 | 32.9% | 0.1% | 67.0% | 1489.6 | 12.5 |
| window-03 | msfblkd | 830099 | 49.6% | 0.0% | 50.4% | 4633.1 | 11.1 |
| window-03 | iou-wrk-830099 | 830258 | 40.2% | 0.0% | 59.7% | 3239.2 | 13.2 |
| window-03 | msfblk-cleaner | 830090 | 33.4% | 0.1% | 66.6% | 1438.5 | 11.0 |
| window-04 | msfblkd | 830099 | 49.7% | 0.0% | 50.2% | 4467.5 | 11.1 |
| window-04 | msfblk-cleaner | 830090 | 33.1% | 0.1% | 66.8% | 1425.3 | 10.7 |
| window-04 | iou-wrk-830099 | 831162 | 20.0% | 0.0% | 80.0% | 1567.5 | 8.6 |
| window-05 | msfblkd | 830099 | 49.3% | 0.0% | 50.6% | 4583.2 | 13.8 |
| window-05 | iou-wrk-830099 | 831162 | 40.7% | 0.0% | 59.3% | 3182.1 | 20.5 |
| window-05 | msfblk-cleaner | 830090 | 32.7% | 0.1% | 67.3% | 1442.0 | 13.6 |
| window-06 | msfblkd | 830099 | 48.8% | 0.0% | 51.1% | 4511.7 | 10.7 |
| window-06 | msfblk-cleaner | 830090 | 32.9% | 0.0% | 67.1% | 1405.1 | 10.6 |
| window-06 | iou-wrk-830099 | 831709 | 18.3% | 0.0% | 81.7% | 1455.4 | 8.5 |
| window-07 | msfblkd | 830099 | 49.0% | 0.0% | 51.0% | 4498.9 | 10.8 |
| window-07 | iou-wrk-830099 | 831882 | 34.6% | 0.0% | 65.4% | 2656.4 | 17.2 |
| window-07 | msfblk-cleaner | 830090 | 33.2% | 0.1% | 66.7% | 1419.4 | 9.8 |
| window-08 | msfblkd | 830099 | 48.6% | 0.0% | 51.3% | 4540.1 | 12.9 |
| window-08 | iou-wrk-830099 | 831882 | 41.0% | 0.0% | 59.0% | 3210.3 | 15.8 |
| window-08 | msfblk-cleaner | 830090 | 33.2% | 0.1% | 66.7% | 1407.8 | 11.4 |
| window-09 | msfblkd | 830099 | 48.5% | 0.0% | 51.5% | 4460.0 | 10.6 |
| window-09 | iou-wrk-830099 | 833424 | 34.5% | 0.0% | 65.5% | 2643.3 | 18.0 |
| window-09 | msfblk-cleaner | 830090 | 32.8% | 0.1% | 67.2% | 1397.7 | 10.4 |

| phase | device | writes/s | MiB/s | write await ms | flushes/s | flush await ms | utilization | queue |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| load | ublkb13 | 11511.2 | 1438.9 | 5.062 | 0.0 | None | 92.4% | 58.27 |
| load | dm-12 | 2869.9 | 1451.6 | 0.071 | 0.0 | None | 20.5% | 0.2 |
| calibration | ublkb13 | 33787.3 | 131.5 | 0.842 | 131.3 | 1.415 | 95.5% | 28.64 |
| calibration | dm-12 | 6358.0 | 1497.3 | 0.045 | 0.0 | None | 42.7% | 0.51 |
| window-01 | ublkb13 | 24090.0 | 93.7 | 1.262 | 93.7 | 1.974 | 99.6% | 30.58 |
| window-01 | dm-12 | 7140.5 | 1565.4 | 0.037 | 0.0 | None | 43.1% | 0.5 |
| window-02 | ublkb13 | 22663.3 | 88.2 | 1.342 | 88.2 | 2.226 | 99.5% | 30.6 |
| window-02 | dm-12 | 7875.0 | 1501.2 | 0.03 | 0.0 | None | 41.2% | 0.47 |
| window-03 | ublkb13 | 21587.6 | 84.0 | 1.412 | 84.0 | 2.085 | 99.4% | 30.65 |
| window-03 | dm-12 | 8020.2 | 1457.5 | 0.03 | 0.0 | None | 41.2% | 0.47 |
| window-04 | ublkb13 | 21693.7 | 84.4 | 1.406 | 84.4 | 2.327 | 99.5% | 30.69 |
| window-04 | dm-12 | 8013.1 | 1442.4 | 0.03 | 0.0 | None | 41.6% | 0.47 |
| window-05 | ublkb13 | 21642.0 | 84.2 | 1.409 | 84.2 | 2.168 | 99.6% | 30.68 |
| window-05 | dm-12 | 8099.9 | 1453.3 | 0.03 | 0.0 | None | 41.9% | 0.47 |
| window-06 | ublkb13 | 21002.3 | 81.7 | 1.456 | 81.7 | 2.259 | 99.6% | 30.77 |
| window-06 | dm-12 | 8146.7 | 1431.2 | 0.03 | 0.0 | None | 42.1% | 0.48 |
| window-07 | ublkb13 | 21558.8 | 83.9 | 1.416 | 83.9 | 2.173 | 99.6% | 30.71 |
| window-07 | dm-12 | 8086.0 | 1435.6 | 0.03 | 0.0 | None | 42.5% | 0.48 |
| window-08 | ublkb13 | 20999.2 | 81.7 | 1.454 | 81.7 | 2.176 | 99.5% | 30.71 |
| window-08 | dm-12 | 8129.6 | 1428.8 | 0.03 | 0.0 | None | 42.7% | 0.49 |
| window-09 | ublkb13 | 20950.2 | 81.5 | 1.459 | 81.4 | 2.279 | 99.6% | 30.75 |
| window-09 | dm-12 | 8076.5 | 1415.0 | 0.03 | 0.0 | None | 42.4% | 0.48 |

| phase | CPU pressure | memory pressure |
|---|---:|---:|
| load | 1.9% | 0.0% |
| calibration | 0.1% | 0.0% |
| window-01 | 0.2% | 0.0% |
| window-02 | 0.1% | 0.0% |
| window-03 | 0.1% | 0.0% |
| window-04 | 0.1% | 0.0% |
| window-05 | 0.1% | 0.0% |
| window-06 | 0.1% | 0.0% |
| window-07 | 0.1% | 0.0% |
| window-08 | 0.1% | 0.0% |
| window-09 | 0.1% | 0.0% |

Per-second series: observe/<phase>/{mpstat,pidstat,iostat}.txt.
