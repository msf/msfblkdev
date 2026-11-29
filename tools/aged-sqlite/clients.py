"""The workloads the aged harness can drive. Each client loads data, runs a window of work units and
checks its data; run.py owns the device, filesystem, windows and stop rule around it.

| client       | unit              | needs     |
|--------------|-------------------|-----------|
| ycsb-sqlite  | YCSB operation    | filesystem |
| ycsb-rocksdb | YCSB operation    | filesystem |
| fio          | 4 KiB write       | block device only |
| pgbench      | transaction       | filesystem |
"""

from __future__ import annotations

import json
import math
import os
import re
import shutil
import time
from dataclasses import dataclass
from pathlib import Path

import metrics

ROOT = Path(__file__).resolve().parents[2]
WORKLOADS = ROOT / "tools/go-ycsb/workloads"
GO_YCSB = ROOT / "tools/build/go-ycsb-8633137/bin/go-ycsb"
SQLITE3 = ROOT / "tools/build/sqlite-3.51.3/build/sqlite3"
LDB = ROOT / "tools/build/rocksdb-9.11.2/build/tools/ldb"
# go-ycsb and the sqlite3 shell both link the lab build of this version (tools/sqlite/setup.sh).
SQLITE_VERSION = "3.51.3"
FIO_BLOCK = 4096


@dataclass
class WindowResult:
    units: int
    summary: metrics.LatencySummary
    client_cpu_seconds: float


class Client:
    """Defaults for a filesystem client; subclasses override what differs."""

    name = ""
    needs_filesystem = True
    write_operation = ""
    default_fill = 0.5
    # The fewest device bytes one unit can write when its writes reach the device.
    min_device_bytes_per_unit = 2048
    calibration_units = 20_000

    def __init__(self, workload: str):
        self.workload = workload

    def executables(self) -> list[Path]:
        return []

    def prepare(self, bench) -> None:
        """Runs after the filesystem is mounted and before the load."""

    def stop(self, bench) -> None:
        """Runs before the filesystem is unmounted."""

    def start(self, bench) -> None:
        """Runs after a restart and remount."""

    def verify(self, bench, label: str) -> None:
        """Checks the client's data and records gates."""


# ------------------------------------------------------------------ YCSB


class Ycsb(Client):
    write_operation_by_workload = {"a": "UPDATE", "b": "UPDATE", "f": "READ_MODIFY_WRITE"}
    # B writes on 5% of its operations, A and F on 50%: the "writes reach the device" check
    # scales with the share of writes.
    min_device_bytes_by_workload = {"a": 2048, "b": 200, "f": 2048}
    load_batch = 1
    driver = ""

    def __init__(self, workload: str):
        super().__init__(workload)
        self.write_operation = self.write_operation_by_workload[workload]
        self.min_device_bytes_per_unit = self.min_device_bytes_by_workload[workload]

    def executables(self) -> list[Path]:
        return [GO_YCSB]

    def records(self, bench) -> int:
        fill = bench.config.client_fill or self.default_fill
        return metrics.record_count(bench.logical_bytes, fill, self.load_batch)

    def driver_properties(self, bench) -> dict[str, object]:
        return {}

    def check_output(self, output: str) -> str | None:
        return "go-ycsb reported operation errors" if "operation err" in output else None

    def ycsb(self, bench, label: str, command: str, properties: dict[str, object]) -> tuple:
        latency_csv = bench.config.evidence / f"{label}-latency.csv"
        base = {
            # dataintegrity stays off: it makes every update write the value the record already
            # holds, and SQLite commits an unchanged row without writing anything.
            "fieldlength": 4000, "dataintegrity": "false", "silence": "false", "measurementtype": "csv",
            "measurement.output_file": latency_csv, **self.driver_properties(bench), **properties,
        }
        argv = [*bench.pinned_client(), GO_YCSB, command, self.driver, "-P", WORKLOADS / "common.properties",
                "-P", WORKLOADS / f"{self.workload}.properties"]
        for name, value in base.items():
            argv += ["-p", f"{name}={value}"]
        for extra in bench.config.ycsb_properties:
            argv += ["-p", extra]
        output, cpu_seconds = bench.run_with_usage(label, argv)
        problem = self.check_output(output)
        if problem:
            raise bench.failure(f"{label}: {problem}; see {label}.out")
        summary = metrics.summarize_latency(latency_csv, bench.config.evidence / f"{label}-series.csv")
        if not bench.config.keep_latency_csv:
            latency_csv.unlink()
        return summary, cpu_seconds

    def load(self, bench) -> dict:
        records = self.records(bench)
        bench.facts["records"] = records
        summary, _ = self.ycsb(bench, "load", "load", {"recordcount": records, "batch.size": self.load_batch,
                                                       "workload.seed": bench.config.seed})
        return {"records": records, "seconds": round(summary.seconds, 3)}

    def window(self, bench, name: str, units: int, seed: int) -> WindowResult:
        summary, cpu = self.ycsb(bench, name, "run", {"recordcount": bench.facts["records"],
                                                      "operationcount": units, "workload.seed": seed})
        return WindowResult(units, summary, cpu)


class YcsbSqlite(Ycsb):
    name, driver = "ycsb-sqlite", "sqlite"
    default_fill = 0.75
    # go-ycsb loads in batches of this many records and always finishes the last batch.
    load_batch = 100

    def executables(self) -> list[Path]:
        return [GO_YCSB, SQLITE3]

    def database(self, bench) -> Path:
        return bench.workdir / "ycsb.db"

    def driver_properties(self, bench) -> dict[str, object]:
        return {"sqlite.db": self.database(bench), "sqlite.journalmode": "WAL"}

    def check_output(self, output: str) -> str | None:
        return metrics.client_output_problem(output, SQLITE_VERSION)

    def verify(self, bench, label: str) -> None:
        result = bench.run(f"sqlite-{label}", [SQLITE3, self.database(bench),
                                               "PRAGMA integrity_check; SELECT count(*) FROM usertable;"])
        lines = result.stdout.split()
        bench.gate(f"integrity_check_{label}", lines[:1] == ["ok"], result.stdout[:300])
        bench.gate(f"record_count_{label}", lines[-1:] == [str(bench.facts["records"])], result.stdout[-100:])


class YcsbRocksdb(Ycsb):
    name, driver = "ycsb-rocksdb", "rocksdb"
    # A leveled LSM needs free space for compaction output next to its live files.
    default_fill = 0.5

    def executables(self) -> list[Path]:
        return [GO_YCSB, LDB]

    def driver_properties(self, bench) -> dict[str, object]:
        return {"rocksdb.dir": bench.workdir / "rocksdb"}

    def verify(self, bench, label: str) -> None:
        directory = bench.workdir / "rocksdb"
        check = bench.run(f"ldb-check-{label}", [LDB, f"--db={directory}", "checkconsistency"], check=False)
        bench.gate(f"consistency_{label}", check.returncode == 0 and "OK" in check.stdout, check.stdout[-300:])
        count = bench.run(f"ldb-count-{label}", [LDB, f"--db={directory}", "dump", "--count_only"])
        keys = re.search(r"Keys in range: (\d+)", count.stdout)
        bench.gate(f"record_count_{label}", bool(keys) and int(keys.group(1)) in self.expected_keys(bench),
                   count.stdout[-200:])

    @staticmethod
    def expected_keys(bench) -> tuple[int, ...]:
        """The key counts a correct database can hold after the run.

        go-ycsb's Zipfian key range includes key number recordcount, one past the loaded keys, as
        upstream YCSB's does (core.go: keyrangeUpperBound = insertStart + insertCount +
        expectedNewKeys). An update of that key is a RocksDB put, which creates it."""
        records = bench.facts["records"]
        if "requestdistribution=zipfian" in bench.config.ycsb_properties:
            return (records, records + 1)
        return (records,)


# ------------------------------------------------------------------ fio


def fio_region_bytes(logical_bytes: int, fill: float) -> int:
    """The leading part of the device that fio loads and then overwrites: `fill` of it, rounded
    down to whole MiB so the 1 MiB load writes cover it exactly."""
    if not 0 < fill <= 1:
        raise ValueError(f"fio fill must be in (0, 1], got {fill}")
    region = int(logical_bytes * fill) // metrics.MIB * metrics.MIB
    if region == 0:
        raise ValueError(f"fio fill {fill} leaves no whole MiB of a {logical_bytes}-byte device")
    return region


class Fio(Client):
    """The v2.0 aged-fio profile on the block device itself: fill the leading `--client-fill` of
    the LBAs (all of them by default), then 4 KiB random writes at queue depth 32 with an fsync
    every 256 writes, within that region only. LBAs past it are never written, so they hold no
    live data and the engine has that much more room to clean with."""

    name = "fio"
    needs_filesystem = False
    write_operation = "WRITE"
    min_device_bytes_per_unit = FIO_BLOCK
    calibration_units = 262_144  # 1 GiB
    default_fill = 1.0

    def region_bytes(self, bench) -> int:
        return fio_region_bytes(bench.logical_bytes, bench.config.client_fill or self.default_fill)

    def executables(self) -> list[Path]:
        return [Path(shutil.which("fio") or "fio")]

    def fio(self, bench, label: str, options: list[str]) -> tuple[dict, float]:
        output = bench.config.evidence / f"{label}.json"
        _, cpu = bench.run_with_usage(label, [
            *bench.pinned_client(), "fio", "--name=aged", f"--filename={bench.client_device}", "--direct=1",
            "--ioengine=io_uring", "--iodepth=32", f"--output={output}", "--output-format=json", *options])
        report = json.loads(output.read_text())
        job = report["jobs"][0]
        if job["error"]:
            raise bench.failure(f"{label}: fio error {job['error']}")
        return job, cpu

    def load(self, bench) -> dict:
        started = time.monotonic()
        region = self.region_bytes(bench)
        self.fio(bench, "load", ["--rw=write", "--bs=1M", f"--size={region}"])
        bench.facts["records"] = region // FIO_BLOCK
        return {"bytes": region, "seconds": round(time.monotonic() - started, 3)}

    def window(self, bench, name: str, units: int, seed: int) -> WindowResult:
        distribution = {"uniform": "random", "zipf": "zipf:1.2"}[self.workload]
        job, cpu = self.fio(bench, name, [
            "--rw=randwrite", f"--bs={FIO_BLOCK}", "--fsync=256", f"--size={self.region_bytes(bench)}",
            f"--io_size={units * FIO_BLOCK}",
            f"--random_distribution={distribution}", "--randrepeat=0", f"--randseed={seed}",
            "--random_generator=tausworthe64", "--norandommap"])
        return WindowResult(job["write"]["total_ios"], metrics.summarize_fio(job), cpu)


# ------------------------------------------------------------------ pgbench


PG_IMAGE = "postgres:19"
# The memory limit covers the server's processes and its page cache, so a database larger than it
# reads from the device. shared_buffers is small for the same reason.
PG_MEMORY = "1g"
PG_SHARED_BUFFERS = "256MB"
PGBENCH_CPUS = "6,7"  # the pgbench driver: Zen 5c cores, away from the server and the daemon (4-5)
PGBENCH_CLIENTS = 8
PGBENCH_THREADS = 2
PG_SOCKET = "/var/run/postgresql"
# On-disk bytes of one pgbench scale unit: 100,000 accounts rows (about 13 MiB) and their index.
PGBENCH_SCALE_BYTES = 16 * metrics.MIB
PG_READY_SECONDS = 120
# Twice the PostgreSQL default of 1 GB: fewer checkpoints that a full WAL forces, and it fits next to
# the database on the 8 GiB device.
PG_MAX_WAL_SIZE = "2GB"
# Checkpoint and WAL counters, recorded after each window: why checkpoints happened, and how much
# of the WAL is full-page images.
PG_STATS_SQL = ("SELECT c.num_timed, c.num_requested, c.buffers_written, w.wal_records, w.wal_fpi, w.wal_bytes "
                "FROM pg_stat_checkpointer c, pg_stat_wal w")


class Pgbench(Client):
    """PostgreSQL in a container with a pgbench built-in script (simple-update or tpcb-like).

    The server runs from a read-only image. Its data directory (with the WAL), /tmp and the socket
    directory are on the client filesystem, so every write the server makes reaches the device
    under test. The container's memory limit includes its page cache. pgbench runs in a second
    container on its own CPUs and connects through the socket.
    """

    name = "pgbench"
    write_operation = "TRANSACTION"
    default_fill = 0.45
    min_device_bytes_per_unit = 512
    calibration_units = 20_000

    def __init__(self, workload: str):
        super().__init__(workload)
        self.stops = 0

    def executables(self) -> list[Path]:
        return [Path(shutil.which("docker") or "docker")]

    def container(self, bench) -> str:
        return f"msfblk-pg-{bench.owned.name}"

    def scale(self, bench) -> int:
        fill = bench.config.client_fill or self.default_fill
        return max(1, int(bench.logical_bytes * fill) // PGBENCH_SCALE_BYTES)

    def directories(self, bench) -> dict[str, Path]:
        return {"pgdata": bench.workdir / "pgdata", "run": bench.workdir / "run", "tmp": bench.workdir / "tmp"}

    def docker_run(self, bench, cpus: str, entrypoint: str, *, detach: bool = False,
                   memory: str | None = None, extra_mounts: list[str] | None = None) -> list:
        """A container as the benchmark user, with the client filesystem's directories mounted."""
        dirs = self.directories(bench)
        argv = ["docker", "run", "--user", f"{os.getuid()}:{os.getgid()}", "--network", "none", "--read-only",
                "--cpuset-cpus", cpus, "-v", "/etc/passwd:/etc/passwd:ro",
                "-v", f"{dirs['pgdata']}:/pgdata", "-v", f"{dirs['run']}:{PG_SOCKET}", "-v", f"{dirs['tmp']}:/tmp",
                "--entrypoint", entrypoint]
        if memory:
            argv += ["--memory", memory, "--memory-swap", memory]
        for mount in extra_mounts or []:
            argv += ["-v", mount]
        argv += ["-d", "--name", self.container(bench)] if detach else ["--rm"]
        return [*argv, PG_IMAGE]

    def prepare(self, bench) -> None:
        for directory in self.directories(bench).values():
            directory.mkdir(mode=0o700)
        image = bench.run("pg-image", ["docker", "image", "inspect", "--format", "{{index .RepoDigests 0}}", PG_IMAGE],
                          check=False)
        if image.returncode != 0:
            raise bench.failure(f"image {PG_IMAGE} is missing; run docker pull {PG_IMAGE} before the matrix")
        bench.facts["pg_image"] = image.stdout.strip()
        bench.run("initdb", [*self.docker_run(bench, bench.config.client_cpus or "0", "initdb"),
                             "-D", "/pgdata", "-U", "postgres", "--auth=trust", "--data-checksums"])
        self.start(bench)

    def start(self, bench) -> None:
        # fsync, synchronous_commit and full_page_writes are on by default; they are named so the
        # command line shows the durability settings.
        bench.run("pg-start", [*self.docker_run(bench, bench.config.client_cpus or "0", "postgres", detach=True,
                                                memory=PG_MEMORY),
                               "-D", "/pgdata", "-c", "listen_addresses=", "-c", f"shared_buffers={PG_SHARED_BUFFERS}",
                               "-c", "fsync=on", "-c", "synchronous_commit=on", "-c", "full_page_writes=on",
                               "-c", f"max_wal_size={PG_MAX_WAL_SIZE}", "-c", "max_connections=32"])
        deadline = time.monotonic() + PG_READY_SECONDS
        while time.monotonic() < deadline:  # bounded by the readiness deadline
            ready = bench.run("pg-isready", ["docker", "exec", self.container(bench), "pg_isready", "-h", PG_SOCKET],
                              check=False)
            if ready.returncode == 0:
                return
            time.sleep(1)
        raise bench.failure("PostgreSQL did not become ready; see pg-start.out and docker logs")

    def stop(self, bench) -> None:
        """Stops the server cleanly (a shutdown checkpoint), then checks every page checksum offline."""
        name = self.container(bench)
        self.stops += 1
        session = self.stops  # one server log and checksum check per server session
        stopped = bench.run(f"pg-stop-{session}", ["docker", "stop", "--time", "300", name], check=False)
        bench.run(f"pg-logs-{session}", ["docker", "logs", name], check=False)
        bench.run(f"pg-rm-{session}", ["docker", "rm", "--force", name], check=False)
        if stopped.returncode != 0:
            raise bench.failure(f"docker stop {name} exited with {stopped.returncode}")
        checksums = bench.run(f"pg-checksums-{session}",
                              [*self.docker_run(bench, bench.config.client_cpus or "0", "pg_checksums"),
                               "--check", "-D", "/pgdata"], check=False)
        bench.gate(f"pg_checksums_{session}", checksums.returncode == 0, checksums.stdout[-300:])

    def pgbench(self, bench, label: str, args: list[str]) -> str:
        argv = [*self.docker_run(bench, PGBENCH_CPUS, "pgbench", extra_mounts=[f"{bench.config.evidence}:/out"]),
                "-h", PG_SOCKET, "-U", "postgres", *args, "postgres"]
        output, _ = bench.run_with_usage(label, argv)
        return output

    def server_cpu_seconds(self, bench) -> float:
        """CPU time of the server container's cgroup: every PostgreSQL process, from cpu.stat."""
        found = bench.run("pg-cgroup", ["docker", "inspect", "--format", "{{.Id}}", self.container(bench)])
        stat = Path(f"/sys/fs/cgroup/system.slice/docker-{found.stdout.strip()}.scope/cpu.stat").read_text()
        return int(re.search(r"^usage_usec (\d+)$", stat, re.MULTILINE).group(1)) / 1e6

    def load(self, bench) -> dict:
        scale = self.scale(bench)
        bench.facts["records"] = scale * 100_000
        started = time.monotonic()
        self.pgbench(bench, "load", ["-i", "-s", str(scale), "-q"])
        return {"scale": scale, "accounts": scale * 100_000, "seconds": round(time.monotonic() - started, 3)}

    def window(self, bench, name: str, units: int, seed: int) -> WindowResult:
        per_client = math.ceil(units / PGBENCH_CLIENTS)
        cpu_before = self.server_cpu_seconds(bench)
        # -n: without it, every pgbench run first truncates pgbench_history and vacuums, which would
        # drop the earlier windows' history rows (breaking the balance check) and add a vacuum.
        self.pgbench(bench, name, ["-n", "-b", self.workload, "-M", "prepared", "-c", str(PGBENCH_CLIENTS),
                                   "-j", str(PGBENCH_THREADS), "-t", str(per_client), f"--random-seed={seed}",
                                   "-l", f"--log-prefix=/out/{name}-pgbench"])
        cpu = self.server_cpu_seconds(bench) - cpu_before
        values = self.psql(bench, f"{name}-pg-stats", PG_STATS_SQL).strip().split("|")
        keys = ("checkpoints_timed", "checkpoints_requested", "checkpoint_buffers", "wal_records", "wal_fpi", "wal_bytes")
        bench.facts.setdefault("pg_stats", {})[name] = dict(zip(keys, (int(float(v)) for v in values), strict=True))
        logs = sorted(bench.config.evidence.glob(f"{name}-pgbench.*"))
        try:
            summary = metrics.summarize_pgbench_logs(logs, bench.config.evidence / f"{name}-series.csv")
        except ValueError as error:
            raise bench.failure(f"{name}: {error}") from error
        if not bench.config.keep_latency_csv:
            for log in logs:
                log.unlink()
        return WindowResult(per_client * PGBENCH_CLIENTS, summary, cpu)

    def psql(self, bench, label: str, sql: str) -> str:
        return bench.run(label, ["docker", "exec", self.container(bench), "psql", "-h", PG_SOCKET, "-U", "postgres",
                                 "-At", "-v", "ON_ERROR_STOP=1", "-c", sql]).stdout

    def verify(self, bench, label: str) -> None:
        """pgbench's invariant: each transaction adds one delta to an account and one history row,
        and tpcb-like also to a teller and a branch, so those sums agree. Then pg_amcheck checks heap
        and B-tree pages."""
        sums = self.psql(bench, f"pg-sums-{label}", "SELECT (SELECT sum(abalance) FROM pgbench_accounts), "
                         "(SELECT sum(tbalance) FROM pgbench_tellers), (SELECT sum(bbalance) FROM pgbench_branches), "
                         "(SELECT coalesce(sum(delta), 0) FROM pgbench_history), (SELECT count(*) FROM pgbench_accounts)")
        values = sums.strip().split("|")
        bench.gate(f"pgbench_balances_{label}", len(values) == 5 and balances_agree(self.workload, values[:4]), sums)
        bench.gate(f"record_count_{label}", values[-1:] == [str(bench.facts["records"])], sums)
        check = bench.run(f"pg-amcheck-{label}", ["docker", "exec", self.container(bench), "pg_amcheck", "-h", PG_SOCKET,
                                                  "-U", "postgres", "--install-missing", "postgres"], check=False)
        bench.gate(f"pg_amcheck_{label}", check.returncode == 0, check.stdout[-300:])


def balances_agree(workload: str, sums: list[str]) -> bool:
    """Accounts, tellers, branches, history. simple-update leaves tellers and branches at zero."""
    accounts, tellers, branches, history = sums
    if workload == "simple-update":
        return accounts == history and tellers == branches == "0"
    return accounts == tellers == branches == history


CLIENTS = {"ycsb-sqlite": YcsbSqlite, "ycsb-rocksdb": YcsbRocksdb, "fio": Fio, "pgbench": Pgbench}
WORKLOADS_BY_CLIENT = {"ycsb-sqlite": ("a", "b", "f"), "ycsb-rocksdb": ("a", "b", "f"), "fio": ("uniform", "zipf"),
                       "pgbench": ("simple-update", "tpcb-like")}


def make(name: str, workload: str) -> Client:
    if workload not in WORKLOADS_BY_CLIENT[name]:
        raise ValueError(f"{name} has no workload {workload}; choose from {WORKLOADS_BY_CLIENT[name]}")
    return CLIENTS[name](workload)

