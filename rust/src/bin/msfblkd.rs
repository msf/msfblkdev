#[cfg(not(target_os = "linux"))]
compile_error!("msfblkd requires Linux");

#[path = "ublk_support/io_ledger.rs"]
mod io_ledger;
#[path = "ublk_support/request_counts.rs"]
mod request_counts;

use io_uring::{opcode, types};
use libublk::ctrl::{UblkCtrl, UblkCtrlBuilder};
use libublk::helpers::IoBuf;
use libublk::io::{BufDescList, UblkDev, UblkIOCtx, UblkQueue};
#[cfg(test)]
use libublk::sys::UBLK_F_USER_RECOVERY;
use libublk::sys::{
    UBLK_ATTR_VOLATILE_CACHE, UBLK_F_UNPRIVILEGED_DEV, UBLK_IO_F_FAILFAST_DEV,
    UBLK_IO_F_FAILFAST_DRIVER, UBLK_IO_F_FAILFAST_TRANSPORT, UBLK_IO_F_FUA, UBLK_IO_F_META,
    UBLK_IO_F_NOUNMAP, UBLK_IO_OP_DISCARD, UBLK_IO_OP_FLUSH, UBLK_IO_OP_READ, UBLK_IO_OP_WRITE,
    UBLK_IO_OP_WRITE_ZEROES, UBLK_PARAM_TYPE_BASIC, UBLK_PARAM_TYPE_DISCARD, ublk_param_basic,
    ublk_param_discard, ublk_params, ublksrv_io_desc,
};
use libublk::{BufDesc, UblkError, UblkFlags, UblkIORes};
use msfblk::{
    BackingDiscard, Clock, DEFAULT_IDLE_WAIT, DEFAULT_MAXIMUM_INTERVAL, HeapBudgetOptions,
    MaintenanceStep, MonotonicClock, Scheduler, SelectionMode, log_debug, log_info,
};
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Seek};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BLOCK_SHIFT: u8 = 12;
const LOGICAL_BLOCK_BYTES: u32 = 1 << BLOCK_SHIFT;
const SECTOR_SHIFT: u8 = 9;
const SECTORS_PER_BLOCK: u64 = 1 << (BLOCK_SHIFT - SECTOR_SHIFT);
// QUEUE_COUNT is a design invariant, not a tuning knob: the engine has one serialized writer
// and one write-back buffer, so a second queue would add a second thread contending for both.
const QUEUE_COUNT: u16 = 1;
const DEFAULT_MAX_REQUEST_BYTES: u32 = 131_072;
const DEFAULT_INFLIGHT_MEMORY_BYTES: u64 = 4 * 1024 * 1024;
// The engine caps the write-back buffer at 16 MiB (a release writes and fsyncs the whole buffer).
const MAX_WRITE_BUFFER_BYTES: u64 = 16 * 1024 * 1024;
// Bound request buffers to 338 blocks, format 4's payload limit, which is below format 5's
// 507-payload records (ADR-12). The paged engine may split one request across mapping-page
// groups before releasing its data records.
const MAX_REQUEST_BLOCKS: u32 = 338;
const MIN_QUEUE_DEPTH: u16 = 1;
// ublk_cmd.h caps queue depth at 4096 (UBLK_MAX_QUEUE_DEPTH).
const MAX_QUEUE_DEPTH: u16 = 4096;
/// The engine's claim error; the ublk lab compares the daemon's stderr with it exactly.
#[cfg(test)]
const BACKING_LOCKED_MESSAGE: &str = "backing file is already locked";
const QUEUE_RUNNING_IDLE: u8 = 0;
const QUEUE_RUNNING_IN_FLIGHT: u8 = 1;
const QUEUE_STOPPING: u8 = 2;
const SHUTDOWN_COMPLETION: i32 = -libc::ESHUTDOWN;
const SHUTDOWN_POLL_INTERVAL: Duration = Duration::from_millis(1);
const DEVICE_REMOVAL_TIMEOUT: Duration = Duration::from_secs(2);
const CONTROL_FLAGS: u64 = UBLK_F_UNPRIVILEGED_DEV as u64;
// Two ring slots beyond the queue depth: the maintenance timer and the cleaner wake-up poll.
const EXTRA_IOS: u16 = 2;
const MAINTENANCE_TIMER_SLOT: u16 = 0;
const CLEANER_WAKEUP_SLOT: u16 = 1;
// Target-io operation codes in libublk user data, so completions are classified before any
// tag indexes a request buffer.
const TARGET_OP_TIMER: u32 = 1;
const TARGET_OP_WAKEUP: u32 = 2;
/// How often the queue loop logs `event=reclaim_sample`: often enough to follow free space
/// through a benchmark window of about 40 s, rare enough to cost nothing.
const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
const DISCARD_GRANULARITY_BYTES: u32 = LOGICAL_BLOCK_BYTES;

static SIGTERM_REQUESTED: AtomicBool = AtomicBool::new(false);
/// SIGUSR1 asks the daemon to claim an externally grown backing file (ADR-08: no automatic
/// growth controller; the operator enlarges the file, then signals).
static GROWTH_REQUESTED: AtomicBool = AtomicBool::new(false);

unsafe extern "C" fn sigterm_handler(_signal: libc::c_int) {
    SIGTERM_REQUESTED.store(true, Ordering::Relaxed);
}

unsafe extern "C" fn sigusr1_handler(_signal: libc::c_int) {
    GROWTH_REQUESTED.store(true, Ordering::Relaxed);
}

struct SignalGuard {
    previous_term: libc::sigaction,
    previous_usr1: libc::sigaction,
    installed: bool,
}

impl SignalGuard {
    fn install() -> io::Result<Self> {
        SIGTERM_REQUESTED.store(false, Ordering::Relaxed);
        GROWTH_REQUESTED.store(false, Ordering::Relaxed);
        // SAFETY: each sigaction is initialized before use, the handlers have the required ABI,
        // and they perform only a lock-free atomic store.
        unsafe {
            let previous_term = Self::install_handler(libc::SIGTERM, sigterm_handler)?;
            let previous_usr1 = match Self::install_handler(libc::SIGUSR1, sigusr1_handler) {
                Ok(previous) => previous,
                Err(error) => {
                    libc::sigaction(libc::SIGTERM, &previous_term, std::ptr::null_mut());
                    return Err(error);
                }
            };
            Ok(Self {
                previous_term,
                previous_usr1,
                installed: true,
            })
        }
    }

    /// # Safety
    /// `handler` must be async-signal-safe.
    unsafe fn install_handler(
        signal: libc::c_int,
        handler: unsafe extern "C" fn(libc::c_int),
    ) -> io::Result<libc::sigaction> {
        // SAFETY: the caller's contract; the structures are zeroed before sigaction reads them.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = handler as *const () as usize;
            action.sa_flags = 0;
            if libc::sigemptyset(&mut action.sa_mask) != 0 {
                return Err(io::Error::last_os_error());
            }
            let mut previous = std::mem::zeroed();
            if libc::sigaction(signal, &action, &mut previous) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(previous)
        }
    }

    fn restore(mut self) -> io::Result<()> {
        self.restore_inner()
    }

    fn restore_inner(&mut self) -> io::Result<()> {
        if !self.installed {
            return Ok(());
        }
        // SAFETY: both previous actions were populated by successful sigaction calls.
        let restored = unsafe {
            libc::sigaction(libc::SIGTERM, &self.previous_term, std::ptr::null_mut()) == 0
                && libc::sigaction(libc::SIGUSR1, &self.previous_usr1, std::ptr::null_mut()) == 0
        };
        if !restored {
            return Err(io::Error::last_os_error());
        }
        self.installed = false;
        Ok(())
    }
}

impl Drop for SignalGuard {
    fn drop(&mut self) {
        let _ = self.restore_inner();
    }
}

struct DrainState {
    queue_phase: AtomicU8,
    queue_failed: AtomicBool,
    device_ready: AtomicBool,
    target_done: AtomicBool,
}

impl DrainState {
    fn new() -> Self {
        Self {
            queue_phase: AtomicU8::new(QUEUE_RUNNING_IDLE),
            queue_failed: AtomicBool::new(false),
            device_ready: AtomicBool::new(false),
            target_done: AtomicBool::new(false),
        }
    }

    fn begin_engine_work(&self) -> EngineWork<'_> {
        let in_flight = self
            .queue_phase
            .compare_exchange(
                QUEUE_RUNNING_IDLE,
                QUEUE_RUNNING_IN_FLIGHT,
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .ok()
            .map(|_| InFlightRequest(self));
        match in_flight {
            Some(in_flight)
                if !SIGTERM_REQUESTED.load(Ordering::Relaxed)
                    && !self.queue_failed.load(Ordering::Acquire) =>
            {
                EngineWork::Accepted(in_flight)
            }
            in_flight => EngineWork::Rejected(in_flight),
        }
    }

    fn stop_if_idle(&self) -> bool {
        match self.queue_phase.compare_exchange(
            QUEUE_RUNNING_IDLE,
            QUEUE_STOPPING,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => true,
            Err(QUEUE_STOPPING) => true,
            Err(_) => false,
        }
    }
}

enum EngineWork<'a> {
    Accepted(InFlightRequest<'a>),
    Rejected(Option<InFlightRequest<'a>>),
}

struct InFlightRequest<'a>(&'a DrainState);

impl Drop for InFlightRequest<'_> {
    fn drop(&mut self) {
        self.0
            .queue_phase
            .store(QUEUE_RUNNING_IDLE, Ordering::Release);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ServeConfig {
    max_request_bytes: u32,
    inflight_memory_bytes: u64,
    write_buffer_bytes: u64,
    mapping_cache_bytes: Option<u64>,
    /// Log bytes after which a checkpoint publishes; None keeps the engine default.
    checkpoint_after_bytes: Option<u64>,
    /// Heap budget as parts per million of the logical volume (ADR-08 default 1%).
    heap_ppm: u32,
    /// Replaces the proportional heap total.
    heap_bytes: Option<u64>,
    /// The cleaner's share for read windows and proposals.
    cleaner_bytes: Option<u64>,
    /// Backing bytes the segment state is preallocated for; None allows twice the backing.
    growth_capacity_bytes: Option<u64>,
    backing_discard: BackingDiscard,
    /// Gap without requests before idle maintenance runs.
    idle_wait: Duration,
    /// Longest stretch of continuous requests before maintenance runs anyway.
    maximum_maintenance_interval: Duration,
}

impl Default for ServeConfig {
    fn default() -> Self {
        Self {
            max_request_bytes: DEFAULT_MAX_REQUEST_BYTES,
            inflight_memory_bytes: DEFAULT_INFLIGHT_MEMORY_BYTES,
            write_buffer_bytes: msfblk::DEFAULT_FORMAT_WRITE_BUFFER_BYTES,
            mapping_cache_bytes: None,
            checkpoint_after_bytes: None,
            heap_ppm: msfblk::DEFAULT_HEAP_PROPORTION_PPM,
            heap_bytes: None,
            cleaner_bytes: None,
            growth_capacity_bytes: None,
            backing_discard: BackingDiscard::default(),
            idle_wait: DEFAULT_IDLE_WAIT,
            maximum_maintenance_interval: DEFAULT_MAXIMUM_INTERVAL,
        }
    }
}

impl ServeConfig {
    fn validate(self) -> io::Result<()> {
        if self.max_request_bytes == 0
            || !self.max_request_bytes.is_multiple_of(LOGICAL_BLOCK_BYTES)
            || self.max_request_bytes > MAX_REQUEST_BLOCKS * LOGICAL_BLOCK_BYTES
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--max-request-bytes must be a positive multiple of 4096 and at most 338 blocks",
            ));
        }
        if self.inflight_memory_bytes < u64::from(self.max_request_bytes) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--inflight-memory-bytes must hold at least one request",
            ));
        }
        if self.write_buffer_bytes == 0
            || !self
                .write_buffer_bytes
                .is_multiple_of(u64::from(LOGICAL_BLOCK_BYTES))
            || self.write_buffer_bytes > MAX_WRITE_BUFFER_BYTES
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--write-buffer-bytes must be a positive multiple of 4096 and at most 16 MiB",
            ));
        }
        if self.heap_ppm == 0 || self.heap_ppm > 1_000_000 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--heap-ppm must be between 1 and 1000000",
            ));
        }
        if self.idle_wait.is_zero() || self.idle_wait > self.maximum_maintenance_interval {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--idle-wait-us must be positive and at most --max-maintenance-interval-ms",
            ));
        }
        Ok(())
    }

    fn volume_open_options(self) -> msfblk::VolumeOpenOptions {
        msfblk::VolumeOpenOptions {
            write_buffer_bytes: self.write_buffer_bytes,
            cache_budget_bytes: self.mapping_cache_bytes,
            heap: HeapBudgetOptions {
                proportion_ppm: self.heap_ppm,
                total_bytes: self.heap_bytes,
                cleaner_bytes: self.cleaner_bytes,
            },
            growth_capacity_bytes: self.growth_capacity_bytes,
            backing_discard: self.backing_discard,
            // The daemon runs the threaded cleaner; `serve --deterministic` arrives with
            // TODO-1 step 3.
            cleaner: msfblk::CleanerMode::Thread,
            checkpoint_after_bytes: self
                .checkpoint_after_bytes
                .unwrap_or(msfblk::VolumeOpenOptions::default().checkpoint_after_bytes),
        }
    }

    fn queue_depth(self) -> u16 {
        let depth = self.inflight_memory_bytes / u64::from(self.max_request_bytes);
        let depth = depth.clamp(u64::from(MIN_QUEUE_DEPTH), u64::from(MAX_QUEUE_DEPTH));
        u16::try_from(depth).unwrap_or(MAX_QUEUE_DEPTH)
    }

    fn buffer_memory_bytes(self) -> u64 {
        u64::from(self.queue_depth()) * u64::from(self.max_request_bytes)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum CliCommand {
    Serve {
        backing_path: PathBuf,
        device_id: i32,
        config: ServeConfig,
    },
    Delete {
        device_id: i32,
    },
    Format {
        backing_path: PathBuf,
        sizes: FormatSizes,
    },
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> io::Result<CliCommand> {
    let mut args = args.into_iter();
    let program = args.next().unwrap_or_else(|| OsString::from("msfblkd"));
    let usage = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "usage: {} serve <backing> <device-id> [--max-request-bytes N] [--inflight-memory-bytes N] [--write-buffer-bytes N] [--mapping-cache-bytes N] [--checkpoint-after-bytes N] [--heap-ppm N] [--heap-bytes N] [--cleaner-bytes N] [--growth-capacity-bytes N] [--backing-discard off|punch] [--idle-wait-us N] [--max-maintenance-interval-ms N] | delete <device-id> | format <new-regular-file> --size-mib N --prealloc-mib N [--min-logical-fill-factor PERCENT] | format <block-device> --size-mib N --block-device [--min-logical-fill-factor PERCENT]",
                PathBuf::from(&program).display()
            ),
        )
    };

    let command = args.next().ok_or_else(&usage)?;
    let command = match command.to_str() {
        Some("serve") => {
            let backing_path = PathBuf::from(args.next().ok_or_else(&usage)?);
            let device_id = parse_serve_device_id(&args.next().ok_or_else(&usage)?)?;
            let config = parse_serve_config(&mut args, &usage)?;
            CliCommand::Serve {
                backing_path,
                device_id,
                config,
            }
        }
        Some("delete") => {
            let command = CliCommand::Delete {
                device_id: parse_delete_device_id(&args.next().ok_or_else(&usage)?)?,
            };
            if args.next().is_some() {
                return Err(usage());
            }
            command
        }
        Some("format") => {
            let backing_path = PathBuf::from(args.next().ok_or_else(&usage)?);
            let sizes = parse_format_sizes(&mut args, &usage)?;
            CliCommand::Format {
                backing_path,
                sizes,
            }
        }
        _ => return Err(usage()),
    };
    Ok(command)
}

/// Where `format` writes the volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormatTarget {
    /// Creates a sparse regular file of this length. Never touches an existing path.
    NewFile { backing_bytes: u64 },
    /// Formats an existing block device in place and uses all of it. The explicit flag keeps a
    /// mistyped path from overwriting a device.
    BlockDevice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FormatSizes {
    target: FormatTarget,
    volume_bytes: u64,
    min_logical_fill: u8,
}

/// Raw bytes set the declared length of a sparse backing file. They do not reserve host space.
fn parse_format_sizes(
    args: &mut impl Iterator<Item = OsString>,
    usage: &impl Fn() -> io::Error,
) -> io::Result<FormatSizes> {
    const MIB: u64 = 1024 * 1024;
    let mut backing_bytes = None;
    let mut volume_bytes = None;
    let mut min_logical_fill = None;
    let mut block_device = false;
    while let Some(flag) = args.next() {
        if flag == "--block-device" && !block_device {
            block_device = true;
            continue;
        }
        let value = args.next().ok_or_else(usage)?;
        let size = match flag.to_str() {
            Some("--prealloc-mib") => &mut backing_bytes,
            Some("--size-mib") => &mut volume_bytes,
            Some("--min-logical-fill-factor") if min_logical_fill.is_none() => {
                let fill = value
                    .to_str()
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|percent| (1..=100).contains(percent))
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "--min-logical-fill-factor must be an integer from 1 to 100",
                        )
                    })?;
                min_logical_fill = Some(fill);
                continue;
            }
            _ => return Err(usage()),
        };
        if size.is_some() {
            return Err(usage());
        }
        *size = Some(parse_bytes(&value)?.checked_mul(MIB).ok_or_else(usage)?);
    }
    let target = match (backing_bytes, block_device) {
        (Some(backing_bytes), false) => FormatTarget::NewFile { backing_bytes },
        (None, true) => FormatTarget::BlockDevice,
        _ => return Err(usage()),
    };
    Ok(FormatSizes {
        target,
        volume_bytes: volume_bytes.ok_or_else(usage)?,
        min_logical_fill: min_logical_fill.unwrap_or(100),
    })
}

fn parse_serve_config(
    args: &mut impl Iterator<Item = OsString>,
    usage: &impl Fn() -> io::Error,
) -> io::Result<ServeConfig> {
    let mut config = ServeConfig::default();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(usage)?;
        match flag.to_str() {
            Some("--max-request-bytes") => {
                config.max_request_bytes =
                    u32::try_from(parse_bytes(&value)?).map_err(|_| usage())?;
            }
            Some("--inflight-memory-bytes") => {
                config.inflight_memory_bytes = parse_bytes(&value)?;
            }
            Some("--write-buffer-bytes") => {
                config.write_buffer_bytes = parse_bytes(&value)?;
            }
            Some("--mapping-cache-bytes") => {
                config.mapping_cache_bytes = Some(parse_bytes(&value)?);
            }
            Some("--checkpoint-after-bytes") => {
                config.checkpoint_after_bytes = Some(parse_bytes(&value)?);
            }
            Some("--heap-ppm") => {
                config.heap_ppm = u32::try_from(parse_bytes(&value)?).map_err(|_| usage())?;
            }
            Some("--heap-bytes") => {
                config.heap_bytes = Some(parse_bytes(&value)?);
            }
            Some("--cleaner-bytes") => {
                config.cleaner_bytes = Some(parse_bytes(&value)?);
            }
            Some("--growth-capacity-bytes") => {
                config.growth_capacity_bytes = Some(parse_bytes(&value)?);
            }
            Some("--backing-discard") => {
                config.backing_discard = match value.to_str() {
                    Some("off") => BackingDiscard::Off,
                    Some("punch") => BackingDiscard::HolePunch,
                    _ => return Err(usage()),
                };
            }
            Some("--idle-wait-us") => {
                config.idle_wait = Duration::from_micros(parse_bytes(&value)?);
            }
            Some("--max-maintenance-interval-ms") => {
                config.maximum_maintenance_interval = Duration::from_millis(parse_bytes(&value)?);
            }
            _ => return Err(usage()),
        }
    }
    config.validate()?;
    Ok(config)
}

fn parse_i32(value: &OsStr) -> io::Result<i32> {
    value
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid device ID"))?
        .parse::<i32>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid device ID"))
}

fn parse_serve_device_id(value: &OsStr) -> io::Result<i32> {
    let id = parse_i32(value)?;
    if id < -1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "serve device ID must be -1 or non-negative",
        ));
    }
    Ok(id)
}

fn parse_delete_device_id(value: &OsStr) -> io::Result<i32> {
    let id = parse_i32(value)?;
    if id < 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "delete device ID must be non-negative",
        ));
    }
    Ok(id)
}

fn parse_bytes(value: &OsStr) -> io::Result<u64> {
    value
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid byte size"))?
        .parse::<u64>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid byte size"))
}

fn controller_builder(device_id: i32, config: ServeConfig) -> UblkCtrlBuilder<'static> {
    UblkCtrlBuilder::default()
        .name("msfblk")
        .id(device_id)
        .nr_queues(QUEUE_COUNT)
        .depth(config.queue_depth())
        .io_buf_bytes(config.max_request_bytes)
        .ctrl_flags(CONTROL_FLAGS)
        .dev_flags(UblkFlags::UBLK_DEV_F_ADD_DEV)
}

struct TargetConfiguration {
    device_bytes: u64,
    parameters: ublk_params,
}

fn target_configuration(volume_blocks: u32, max_request_bytes: u32) -> TargetConfiguration {
    let max_sectors = max_request_bytes >> SECTOR_SHIFT;
    TargetConfiguration {
        device_bytes: u64::from(volume_blocks) * u64::from(LOGICAL_BLOCK_BYTES),
        parameters: ublk_params {
            types: UBLK_PARAM_TYPE_BASIC | UBLK_PARAM_TYPE_DISCARD,
            basic: ublk_param_basic {
                attrs: UBLK_ATTR_VOLATILE_CACHE,
                logical_bs_shift: BLOCK_SHIFT,
                physical_bs_shift: BLOCK_SHIFT,
                io_opt_shift: BLOCK_SHIFT,
                io_min_shift: BLOCK_SHIFT,
                max_sectors,
                dev_sectors: u64::from(volume_blocks) * SECTORS_PER_BLOCK,
                ..Default::default()
            },
            // Discards and write-zeroes unmap whole logical blocks; one range per request.
            discard: ublk_param_discard {
                discard_alignment: 0,
                discard_granularity: DISCARD_GRANULARITY_BYTES,
                max_discard_sectors: max_sectors,
                max_write_zeroes_sectors: max_sectors,
                max_discard_segments: 1,
                reserved0: 0,
            },
            ..Default::default()
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    Read { lba: u32, blocks: u32 },
    Write { lba: u32, blocks: u32, fua: bool },
    Flush,
    Discard { lba: u32, blocks: u32 },
    WriteZeroes { lba: u32, blocks: u32, fua: bool },
}

/// Names the ublk opcode for diagnostics; unknown opcodes keep their number.
fn operation_name(op_flags: u32) -> &'static str {
    match op_flags & 0xff {
        UBLK_IO_OP_READ => "read",
        UBLK_IO_OP_WRITE => "write",
        UBLK_IO_OP_FLUSH => "flush",
        UBLK_IO_OP_DISCARD => "discard",
        UBLK_IO_OP_WRITE_ZEROES => "write_zeroes",
        _ => "unsupported",
    }
}

fn decode_request(descriptor: &ublksrv_io_desc, dev_sectors: u64) -> Result<Request, i32> {
    let operation = descriptor.op_flags & 0xff;
    let flags = descriptor.op_flags & !0xff;
    let allowed_hints = match operation {
        // Linux blk_types.h defines FAILFAST as no driver retries; this adapter never retries reads.
        UBLK_IO_OP_READ => {
            UBLK_IO_F_META
                | UBLK_IO_F_FAILFAST_DEV
                | UBLK_IO_F_FAILFAST_TRANSPORT
                | UBLK_IO_F_FAILFAST_DRIVER
        }
        // FUA is a per-write durability request under the advertised volatile cache: release now.
        UBLK_IO_OP_WRITE => UBLK_IO_F_META | UBLK_IO_F_FUA,
        // Unmapped blocks read as zeros either way, so NOUNMAP changes nothing here.
        UBLK_IO_OP_WRITE_ZEROES => UBLK_IO_F_NOUNMAP | UBLK_IO_F_FUA,
        _ => 0,
    };
    if flags & !allowed_hints != 0 {
        return Err(-libc::EOPNOTSUPP);
    }

    match operation {
        UBLK_IO_OP_READ | UBLK_IO_OP_WRITE | UBLK_IO_OP_DISCARD | UBLK_IO_OP_WRITE_ZEROES => {
            let nr_sectors = u64::from(descriptor.nr_sectors);
            if nr_sectors == 0
                || !nr_sectors.is_multiple_of(SECTORS_PER_BLOCK)
                || !descriptor.start_sector.is_multiple_of(SECTORS_PER_BLOCK)
                || descriptor.start_sector > dev_sectors
                || nr_sectors > dev_sectors - descriptor.start_sector
            {
                return Err(-libc::EINVAL);
            }
            let lba = u32::try_from(descriptor.start_sector / SECTORS_PER_BLOCK)
                .map_err(|_| -libc::EINVAL)?;
            let blocks =
                u32::try_from(nr_sectors / SECTORS_PER_BLOCK).map_err(|_| -libc::EINVAL)?;
            let fua = flags & UBLK_IO_F_FUA != 0;
            Ok(match operation {
                UBLK_IO_OP_READ => Request::Read { lba, blocks },
                UBLK_IO_OP_WRITE => Request::Write { lba, blocks, fua },
                UBLK_IO_OP_DISCARD => Request::Discard { lba, blocks },
                _ => Request::WriteZeroes { lba, blocks, fua },
            })
        }
        UBLK_IO_OP_FLUSH => Ok(Request::Flush),
        _ => Err(-libc::EOPNOTSUPP),
    }
}

fn engine_error(error: io::Error) -> i32 {
    if error.raw_os_error() == Some(libc::ENOSPC) {
        -libc::ENOSPC
    } else {
        -libc::EIO
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RequestOutcome {
    completion: i32,
    fatal: bool,
}

const LOGICAL_BLOCK_USIZE: usize = LOGICAL_BLOCK_BYTES as usize;

fn handle_request(
    volume: &mut msfblk::Volume,
    descriptor: &ublksrv_io_desc,
    buffer: &mut [u8],
) -> RequestOutcome {
    let dev_sectors = u64::from(volume.volume_blocks()) * SECTORS_PER_BLOCK;
    let request = match decode_request(descriptor, dev_sectors) {
        Ok(request) => request,
        Err(completion) => {
            eprintln!(
                "request rejected: op_flags={:#x} start_sector={} nr_sectors={} errno={completion}",
                descriptor.op_flags, descriptor.start_sector, descriptor.nr_sectors
            );
            return RequestOutcome {
                completion,
                fatal: false,
            };
        }
    };
    let mut outcome = match request {
        Request::Read { lba, blocks } => transfer_blocks(buffer, blocks, |index, block| {
            volume.read_block(lba + index, block)
        }),
        Request::Write { lba, blocks, fua } => {
            let outcome = transfer_blocks(buffer, blocks, |index, block| {
                volume.write_block(lba + index, block)
            });
            if fua && outcome.completion >= 0 {
                complete_flush(volume.flush(), outcome.completion)
            } else {
                outcome
            }
        }
        Request::Flush => complete_flush(volume.flush(), 0),
        Request::Discard { lba, blocks } => complete_unmap(volume.discard_blocks(lba, blocks)),
        Request::WriteZeroes { lba, blocks, fua } => {
            let outcome = complete_unmap(volume.write_zeroes(lba, blocks));
            if fua && outcome.completion >= 0 {
                complete_flush(volume.flush(), outcome.completion)
            } else {
                outcome
            }
        }
    };
    // Preserve ENOSPC in the completion. Only capacity exhaustion in an otherwise
    // healthy engine is nonfatal; an uncertain backing operation latches the volume.
    outcome.fatal |= volume.is_failed();
    outcome
}

/// Discards carry no data: success completes with zero.
fn complete_unmap(result: io::Result<()>) -> RequestOutcome {
    match result {
        Ok(()) => RequestOutcome {
            completion: 0,
            fatal: false,
        },
        Err(error) => {
            let completion = engine_error(error);
            RequestOutcome {
                completion,
                fatal: completion != -libc::ENOSPC,
            }
        }
    }
}

fn transfer_blocks(
    buffer: &mut [u8],
    blocks: u32,
    mut transfer: impl FnMut(u32, &mut [u8; LOGICAL_BLOCK_USIZE]) -> io::Result<()>,
) -> RequestOutcome {
    let needed = blocks as usize * LOGICAL_BLOCK_USIZE;
    if buffer.len() < needed {
        return RequestOutcome {
            completion: -libc::EIO,
            fatal: true,
        };
    }
    for index in 0..blocks {
        let start = index as usize * LOGICAL_BLOCK_USIZE;
        let block = match <&mut [u8; LOGICAL_BLOCK_USIZE]>::try_from(
            &mut buffer[start..start + LOGICAL_BLOCK_USIZE],
        ) {
            Ok(block) => block,
            Err(_) => {
                return RequestOutcome {
                    completion: -libc::EIO,
                    fatal: true,
                };
            }
        };
        if let Err(error) = transfer(index, block) {
            let completion = engine_error(error);
            return RequestOutcome {
                completion,
                fatal: completion != -libc::ENOSPC,
            };
        }
    }
    RequestOutcome {
        completion: needed as i32,
        fatal: false,
    }
}

fn complete_flush(result: io::Result<()>, completion: i32) -> RequestOutcome {
    match result {
        Ok(()) => RequestOutcome {
            completion,
            fatal: false,
        },
        Err(error) => RequestOutcome {
            completion: engine_error(error),
            fatal: true,
        },
    }
}

fn handle_queue_request(
    volume: &mut msfblk::Volume,
    descriptor: &ublksrv_io_desc,
    buffer: &mut [u8],
    drain: &DrainState,
    queue_error: &mut Option<io::Error>,
) -> i32 {
    let outcome = handle_request(volume, descriptor, buffer);
    if outcome.fatal {
        drain.queue_failed.store(true, Ordering::Release);
        queue_error.get_or_insert_with(|| {
            io::Error::other(format!(
                "fatal request: op_flags={:#x} errno={}",
                descriptor.op_flags, outcome.completion
            ))
        });
    }
    outcome.completion
}

fn complete_fetched_request<C, E>(
    work: EngineWork<'_>,
    context: &mut C,
    engine_work: impl FnOnce(&mut C) -> i32,
    complete: impl FnOnce(&mut C, i32) -> Result<(), E>,
) -> Result<(), E> {
    let (result, in_flight) = match work {
        EngineWork::Accepted(in_flight) => (engine_work(context), Some(in_flight)),
        EngineWork::Rejected(in_flight) => (SHUTDOWN_COMPLETION, in_flight),
    };
    let completion = complete(context, result);
    drop(in_flight);
    completion
}

fn combine_shutdown_results(
    queue_result: io::Result<()>,
    close_result: io::Result<()>,
) -> io::Result<()> {
    match (queue_result, close_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(queue_error), Err(close_error)) => Err(io::Error::other(format!(
            "queue failed: {queue_error}; volume close failed: {close_error}"
        ))),
    }
}

fn combine_daemon_results(
    target_result: io::Result<()>,
    readiness_result: io::Result<()>,
    stop_result: io::Result<()>,
    shutdown_result: io::Result<()>,
    removal_result: io::Result<()>,
    restore_result: io::Result<()>,
) -> io::Result<()> {
    let results = [
        ("target", target_result),
        ("readiness", readiness_result),
        ("stop", stop_result),
        ("shutdown", shutdown_result),
        ("device removal", removal_result),
        ("signal restoration", restore_result),
    ];
    let failures: Vec<_> = results
        .into_iter()
        .filter_map(|(step, result)| result.err().map(|error| format!("{step} failed: {error}")))
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other(failures.join("; ")))
    }
}

struct QueueState {
    volume: Option<msfblk::Volume>,
    result: Option<io::Result<()>>,
}

type SharedQueueState = Arc<Mutex<QueueState>>;

fn ublk_error(error: UblkError) -> io::Error {
    io::Error::other(error)
}

fn store_queue_result(state: &SharedQueueState, result: io::Result<()>) {
    match state.lock() {
        Ok(mut state) => state.result = Some(result),
        Err(_) => eprintln!("msfblkd: queue state lock poisoned"),
    }
}

fn close_after_queue(
    state: &SharedQueueState,
    volume: msfblk::Volume,
    queue_result: io::Result<()>,
) {
    store_queue_result(
        state,
        combine_shutdown_results(queue_result, volume.close()),
    );
}

/// Maintenance scheduling inside the queue loop: timeout SQEs that fire at the scheduler's
/// hints and one poll SQE on the cleaner's wake-up descriptor. Both complete as target I/O,
/// classified by operation code before any tag indexes a request buffer.
///
/// The timer generation in `user_data`. libublk 0.4.8's `UblkIOCtx::build_user_data` computes
/// `tgt_data << 24` in `u32` before widening to `u64`, so only the low 8 bits of the generation
/// survive. Comparing more bits made every timer after the 255th look stale, and a stale timer
/// isn't re-armed, so maintenance stopped (BUG-4).
fn timer_generation(user_data: u64) -> u8 {
    ((user_data >> 24) & 0xff) as u8
}

/// Timers carry a generation: when a request arrives while the armed timer is far away, a
/// short timer is armed for the idle wait and the far one is ignored when it fires. That costs
/// one SQE per burst of requests, never one per request.
struct Maintenance<'c> {
    clock: &'c dyn Clock,
    scheduler: Scheduler,
    /// Referenced by timeout SQEs until the ring flushes them; two generations can be pending.
    timers: [Box<types::Timespec>; 2],
    /// Wraps at 256: libublk keeps only 8 bits of it in the user data (see `timer_generation`).
    generation: u8,
    /// Whether the newest timer fires within one idle wait of arming.
    timer_short: bool,
    timer_tag: u16,
    wakeup_tag: u16,
    wakeup_fd: i32,
    slice: Duration,
    ticks: u64,
    wakeups: u64,
    /// Ticks that ran maintenance because the maximum interval passed under continuous requests.
    due_ticks: u64,
    /// Ticks that ran maintenance under continuous requests because the active cleaner runs.
    active_ticks: u64,
    growths: u64,
    stale_timers: u64,
    last_step: Option<MaintenanceStep>,
    started: Instant,
    last_sample: Instant,
}

impl<'c> Maintenance<'c> {
    fn new(config: ServeConfig, depth: u16, wakeup_fd: i32, clock: &'c dyn Clock) -> Self {
        Self {
            clock,
            scheduler: Scheduler::new(
                clock.now(),
                config.idle_wait,
                config.maximum_maintenance_interval,
            ),
            timers: [
                Box::new(types::Timespec::new()),
                Box::new(types::Timespec::new()),
            ],
            generation: 0,
            timer_short: false,
            timer_tag: depth + MAINTENANCE_TIMER_SLOT,
            wakeup_tag: depth + CLEANER_WAKEUP_SLOT,
            wakeup_fd,
            slice: config.idle_wait,
            ticks: 0,
            wakeups: 0,
            due_ticks: 0,
            active_ticks: 0,
            growths: 0,
            stale_timers: 0,
            last_step: None,
            started: clock.now(),
            last_sample: clock.now(),
        }
    }

    /// Logs the cleaning state once per `SAMPLE_INTERVAL`, so a run shows how free space and
    /// cleaning evolve, not only the totals at shutdown. Ticks fire at least once per maximum
    /// maintenance interval, so the samples are at most that late.
    fn sample(&mut self, volume: &msfblk::Volume, now: Instant) {
        if now.saturating_duration_since(self.last_sample) < SAMPLE_INTERVAL {
            return;
        }
        self.last_sample = now;
        let stats = volume.reclaim_stats();
        let writes = volume.log_writes();
        log_info!(
            "event=reclaim_sample elapsed_ms={} free_segments={} active={} user_blocks={} relocation_blocks={} metadata_blocks={} segments_freed={} publications={} pressure_steps={} pressure_waits={} throttle_steps={} throttle_waits={} active_ticks={}",
            now.saturating_duration_since(self.started).as_millis(),
            volume.free_segments(),
            u8::from(volume.active_cleaner()),
            writes.user_payload_blocks,
            writes.relocation_payload_blocks,
            writes.metadata_blocks,
            stats.segments_freed_total,
            stats.barrier_publications,
            stats.pressure_steps,
            stats.pressure_waits,
            stats.throttle_steps,
            stats.throttle_waits,
            self.active_ticks,
        );
    }

    /// Arms the next timer: soon when maintenance has work or requests were just completed,
    /// else at the deadline.
    /// Arms the next timer: at the wait hint while requests flow or maintenance has work, so
    /// the idle gap after a burst is detected; at the deadline when the volume is idle with
    /// nothing to do.
    fn arm_timer(
        &mut self,
        queue: &UblkQueue,
        volume: &msfblk::Volume,
        now: Instant,
    ) -> Result<(), UblkError> {
        let work_pending = volume.maintenance_ready()
            || !matches!(
                self.last_step,
                Some(MaintenanceStep::Idle | MaintenanceStep::Waiting)
            );
        let wait = if work_pending || !self.scheduler.idle(now) {
            self.scheduler.wait_hint(now)
        } else {
            self.scheduler.until_deadline(now)
        };
        self.arm_timer_for(queue, wait)
    }

    /// Starts the next timer generation for `wait`. Returns its user data and Timespec slot.
    fn next_timer(&mut self, wait: Duration) -> (u64, usize) {
        self.generation = self.generation.wrapping_add(1);
        self.timer_short = wait <= self.scheduler.idle_wait();
        let slot = usize::from(self.generation % 2);
        *self.timers[slot] = types::Timespec::new()
            .sec(wait.as_secs())
            .nsec(wait.subsec_nanos());
        let user_data = UblkIOCtx::build_user_data(
            self.timer_tag,
            TARGET_OP_TIMER,
            u32::from(self.generation),
            true,
        );
        (user_data, slot)
    }

    fn arm_timer_for(&mut self, queue: &UblkQueue, wait: Duration) -> Result<(), UblkError> {
        let (user_data, slot) = self.next_timer(wait);
        let entry = opcode::Timeout::new(&*self.timers[slot])
            .flags(types::TimeoutFlags::ETIME_SUCCESS)
            .build()
            .user_data(user_data);
        queue.ublk_submit_sqe_sync(entry)
    }

    /// Whether a timer completion belongs to the newest generation.
    fn timer_is_current(&mut self, user_data: u64) -> bool {
        if timer_generation(user_data) == self.generation {
            true
        } else {
            self.stale_timers += 1;
            false
        }
    }

    /// A request completed: make sure a timer fires within one idle wait.
    fn request_completed(&mut self, queue: &UblkQueue, now: Instant) -> Result<(), UblkError> {
        self.scheduler.request_completed(now);
        if self.timer_short {
            return Ok(());
        }
        let wait = self.scheduler.idle_wait();
        self.arm_timer_for(queue, wait)
    }

    fn arm_wakeup(&self, queue: &UblkQueue) -> Result<(), UblkError> {
        let entry = opcode::PollAdd::new(types::Fd(self.wakeup_fd), libc::POLLIN as u32)
            .build()
            .user_data(UblkIOCtx::build_user_data(
                self.wakeup_tag,
                TARGET_OP_WAKEUP,
                0,
                true,
            ));
        queue.ublk_submit_sqe_sync(entry)
    }

    /// Runs maintenance when the queue is idle, the active cleaner runs or the maximum interval
    /// has passed. While the active cleaner runs, every tick applies what the cleaner has read so
    /// far, so cleaning keeps pace with the writes instead of waiting until a write runs out of
    /// room.
    fn tick(&mut self, volume: &mut msfblk::Volume, now: Instant) -> Result<(), io::Error> {
        self.sample(volume, now);
        let idle = self.scheduler.idle(now);
        let active = volume.active_cleaner();
        if !idle && !active && !self.scheduler.maintenance_due(now) {
            // Not yet: take the cleaner's reports and clear its wake-up, or the re-armed poll
            // would complete at once and spin until the deadline.
            return volume.poll_cleaner_events();
        }
        if GROWTH_REQUESTED.swap(false, Ordering::Relaxed) {
            self.claim_growth(volume);
        }
        self.ticks += 1;
        match (idle, active) {
            (true, _) => {}
            (false, true) => self.active_ticks += 1,
            (false, false) => self.due_ticks += 1,
        }
        // Once on, the active cleaner runs without stopping until free space reaches its stop
        // threshold, in idle gaps too: it takes the emptiest victims, idle cleaning only those a
        // quarter dead.
        let mode = if active {
            SelectionMode::Active
        } else {
            SelectionMode::Idle
        };
        // Under requests, one step per tick: a step copies at most one chunk, so a request waits
        // for at most one chunk of cleaning. Writes that find the cleaner behind run more steps
        // themselves (see `Volume::throttle_write`). Idle gaps get the whole slice.
        let slice = if idle { self.slice } else { Duration::ZERO };
        let step = volume.maintain_for(mode, slice, self.clock);
        let lateness = self.scheduler.maintained(now);
        if lateness > self.slice {
            log_debug!(
                "event=maintenance_late lateness_us={}",
                lateness.as_micros()
            );
        }
        match step {
            Ok(step) => {
                self.last_step = Some(step);
                Ok(())
            }
            // Space that maintenance cannot free is reported by the next write, not here.
            Err(error) if !volume.is_failed() && error.raw_os_error() == Some(libc::ENOSPC) => {
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Claims the backing file's current length after SIGUSR1.
    fn claim_growth(&mut self, volume: &mut msfblk::Volume) {
        let result = volume
            .backing_len()
            .and_then(|bytes| volume.grow_backing(bytes).map(|()| bytes));
        match result {
            Ok(bytes) => {
                self.growths += 1;
                log_info!("event=backing_growth_claimed backing_bytes={bytes}");
            }
            Err(error) => log_info!("event=backing_growth_rejected error={error}"),
        }
    }

    fn summary(&self) -> String {
        format!(
            "maintenance_ticks={} maintenance_due_ticks={} maintenance_active_ticks={} cleaner_wakeups={} stale_timers={} maintenance_runs={} maintenance_worst_lateness_us={} maintenance_total_lateness_us={} growths_claimed={} last_step={:?}",
            self.ticks,
            self.due_ticks,
            self.active_ticks,
            self.wakeups,
            self.stale_timers,
            self.scheduler.maintenance_runs(),
            self.scheduler.worst_lateness().as_micros(),
            self.scheduler.total_lateness().as_micros(),
            self.growths,
            self.last_step,
        )
    }
}

fn run_queue(
    qid: u16,
    dev: &UblkDev,
    state: SharedQueueState,
    drain: Arc<DrainState>,
    config: ServeConfig,
) {
    let volume = match state.lock() {
        Ok(mut state) => state.volume.take(),
        Err(_) => {
            drain.queue_failed.store(true, Ordering::Release);
            eprintln!("msfblkd: queue state lock poisoned");
            return;
        }
    };
    let Some(mut volume) = volume else {
        drain.queue_failed.store(true, Ordering::Release);
        store_queue_result(&state, Err(io::Error::other("volume is not available")));
        return;
    };

    let depth = config.queue_depth();
    let mut buffers: Vec<IoBuf<u8>> = (0..depth)
        .map(|_| IoBuf::<u8>::new(config.max_request_bytes as usize))
        .collect();
    let queue = match UblkQueue::new(qid, dev)
        .and_then(|queue| queue.submit_fetch_commands_unified(BufDescList::Slices(Some(&buffers))))
    {
        Ok(queue) => queue,
        Err(error) => {
            drain.queue_failed.store(true, Ordering::Release);
            close_after_queue(&state, volume, Err(ublk_error(error)));
            return;
        }
    };

    let mut queue_error = None;
    let mut requests = request_counts::RequestCounts::new();
    let clock = MonotonicClock;
    let mut maintenance = Maintenance::new(
        config,
        depth,
        volume
            .cleaner_wakeup_fd()
            .expect("the daemon opens the volume with the threaded cleaner"),
        &clock,
    );
    // The first tick runs after one idle wait, then maintenance settles into its own cadence.
    if let Err(error) = maintenance
        .arm_timer_for(&queue, config.idle_wait)
        .and_then(|()| maintenance.arm_wakeup(&queue))
    {
        drain.queue_failed.store(true, Ordering::Release);
        queue_error = Some(ublk_error(error));
    }
    queue.wait_and_handle_io(|queue, tag, context| {
        if context.is_tgt_io() {
            // Nothing is re-armed once the queue stops. libublk leaves the loop only when the
            // submission queue is empty after the last command aborted, and a timer or poll
            // pushed here would keep it non-empty; its completion would push the next one, and
            // the queue would never exit (BUG-5).
            if queue.is_stopping() {
                return;
            }
            let now = clock.now();
            let operation = UblkIOCtx::user_data_to_op(context.user_data());
            let rearm = match operation {
                TARGET_OP_TIMER if !maintenance.timer_is_current(context.user_data()) => Ok(()),
                TARGET_OP_TIMER => {
                    let ticked = maintenance.tick(&mut volume, now);
                    if let Err(error) = ticked {
                        drain.queue_failed.store(true, Ordering::Release);
                        queue_error.get_or_insert(error);
                    }
                    maintenance.arm_timer(queue, &volume, now)
                }
                TARGET_OP_WAKEUP => {
                    maintenance.wakeups += 1;
                    let ticked = maintenance.tick(&mut volume, now);
                    if let Err(error) = ticked {
                        drain.queue_failed.store(true, Ordering::Release);
                        queue_error.get_or_insert(error);
                    }
                    maintenance.arm_wakeup(queue)
                }
                _ => Ok(()),
            };
            if let Err(error) = rearm {
                drain.queue_failed.store(true, Ordering::Release);
                queue_error.get_or_insert(ublk_error(error));
            }
            return;
        }
        let before_ready = !drain.device_ready.load(Ordering::Acquire);
        let descriptor = *queue.get_iod(tag);
        let op_flags = descriptor.op_flags;
        let mut context = (&mut volume, buffers[tag as usize].as_mut_slice());
        let work = drain.begin_engine_work();
        let cancelled = matches!(&work, EngineWork::Rejected(_));
        let completion = complete_fetched_request(
            work,
            &mut context,
            |(volume, buffer)| {
                handle_queue_request(volume, queue.get_iod(tag), buffer, &drain, &mut queue_error)
            },
            |(_, buffer), result| {
                requests.record(op_flags, descriptor.nr_sectors, before_ready, result, cancelled);
                log_debug!(
                    "event=request tag={tag} op={} op_flags={op_flags:#x} start_sector={} nr_sectors={} completion={result} cancelled={cancelled}",
                    operation_name(op_flags),
                    descriptor.start_sector,
                    descriptor.nr_sectors
                );
                queue.complete_io_cmd_unified(
                    tag,
                    BufDesc::Slice(buffer),
                    Ok(UblkIORes::Result(result)),
                )
            },
        );
        if let Err(error) = completion {
            drain.queue_failed.store(true, Ordering::Release);
            if queue_error.is_none() {
                queue_error = Some(ublk_error(error));
            }
        }
        if queue.is_stopping() {
            return;
        }
        if let Err(error) = maintenance.request_completed(queue, clock.now()) {
            drain.queue_failed.store(true, Ordering::Release);
            queue_error.get_or_insert(ublk_error(error));
        }
    });

    if let Err(error) = requests.report(&mut io::stderr().lock()) {
        queue_error = Some(io::Error::other(format!(
            "request evidence failed: {error}; queue error: {queue_error:?}"
        )));
    }
    log_info!("event=request_totals {}", requests.totals().summary());
    log_info!("event=release_stats {}", volume.release_stats().summary());
    log_info!(
        "event=mapping_stats phase=before_close {}",
        volume.mapping_stats().summary()
    );
    log_info!("event=maintenance {}", maintenance.summary());
    log_info!("event=reclaim_stats {}", volume.reclaim_stats().summary());
    log_info!("event=log_writes {}", volume.log_writes().summary());
    log_info!("event=heap_budget {}", volume.heap_budget().summary());
    match volume.space_usage() {
        Ok(usage) => log_info!("event=space phase=shutdown {}", usage.summary()),
        Err(error) => log_info!("event=space phase=shutdown error={error}"),
    }
    close_after_queue(&state, volume, queue_error.map_or(Ok(()), Err));
}

fn stop_device(device_id: i32) -> io::Result<()> {
    UblkCtrl::new_simple(device_id)
        .map_err(ublk_error)?
        .kill_dev()
        .map(|_| ())
        .map_err(ublk_error)
}

fn wait_for_stop(
    device_id: i32,
    drain: &DrainState,
    clock: &dyn Clock,
    stop_device: impl FnOnce(i32) -> io::Result<()>,
) -> io::Result<()> {
    loop {
        let stop_requested =
            SIGTERM_REQUESTED.load(Ordering::Relaxed) || drain.queue_failed.load(Ordering::Acquire);
        if stop_requested && drain.stop_if_idle() && drain.device_ready.load(Ordering::Acquire) {
            return stop_device(device_id);
        }
        if drain.target_done.load(Ordering::Acquire) {
            return Ok(());
        }
        clock.sleep(SHUTDOWN_POLL_INTERVAL);
    }
}

fn write_readiness_line(output: &mut impl io::Write, device_path: &str) -> io::Result<()> {
    writeln!(output, "{device_path}")?;
    output.flush()
}

fn wait_for_device_removal(device_id: u32, clock: &dyn Clock) -> io::Result<()> {
    let path = PathBuf::from(format!("/sys/class/ublk-char/ublkc{device_id}"));
    let deadline = clock.now() + DEVICE_REMOVAL_TIMEOUT;
    while path.exists() {
        if clock.now() >= deadline {
            return Err(io::Error::other(format!(
                "{} still exists after controller drop",
                path.display()
            )));
        }
        clock.sleep(SHUTDOWN_POLL_INTERVAL);
    }
    Ok(())
}

fn serve(
    backing_path: &Path,
    device_id: i32,
    config: ServeConfig,
    ledger_path: Option<&OsStr>,
) -> io::Result<()> {
    let accounting = io_ledger::open_optional(ledger_path)?;
    // The engine claims the backing; a second daemon fails here, before any log output.
    let volume = match accounting {
        Some(writer) => {
            msfblk::open_live_with_accounting(backing_path, config.volume_open_options(), writer)?
        }
        None => msfblk::open_live_with_options(backing_path, config.volume_open_options())?,
    };
    log_info!(
        "event=serve_config max_request_bytes={} inflight_memory_bytes={} depth={} buffer_memory_bytes={} write_buffer_bytes={} heap_ppm={} heap_bytes={:?} cleaner_bytes={:?} growth_capacity_bytes={:?} backing_discard={:?} idle_wait_us={} max_maintenance_interval_ms={}",
        config.max_request_bytes,
        config.inflight_memory_bytes,
        config.queue_depth(),
        config.buffer_memory_bytes(),
        config.write_buffer_bytes,
        config.heap_ppm,
        config.heap_bytes,
        config.cleaner_bytes,
        config.growth_capacity_bytes,
        config.backing_discard,
        config.idle_wait.as_micros(),
        config.maximum_maintenance_interval.as_millis(),
    );
    let signal_guard = SignalGuard::install()?;
    let drain = Arc::new(DrainState::new());
    let readiness_error = Arc::new(Mutex::new(None));
    let state = Arc::new(Mutex::new(QueueState {
        volume: Some(volume),
        result: None,
    }));
    if let Ok(guard) = state.lock()
        && let Some(volume) = guard.volume.as_ref()
    {
        log_info!(
            "event=mapping_stats phase=open {}",
            volume.mapping_stats().summary()
        );
        log_info!(
            "event=heap_budget phase=open {}",
            volume.heap_budget().summary()
        );
        if let Ok(usage) = volume.space_usage() {
            log_info!("event=space phase=open {}", usage.summary());
        }
    }
    let target = {
        let state = state
            .lock()
            .map_err(|_| io::Error::other("queue state lock poisoned"))?;
        target_configuration(
            state
                .volume
                .as_ref()
                .ok_or_else(|| io::Error::other("volume is not available"))?
                .volume_blocks(),
            config.max_request_bytes,
        )
    };

    let (target_result, stop_result, shutdown_result, device_id) = {
        let controller = controller_builder(device_id, config)
            .build()
            .map_err(ublk_error)?;
        let device_id = controller.dev_info().dev_id;
        let stop_device_id = i32::try_from(device_id)
            .map_err(|_| io::Error::other("ublk device ID does not fit i32"))?;
        let queue_state = Arc::clone(&state);
        let queue_drain = Arc::clone(&drain);
        let ready_drain = Arc::clone(&drain);
        let ready_error = Arc::clone(&readiness_error);
        let (target_result, stop_result) = std::thread::scope(|scope| {
            let stop_drain = Arc::clone(&drain);
            let stop_thread = scope.spawn(move || {
                wait_for_stop(stop_device_id, &stop_drain, &MonotonicClock, stop_device)
            });
            let target_result = controller
                .run_target(
                    move |dev| {
                        dev.tgt.dev_size = target.device_bytes;
                        dev.tgt.params = target.parameters;
                        // Ring room for the maintenance timer and the cleaner wake-up poll.
                        dev.tgt.extra_ios = EXTRA_IOS;
                        dev.tgt.sq_depth += EXTRA_IOS;
                        dev.tgt.cq_depth += EXTRA_IOS;
                        Ok(())
                    },
                    move |qid, dev| {
                        run_queue(
                            qid,
                            dev,
                            Arc::clone(&queue_state),
                            Arc::clone(&queue_drain),
                            config,
                        )
                    },
                    move |controller| {
                        let result = write_readiness_line(
                            &mut io::stdout().lock(),
                            &controller.get_bdev_path(),
                        );
                        let failed = result.is_err();
                        match ready_error.lock() {
                            Ok(mut error) => *error = result.err(),
                            Err(_) => {
                                eprintln!("msfblkd: readiness error state lock poisoned")
                            }
                        }
                        ready_drain.device_ready.store(true, Ordering::Release);
                        if failed {
                            SIGTERM_REQUESTED.store(true, Ordering::Relaxed);
                        }
                    },
                )
                .map(|_| ())
                .map_err(ublk_error);
            drain.target_done.store(true, Ordering::Release);
            let stop_result = stop_thread
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("stop thread panicked")));
            (target_result, stop_result)
        });
        let shutdown_result = match state.lock() {
            Ok(mut state) => {
                let remaining_volume = state.volume.take();
                let queue_result = state.result.take();
                match (remaining_volume, queue_result) {
                    (Some(volume), _) => volume.close(),
                    (None, Some(result)) => result,
                    (None, None) => Err(io::Error::other("queue stopped without a result")),
                }
            }
            Err(_) => Err(io::Error::other("queue state lock poisoned")),
        };
        (target_result, stop_result, shutdown_result, device_id)
    };

    let removal_result = wait_for_device_removal(device_id, &MonotonicClock);
    let restore_result = signal_guard.restore();
    let readiness_result = match readiness_error.lock() {
        Ok(mut error) => error.take().map_or(Ok(()), Err),
        Err(_) => Err(io::Error::other("readiness error state lock poisoned")),
    };
    combine_daemon_results(
        target_result,
        readiness_result,
        stop_result,
        shutdown_result,
        removal_result,
        restore_result,
    )
}

fn delete(device_id: i32) -> io::Result<()> {
    UblkCtrl::new_simple(device_id)
        .map_err(ublk_error)?
        .del_dev()
        .map(|_| ())
        .map_err(ublk_error)
}

fn format_backing(
    backing_path: &Path,
    sizes: FormatSizes,
    ledger_path: Option<&OsStr>,
) -> io::Result<()> {
    match sizes.target {
        FormatTarget::NewFile { backing_bytes } => {
            format_new_file(backing_path, backing_bytes, sizes, ledger_path)
        }
        FormatTarget::BlockDevice => format_device(backing_path, sizes, ledger_path),
    }
}

fn format_new_file(
    backing_path: &Path,
    backing_bytes: u64,
    sizes: FormatSizes,
    ledger_path: Option<&OsStr>,
) -> io::Result<()> {
    let plan = msfblk::plan_format(sizes.volume_bytes, backing_bytes, sizes.min_logical_fill)?;
    let accounting = io_ledger::open_optional(ledger_path)?;
    if std::fs::metadata(backing_path).is_ok_and(|metadata| metadata.file_type().is_block_device())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the backing is a block device; format it in place with --block-device",
        ));
    }
    let backing = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(backing_path)?;
    let format_error = match backing
        .set_len(backing_bytes)
        .and_then(|()| format_planned(backing_path, backing_bytes, sizes, plan, accounting))
    {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };

    drop(backing);
    match std::fs::remove_file(backing_path) {
        Ok(()) => Err(format_error),
        Err(cleanup_error) => Err(io::Error::other(format!(
            "{format_error}; failed to remove newly created backing file: {cleanup_error}"
        ))),
    }
}

/// Formats an existing block device in place. A failure leaves the device as it is: it isn't
/// ours to remove. The engine opens it with `O_EXCL`, so a mounted or held device is refused.
fn format_device(
    device_path: &Path,
    sizes: FormatSizes,
    ledger_path: Option<&OsStr>,
) -> io::Result<()> {
    if !std::fs::metadata(device_path)?
        .file_type()
        .is_block_device()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--block-device needs a block device path",
        ));
    }
    let device_bytes = std::fs::File::open(device_path)?.seek(io::SeekFrom::End(0))?;
    let plan = msfblk::plan_format(sizes.volume_bytes, device_bytes, sizes.min_logical_fill)?;
    let accounting = io_ledger::open_optional(ledger_path)?;
    format_planned(device_path, device_bytes, sizes, plan, accounting)
}

fn format_planned(
    backing_path: &Path,
    backing_bytes: u64,
    sizes: FormatSizes,
    plan: msfblk::FormatPlan,
    accounting: Option<msfblk::io_accounting::Writer>,
) -> io::Result<()> {
    let blocks_per_segment = u32::try_from(plan.segment_bytes / u64::from(LOGICAL_BLOCK_BYTES))
        .expect("supported segment size fits in u32 blocks");
    let options = msfblk::FormatOptions { blocks_per_segment };
    let volume_bytes = sizes.volume_bytes;
    match accounting {
        Some(writer) => {
            msfblk::format_with_options_and_accounting(backing_path, volume_bytes, options, writer)?
        }
        None => msfblk::format_with_options(backing_path, volume_bytes, options)?,
    }
    log_info!(
        "event=format logical_mib={} raw_mib={} segment_mib={} segments={} reserve_segments={} min_logical_fill_percent={} expected_max_logical_fill_percent={}",
        mib(volume_bytes),
        mib(backing_bytes),
        mib(plan.segment_bytes),
        plan.segment_count,
        plan.reserve_segments,
        sizes.min_logical_fill,
        plan.expected_max_logical_fill
    );
    print!(
        "{}",
        format_summary(backing_path, backing_bytes, sizes, plan)
    );
    Ok(())
}

/// Bytes as MiB with one decimal.
fn mib(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / (1 << 20) as f64)
}

/// What format made of the raw space, for the operator.
fn format_summary(
    backing_path: &Path,
    backing_bytes: u64,
    sizes: FormatSizes,
    plan: msfblk::FormatPlan,
) -> String {
    let kind = match sizes.target {
        FormatTarget::NewFile { .. } => "regular file",
        FormatTarget::BlockDevice => "block device",
    };
    let logical = sizes.volume_bytes;
    let log_bytes = u64::from(plan.segment_count) * plan.segment_bytes;
    let spare = if backing_bytes >= logical {
        format!(
            "{} MiB ({:.1}% of logical) spare",
            mib(backing_bytes - logical),
            (backing_bytes - logical) as f64 * 100.0 / logical as f64
        )
    } else {
        format!(
            "{} MiB less than logical: thinly provisioned",
            mib(logical - backing_bytes)
        )
    };
    let reserve_bytes = u64::from(plan.reserve_segments) * plan.segment_bytes;
    format!(
        "formatted {}: {} MiB logical on {} MiB raw ({kind})\n  {} segments × {} MiB = {} MiB of log; {spare}\n  {} segments ({} MiB) kept free for cleaning and checkpoints with the default serve options\n  up to {}% of the logical size can be live\n",
        backing_path.display(),
        mib(logical),
        mib(backing_bytes),
        plan.segment_count,
        mib(plan.segment_bytes),
        mib(log_bytes),
        plan.reserve_segments,
        mib(reserve_bytes),
        plan.expected_max_logical_fill,
    )
}

fn run() -> io::Result<()> {
    msfblk::logging::configure_from_env()?;
    let ledger_path = std::env::var_os(io_ledger::ENVIRONMENT_VARIABLE);
    match parse_args(std::env::args_os())? {
        CliCommand::Serve {
            backing_path,
            device_id,
            config,
        } => serve(&backing_path, device_id, config, ledger_path.as_deref()),
        CliCommand::Delete { device_id } => delete(device_id),
        CliCommand::Format {
            backing_path,
            sizes,
        } => format_backing(&backing_path, sizes, ledger_path.as_deref()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("msfblkd: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{hard_link, remove_file};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::os::unix::fs::FileExt;
    use std::process::{Child, Command, ExitStatus, Stdio};
    use std::sync::mpsc;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    #[derive(Default)]
    struct ReadinessWriter {
        bytes: Vec<u8>,
        flushes: usize,
        fail_flush: bool,
    }

    impl Write for ReadinessWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            if self.fail_flush {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "stdout closed"))
            } else {
                Ok(())
            }
        }
    }

    struct TemporaryBacking(PathBuf);

    impl TemporaryBacking {
        fn new() -> io::Result<Self> {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos();
            let backing =
                Self(std::env::temp_dir().join(format!("msfblkd-{}-{nonce}", std::process::id())));
            OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&backing.0)?;
            Ok(backing)
        }

        /// One MiB of backing with 32-block segments: seven whole segments.
        fn formatted(volume_blocks: u32) -> io::Result<Self> {
            Self::formatted_bytes(volume_blocks, 1024 * 1024)
        }

        /// `backing_bytes` of backing with 32-block segments.
        fn formatted_bytes(volume_blocks: u32, backing_bytes: u64) -> io::Result<Self> {
            let backing = Self::new()?;
            OpenOptions::new()
                .write(true)
                .open(&backing.0)?
                .set_len(backing_bytes)?;
            msfblk::format_with_options(
                &backing.0,
                u64::from(volume_blocks) * u64::from(LOGICAL_BLOCK_BYTES),
                msfblk::FormatOptions {
                    blocks_per_segment: 32,
                },
            )?;
            Ok(backing)
        }
    }

    impl Drop for TemporaryBacking {
        fn drop(&mut self) {
            let _ = remove_file(&self.0);
        }
    }

    struct TemporaryPath(PathBuf);

    impl TemporaryPath {
        fn new() -> io::Result<Self> {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos();
            Ok(Self(std::env::temp_dir().join(format!(
                "msfblkd-new-{}-{nonce}",
                std::process::id()
            ))))
        }
    }

    impl Drop for TemporaryPath {
        fn drop(&mut self) {
            let _ = remove_file(&self.0);
        }
    }

    struct TemporaryLink(PathBuf);

    impl Drop for TemporaryLink {
        fn drop(&mut self) {
            let _ = remove_file(&self.0);
        }
    }

    struct TestChild {
        child: Child,
        output_reader: Option<std::thread::JoinHandle<io::Result<()>>>,
    }

    impl Drop for TestChild {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            if let Some(reader) = self.output_reader.take() {
                let _ = reader.join();
            }
        }
    }

    fn wait_for_child_exit(child: &mut Child, timeout: Duration) -> io::Result<ExitStatus> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(io::Error::other("timed out waiting for lock owner exit"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn descriptor(operation: u32, start_sector: u64, nr_sectors: u32) -> ublksrv_io_desc {
        ublksrv_io_desc {
            op_flags: operation,
            nr_sectors,
            start_sector,
            ..Default::default()
        }
    }

    #[test]
    fn live_open_claims_the_backing_inode_until_its_owner_exits() -> io::Result<()> {
        const CHILD_BACKING_ENV: &str = "BLOCK_STORAGE_LOCK_TEST_BACKING";
        const HANDSHAKE: &str = "backing-locked";
        const TIMEOUT: Duration = Duration::from_secs(10);

        if let Some(path) = std::env::var_os(CHILD_BACKING_ENV) {
            let _volume = msfblk::open_live(Path::new(&path))?;
            println!("{HANDSHAKE}");
            io::stdout().flush()?;
            let mut input = [0; 1];
            let _ = io::stdin().read(&mut input)?;
            return Ok(());
        }

        let backing = TemporaryBacking::formatted(256)?;
        let alias = TemporaryLink(backing.0.with_extension("same-inode"));
        hard_link(&backing.0, &alias.0)?;
        let different_backing = TemporaryBacking::formatted(256)?;

        let child = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "tests::live_open_claims_the_backing_inode_until_its_owner_exits",
                "--nocapture",
            ])
            .env(CHILD_BACKING_ENV, &backing.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut child = TestChild {
            child,
            output_reader: None,
        };
        let stdout = child
            .child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("lock owner stdout unavailable"))?;
        let (handshake_sender, handshake_receiver) = mpsc::sync_channel(1);
        let output_reader = std::thread::spawn(move || {
            let mut handshake_sent = false;
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) if line == HANDSHAKE && !handshake_sent => {
                        handshake_sender
                            .send(Ok(()))
                            .map_err(|_| io::Error::other("lock handshake receiver dropped"))?;
                        handshake_sent = true;
                    }
                    Ok(_) => {}
                    Err(error) => {
                        if !handshake_sent {
                            let _ = handshake_sender.send(Err(error));
                        }
                        return Ok(());
                    }
                }
            }
            if !handshake_sent {
                let _ = handshake_sender
                    .send(Err(io::Error::other("lock owner exited before handshake")));
            }
            Ok(())
        });
        child.output_reader = Some(output_reader);
        handshake_receiver
            .recv_timeout(TIMEOUT)
            .map_err(|_| io::Error::other("timed out waiting for lock owner handshake"))??;

        let Err(competing_error) = msfblk::open_live(&alias.0) else {
            panic!("a second owner opened the locked backing");
        };
        assert_eq!(competing_error.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(competing_error.to_string(), BACKING_LOCKED_MESSAGE);
        let different_owner = msfblk::open_live(&different_backing.0)?;

        drop(child.child.stdin.take());
        let status = wait_for_child_exit(&mut child.child, TIMEOUT)?;
        assert!(status.success(), "lock owner failed: {status}");
        child
            .output_reader
            .take()
            .unwrap()
            .join()
            .map_err(|_| io::Error::other("lock owner output reader panicked"))??;

        let released = msfblk::open_live(&alias.0)?;
        drop((released, different_owner));
        Ok(())
    }

    #[test]
    fn parses_explicit_commands() {
        assert_eq!(
            parse_args(["daemon", "serve", "volume.img", "-1"].map(OsString::from)).unwrap(),
            CliCommand::Serve {
                backing_path: PathBuf::from("volume.img"),
                device_id: -1,
                config: ServeConfig::default(),
            }
        );
        assert_eq!(
            parse_args(
                [
                    "daemon",
                    "serve",
                    "volume.img",
                    "3",
                    "--max-request-bytes",
                    "65536",
                    "--inflight-memory-bytes",
                    "1048576",
                ]
                .map(OsString::from)
            )
            .unwrap(),
            CliCommand::Serve {
                backing_path: PathBuf::from("volume.img"),
                device_id: 3,
                config: ServeConfig {
                    max_request_bytes: 65_536,
                    inflight_memory_bytes: 1_048_576,
                    ..ServeConfig::default()
                },
            }
        );
        assert_eq!(
            parse_args(
                [
                    "daemon",
                    "serve",
                    "volume.img",
                    "3",
                    "--heap-ppm",
                    "20000",
                    "--heap-bytes",
                    "33554432",
                    "--cleaner-bytes",
                    "4194304",
                    "--growth-capacity-bytes",
                    "1073741824",
                    "--backing-discard",
                    "off",
                    "--idle-wait-us",
                    "1000",
                    "--max-maintenance-interval-ms",
                    "50",
                ]
                .map(OsString::from)
            )
            .unwrap(),
            CliCommand::Serve {
                backing_path: PathBuf::from("volume.img"),
                device_id: 3,
                config: ServeConfig {
                    heap_ppm: 20_000,
                    heap_bytes: Some(33_554_432),
                    cleaner_bytes: Some(4_194_304),
                    growth_capacity_bytes: Some(1 << 30),
                    backing_discard: BackingDiscard::Off,
                    idle_wait: Duration::from_millis(1),
                    maximum_maintenance_interval: Duration::from_millis(50),
                    ..ServeConfig::default()
                },
            }
        );
        assert!(
            parse_args(
                [
                    "daemon",
                    "serve",
                    "volume.img",
                    "3",
                    "--backing-discard",
                    "maybe"
                ]
                .map(OsString::from)
            )
            .is_err()
        );
        assert_eq!(
            parse_args(["daemon", "delete", "7"].map(OsString::from)).unwrap(),
            CliCommand::Delete { device_id: 7 }
        );
    }

    fn format_args(flags: &[&str]) -> io::Result<FormatSizes> {
        let args = ["daemon", "format", "volume.img"]
            .into_iter()
            .chain(flags.iter().copied());
        let CliCommand::Format {
            backing_path,
            sizes,
        } = parse_args(args.map(OsString::from))?
        else {
            panic!("format command expected");
        };
        assert_eq!(backing_path, Path::new("volume.img"));
        Ok(sizes)
    }

    #[test]
    fn format_requires_logical_and_raw_sizes_and_defaults_to_full_logical_fill() {
        let full = format_args(&["--size-mib", "4", "--prealloc-mib", "512"]).unwrap();
        assert_eq!(
            full,
            FormatSizes {
                volume_bytes: 4 << 20,
                target: FormatTarget::NewFile {
                    backing_bytes: 512 << 20
                },
                min_logical_fill: 100
            }
        );
        assert_eq!(
            format_args(&[
                "--prealloc-mib",
                "512",
                "--min-logical-fill-factor",
                "75",
                "--size-mib",
                "4"
            ])
            .unwrap(),
            FormatSizes {
                min_logical_fill: 75,
                ..full
            }
        );
        assert!(format_args(&["--size-mib", "4"]).is_err());
        assert!(format_args(&["--prealloc-mib", "4"]).is_err());
        for size in ["1.5", "-1", "18446744073709551615"] {
            assert!(format_args(&["--size-mib", "4", "--prealloc-mib", size]).is_err());
        }
        for fill in ["0", "101", "-1", "1.5", "256", "abc"] {
            assert!(
                format_args(&[
                    "--size-mib",
                    "4",
                    "--prealloc-mib",
                    "512",
                    "--min-logical-fill-factor",
                    fill
                ])
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_duplicate_sizes_byte_flags_aliases_and_forced_segments() {
        for flag in [
            "--size-mib",
            "--prealloc-mib",
            "--size-bytes",
            "--prealloc-bytes",
            "--raw-mib",
            "--raw-bytes",
            "--segment-bytes",
        ] {
            assert!(
                format_args(&["--size-mib", "4", "--prealloc-mib", "512", flag, "4096"]).is_err()
            );
        }
    }

    #[test]
    fn rejects_invalid_arguments_and_negative_delete_ids() {
        assert!(parse_serve_device_id(OsStr::new("-2")).is_err());
        assert!(parse_delete_device_id(OsStr::new("-1")).is_err());
        assert!(parse_delete_device_id(OsStr::new("-2")).is_err());
        assert!(parse_delete_device_id(OsStr::new("not-a-number")).is_err());
        assert!(parse_args([OsString::from("daemon")]).is_err());
        assert!(parse_args(["daemon", "unknown"].map(OsString::from)).is_err());
        assert!(parse_args(["daemon", "delete", "1", "extra"].map(OsString::from)).is_err());
    }

    #[test]
    fn format_new_sizes_formats_and_opens_exact_image() -> io::Result<()> {
        let backing = TemporaryPath::new()?;
        let sizes = format_args(&["--size-mib", "128", "--prealloc-mib", "320"])?;
        let FormatTarget::NewFile { backing_bytes } = sizes.target else {
            panic!("--prealloc-mib selects a new file");
        };
        let plan = msfblk::plan_format(sizes.volume_bytes, backing_bytes, 100)?;
        format_backing(&backing.0, sizes, None)?;
        assert_eq!(std::fs::metadata(&backing.0)?.len(), backing_bytes);
        let volume = msfblk::open_live(&backing.0)?;
        assert_eq!(
            u64::from(volume.volume_blocks()) * u64::from(LOGICAL_BLOCK_BYTES),
            sizes.volume_bytes
        );
        assert_eq!(volume.space_usage()?.segment_bytes, plan.segment_bytes);
        volume.close()
    }

    #[test]
    fn format_new_honors_partial_fill_that_default_rejects() -> io::Result<()> {
        let backing = TemporaryPath::new()?;
        let full = format_args(&["--size-mib", "128", "--prealloc-mib", "128"])?;
        assert!(format_backing(&backing.0, full, None).is_err());
        assert!(!backing.0.exists());
        let partial = format_args(&[
            "--size-mib",
            "128",
            "--prealloc-mib",
            "128",
            "--min-logical-fill-factor",
            "50",
        ])?;
        format_backing(&backing.0, partial, None)?;
        let volume = msfblk::open_live(&backing.0)?;
        assert_eq!(volume.space_usage()?.segment_bytes, 8 << 20);
        volume.close()
    }

    #[test]
    fn format_new_never_overwrites_an_existing_path() -> io::Result<()> {
        let backing = TemporaryBacking::new()?;
        std::fs::write(&backing.0, b"preserve me")?;

        let sizes = format_args(&["--prealloc-mib", "512", "--size-mib", "128"])?;
        let error = format_backing(&backing.0, sizes, None).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&backing.0)?, b"preserve me");
        Ok(())
    }

    #[test]
    fn every_timer_generation_survives_libublk_user_data_packing() {
        // libublk keeps 8 bits of target data, so generation 256 packs like generation 0.
        let packed = UblkIOCtx::build_user_data(9, TARGET_OP_TIMER, 256, true);
        assert_eq!((packed >> 24) & 0xffff, 0);
        let clock = msfblk::ManualClock::new(Instant::now());
        let mut maintenance = Maintenance::new(ServeConfig::default(), 4, -1, &clock);
        let mut previous = None;
        // Several wraps of the 8-bit generation: the newest timer is always current.
        for _ in 0..1000 {
            let (user_data, _) = maintenance.next_timer(Duration::from_millis(2));
            assert!(maintenance.timer_is_current(user_data));
            if let Some(previous) = previous {
                assert!(!maintenance.timer_is_current(previous));
            }
            previous = Some(user_data);
        }
        assert_eq!(maintenance.stale_timers, 999);
    }

    #[test]
    fn ticks_under_continuous_requests_maintain_only_while_the_active_cleaner_runs()
    -> io::Result<()> {
        // Bounded: 4 MiB of 32-block segments fills well within this many block writes.
        const MAXIMUM_WRITES: u32 = 4096;
        let config = ServeConfig::default();
        let backing = TemporaryBacking::formatted_bytes(256, 4 << 20)?;
        let mut volume = msfblk::open_live_with_options(&backing.0, config.volume_open_options())?;
        let clock = msfblk::ManualClock::new(Instant::now());
        let mut maintenance = Maintenance::new(config, 4, -1, &clock);
        // A request just completed and the maximum interval has not passed: not idle, not due.
        let now = clock.now();
        maintenance.scheduler.request_completed(now);
        maintenance.tick(&mut volume, now)?;
        assert_eq!(maintenance.ticks, 0, "plenty of room: wait for an idle gap");
        let payload = [0x5a; LOGICAL_BLOCK_USIZE];
        let mut writes = 0;
        while !volume.active_cleaner() {
            assert!(
                writes < MAXIMUM_WRITES,
                "free space never fell to the start watermark"
            );
            volume.write_block(writes % 256, &payload)?;
            writes += 1;
        }
        maintenance.tick(&mut volume, now)?;
        assert_eq!(
            maintenance.ticks, 1,
            "low on room: maintain between requests"
        );
        assert_eq!(maintenance.active_ticks, 1);
        assert_eq!(maintenance.due_ticks, 0);
        volume.close()
    }

    #[test]
    fn format_summary_reports_sizes_in_mib_and_the_spare_space() {
        let plan = msfblk::FormatPlan {
            segment_bytes: 32 << 20,
            segment_count: 31,
            reserve_segments: 4,
            expected_max_logical_fill: 100,
        };
        let sizes = format_args(&["--block-device", "--size-mib", "640"]).unwrap();
        assert_eq!(
            format_summary(Path::new("/dev/vg0/vol"), 1 << 30, sizes, plan),
            "formatted /dev/vg0/vol: 640.0 MiB logical on 1024.0 MiB raw (block device)\n  31 segments × 32.0 MiB = 992.0 MiB of log; 384.0 MiB (60.0% of logical) spare\n  4 segments (128.0 MiB) kept free for cleaning and checkpoints with the default serve options\n  up to 100% of the logical size can be live\n"
        );
        let thin = format_args(&["--size-mib", "51200", "--prealloc-mib", "30720"]).unwrap();
        let summary = format_summary(Path::new("big.img"), 30 << 30, thin, plan);
        assert!(
            summary.contains("on 30720.0 MiB raw (regular file)"),
            "{summary}"
        );
        assert!(summary.contains("20480.0 MiB less than logical: thinly provisioned"));
    }

    #[test]
    fn block_device_format_replaces_the_raw_size_and_excludes_it() {
        assert_eq!(
            format_args(&["--block-device", "--size-mib", "4"]).unwrap(),
            FormatSizes {
                volume_bytes: 4 << 20,
                target: FormatTarget::BlockDevice,
                min_logical_fill: 100
            }
        );
        for invalid in [
            &["--block-device", "--size-mib", "4", "--prealloc-mib", "512"][..],
            &["--block-device", "--block-device", "--size-mib", "4"],
            &["--block-device"],
        ] {
            assert!(format_args(invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn block_device_format_refuses_a_regular_file_and_leaves_it_unchanged() -> io::Result<()> {
        let backing = TemporaryBacking::new()?;
        std::fs::write(&backing.0, b"preserve me")?;
        let sizes = format_args(&["--block-device", "--size-mib", "128"])?;
        let error = format_backing(&backing.0, sizes, None).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(std::fs::read(&backing.0)?, b"preserve me");
        Ok(())
    }

    #[test]
    fn format_new_rejects_invalid_or_insufficient_space_before_file_io() -> io::Result<()> {
        let missing = TemporaryPath::new()?;
        let sentinel = TemporaryBacking::new()?;
        std::fs::write(&sentinel.0, b"preserve existing data")?;
        for (backing_bytes, volume_bytes) in [
            (1024 * 1024 + 1, 4096),
            (1024 * 1024, 4097),
            (128 << 20, 128 << 20),
        ] {
            let sizes = FormatSizes {
                target: FormatTarget::NewFile { backing_bytes },
                volume_bytes,
                min_logical_fill: 100,
            };
            for path in [&missing.0, &sentinel.0] {
                // Planning must win over both a missing ledger and an existing destination.
                let error = format_backing(path, sizes, Some(missing.0.as_os_str())).unwrap_err();
                assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            }
            assert!(!missing.0.exists());
            assert_eq!(std::fs::read(&sentinel.0)?, b"preserve existing data");
        }
        Ok(())
    }

    #[test]
    fn invalid_optional_ledger_fails_before_backing_creation() -> io::Result<()> {
        let backing = TemporaryPath::new()?;
        let missing_ledger = backing.0.with_extension("missing-ledger");
        let sizes = format_args(&["--prealloc-mib", "512", "--size-mib", "128"])?;
        let error =
            format_backing(&backing.0, sizes, Some(missing_ledger.as_os_str())).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!backing.0.exists());
        assert!(io_ledger::open_optional(None)?.is_none());
        Ok(())
    }

    #[test]
    fn readiness_line_is_explicitly_flushed_and_flush_errors_are_returned() {
        let mut output = ReadinessWriter::default();
        write_readiness_line(&mut output, "/dev/ublkb7").unwrap();
        assert_eq!(output.bytes, b"/dev/ublkb7\n");
        assert_eq!(output.flushes, 1);

        let mut closed_output = ReadinessWriter {
            fail_flush: true,
            ..Default::default()
        };
        let error = write_readiness_line(&mut closed_output, "/dev/ublkb8").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(closed_output.bytes, b"/dev/ublkb8\n");
        assert_eq!(closed_output.flushes, 1);
    }

    #[test]
    fn configures_exact_v07_target_parameters() {
        let target = target_configuration(37, DEFAULT_MAX_REQUEST_BYTES);
        let params = target.parameters;
        let basic = params.basic;

        assert_eq!(target.device_bytes, 37 * 4096);
        assert_eq!(params.len, 0);
        assert_eq!(
            params.types,
            UBLK_PARAM_TYPE_BASIC | UBLK_PARAM_TYPE_DISCARD
        );
        assert_eq!(basic.attrs, UBLK_ATTR_VOLATILE_CACHE);
        assert_eq!(basic.logical_bs_shift, BLOCK_SHIFT);
        assert_eq!(basic.physical_bs_shift, BLOCK_SHIFT);
        assert_eq!(basic.io_opt_shift, BLOCK_SHIFT);
        assert_eq!(basic.io_min_shift, BLOCK_SHIFT);
        assert_eq!(basic.max_sectors, DEFAULT_MAX_REQUEST_BYTES >> SECTOR_SHIFT);
        assert_eq!(basic.chunk_sectors, 0);
        assert_eq!(basic.dev_sectors, 37 * 8);
        assert_eq!(basic.virt_boundary_mask, 0);
        assert_eq!(params.discard.discard_alignment, 0);
        assert_eq!(params.discard.discard_granularity, 4096);
        assert_eq!(
            params.discard.max_discard_sectors,
            DEFAULT_MAX_REQUEST_BYTES >> SECTOR_SHIFT
        );
        assert_eq!(
            params.discard.max_write_zeroes_sectors,
            DEFAULT_MAX_REQUEST_BYTES >> SECTOR_SHIFT
        );
        assert_eq!(params.discard.max_discard_segments, 1);
        assert_eq!(params.discard.reserved0, 0);
        assert_eq!(params.devt.char_major, 0);
        assert_eq!(params.devt.char_minor, 0);
        assert_eq!(params.devt.disk_major, 0);
        assert_eq!(params.devt.disk_minor, 0);
        assert_eq!(params.zoned.max_open_zones, 0);
        assert_eq!(params.zoned.max_active_zones, 0);
        assert_eq!(params.zoned.max_zone_append_sectors, 0);
        assert_eq!(params.zoned.reserved, [0; 20]);
    }

    #[test]
    fn configures_single_queue_with_derived_depth() {
        assert_eq!(QUEUE_COUNT, 1);
        assert_eq!(LOGICAL_BLOCK_BYTES, 4096);
        let config = ServeConfig::default();
        assert_eq!(config.queue_depth(), 32);

        let expected = UblkCtrlBuilder::default()
            .name("msfblk")
            .id(4)
            .nr_queues(1)
            .depth(32)
            .io_buf_bytes(DEFAULT_MAX_REQUEST_BYTES)
            .ctrl_flags(CONTROL_FLAGS)
            .dev_flags(UblkFlags::UBLK_DEV_F_ADD_DEV);
        assert_eq!(controller_builder(4, config), expected);
    }

    #[test]
    fn cache_budget_reaches_engine_and_fua_persists_across_mapping_pages() -> io::Result<()> {
        let command = parse_args(
            [
                "daemon",
                "serve",
                "volume.img",
                "-1",
                "--mapping-cache-bytes",
                "13000",
                "--write-buffer-bytes",
                "32768",
            ]
            .map(OsString::from),
        )?;
        let CliCommand::Serve { config, .. } = command else {
            panic!("serve command expected");
        };
        assert_eq!(config.volume_open_options().cache_budget_bytes, Some(13000));
        for invalid in ["-1", "1.5", "18446744073709551616"] {
            assert!(
                parse_args(
                    [
                        "daemon",
                        "serve",
                        "volume.img",
                        "-1",
                        "--mapping-cache-bytes",
                        invalid
                    ]
                    .map(OsString::from)
                )
                .is_err()
            );
        }
        // Three mapping pages of 506 entries, the last holding one.
        let backing = TemporaryBacking::formatted(2 * 506 + 1)?;
        let mut volume = msfblk::open_live_with_options(&backing.0, config.volume_open_options())?;
        let initial = volume.mapping_stats();
        assert_eq!(initial.cache.sizing.requested_bytes, 13000);
        assert_eq!(initial.cache.sizing.capacity, 3);
        let mut write = descriptor(
            UBLK_IO_OP_WRITE,
            // LBAs 505..508: the last entry of page 0 and the first two of page 1.
            505 * SECTORS_PER_BLOCK,
            3 * SECTORS_PER_BLOCK as u32,
        );
        write.op_flags |= UBLK_IO_F_FUA;
        let mut bytes = [0xa5; 3 * LOGICAL_BLOCK_USIZE];
        assert_eq!(
            handle_request(&mut volume, &write, &mut bytes),
            RequestOutcome {
                completion: bytes.len() as i32,
                fatal: false
            }
        );
        assert_eq!(volume.release_stats().records, 1);
        assert_eq!(volume.mapping_stats().pressure_checkpoints, 0);
        assert_eq!(volume.mapping_stats().cache.dirty_slots, 2);
        drop(volume);
        let mut reopened =
            msfblk::open_live_with_options(&backing.0, config.volume_open_options())?;
        let mut read = write;
        read.op_flags = UBLK_IO_OP_READ;
        bytes.fill(0);
        assert_eq!(
            handle_request(&mut reopened, &read, &mut bytes).completion,
            bytes.len() as i32
        );
        assert_eq!(bytes, [0xa5; 3 * LOGICAL_BLOCK_USIZE]);
        reopened.close()
    }

    #[test]
    fn serve_config_validation_and_depth_derivation() {
        assert!(ServeConfig::default().validate().is_ok());
        // The idle wait must be positive and within the maximum interval; the heap
        // proportion must be a real fraction.
        assert!(
            ServeConfig {
                idle_wait: Duration::ZERO,
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            ServeConfig {
                idle_wait: Duration::from_millis(200),
                maximum_maintenance_interval: Duration::from_millis(100),
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            ServeConfig {
                heap_ppm: 0,
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        // Not a block multiple.
        assert!(
            ServeConfig {
                max_request_bytes: 4097,
                inflight_memory_bytes: DEFAULT_INFLIGHT_MEMORY_BYTES,
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        // Above the 338-block ceiling.
        assert!(
            ServeConfig {
                max_request_bytes: (MAX_REQUEST_BLOCKS + 1) * LOGICAL_BLOCK_BYTES,
                inflight_memory_bytes: 1 << 30,
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        // Memory budget cannot hold one request.
        assert!(
            ServeConfig {
                max_request_bytes: 131_072,
                inflight_memory_bytes: 65_536,
                ..ServeConfig::default()
            }
            .validate()
            .is_err()
        );
        // Depth is derived and clamped to 1..=4096.
        assert_eq!(
            ServeConfig {
                max_request_bytes: LOGICAL_BLOCK_BYTES,
                inflight_memory_bytes: 1 << 40,
                ..ServeConfig::default()
            }
            .queue_depth(),
            MAX_QUEUE_DEPTH
        );
        assert_eq!(
            ServeConfig {
                max_request_bytes: 131_072,
                inflight_memory_bytes: 131_072,
                ..ServeConfig::default()
            }
            .queue_depth(),
            1
        );
    }

    #[test]
    fn configures_unprivileged_control_without_user_recovery() {
        assert_ne!(CONTROL_FLAGS & UBLK_F_UNPRIVILEGED_DEV as u64, 0);
        assert_eq!(CONTROL_FLAGS & UBLK_F_USER_RECOVERY as u64, 0);
    }

    #[test]
    fn stop_control_uses_recorded_id_on_stop_thread() -> io::Result<()> {
        let drain = DrainState::new();
        drain.queue_failed.store(true, Ordering::Release);
        drain.device_ready.store(true, Ordering::Release);
        let caller_thread = std::thread::current().id();

        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let stop_thread = std::thread::current().id();
                    wait_for_stop(17, &drain, &MonotonicClock, |device_id| {
                        assert_eq!(device_id, 17);
                        assert_eq!(std::thread::current().id(), stop_thread);
                        assert_ne!(std::thread::current().id(), caller_thread);
                        Ok(())
                    })
                })
                .join()
                .expect("stop thread must not panic")
        })
    }

    #[test]
    fn metadata_hint_preserves_read_write_decoding_and_validation() {
        for operation in [UBLK_IO_OP_READ, UBLK_IO_OP_WRITE] {
            for (sector, count) in [(0, 8), (24, 8), (1, 8), (32, 8), (0, 7), (u64::MAX, 8)] {
                let plain = descriptor(operation, sector, count);
                let mut metadata = descriptor(operation, sector, count);
                metadata.op_flags |= libublk::sys::UBLK_IO_F_META;
                assert_eq!(decode_request(&metadata, 32), decode_request(&plain, 32));
            }
        }
    }

    #[test]
    fn failfast_read_hints_preserve_results_and_geometry_checks() {
        let failfast = [
            libublk::sys::UBLK_IO_F_FAILFAST_DEV,
            libublk::sys::UBLK_IO_F_FAILFAST_TRANSPORT,
            libublk::sys::UBLK_IO_F_FAILFAST_DRIVER,
        ];
        for mask in 0..8 {
            let flags = failfast
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .fold(0, |flags, (_, flag)| flags | flag);
            for metadata in [0, UBLK_IO_F_META] {
                for (sector, count) in [(0, 8), (24, 8), (1, 8), (32, 8), (0, 7)] {
                    let plain = descriptor(UBLK_IO_OP_READ, sector, count);
                    let mut hinted = descriptor(UBLK_IO_OP_READ, sector, count);
                    hinted.op_flags |= flags | metadata;
                    assert_eq!(decode_request(&hinted, 32), decode_request(&plain, 32));
                    for unsupported in [UBLK_IO_F_FUA, 1 << 31] {
                        hinted.op_flags |= unsupported;
                        assert_eq!(decode_request(&hinted, 32), Err(-libc::EOPNOTSUPP));
                        hinted.op_flags &= !unsupported;
                    }
                }
            }
        }
    }

    #[test]
    fn accepts_fua_writes_but_rejects_fua_reads_flushes_and_unknown_flags() {
        for hint in [0, libublk::sys::UBLK_IO_F_META] {
            let mut write = descriptor(UBLK_IO_OP_WRITE, 0, 8);
            write.op_flags |= UBLK_IO_F_FUA | hint;
            assert_eq!(
                decode_request(&write, 32),
                Ok(Request::Write {
                    lba: 0,
                    blocks: 1,
                    fua: true
                })
            );
        }
        for operation in [UBLK_IO_OP_READ, UBLK_IO_OP_FLUSH] {
            for hint in [0, libublk::sys::UBLK_IO_F_META] {
                let mut request = descriptor(operation, 0, 8);
                request.op_flags |= UBLK_IO_F_FUA | hint;
                assert_eq!(decode_request(&request, 32), Err(-libc::EOPNOTSUPP));
            }
        }
        for operation in [UBLK_IO_OP_READ, UBLK_IO_OP_WRITE, UBLK_IO_OP_FLUSH] {
            for hint in [0, libublk::sys::UBLK_IO_F_META] {
                let mut request = descriptor(operation, 0, 8);
                request.op_flags |= (1 << 31) | hint;
                assert_eq!(decode_request(&request, 32), Err(-libc::EOPNOTSUPP));
            }
        }
    }

    #[test]
    fn decodes_only_exact_supported_requests() {
        let dev_sectors = 32;
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_READ, 24, 8), dev_sectors),
            Ok(Request::Read { lba: 3, blocks: 1 })
        );
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_WRITE, 0, 8), dev_sectors),
            Ok(Request::Write {
                lba: 0,
                blocks: 1,
                fua: false
            })
        );
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_READ, 8, 24), dev_sectors),
            Ok(Request::Read { lba: 1, blocks: 3 })
        );
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_WRITE, 0, 32), dev_sectors),
            Ok(Request::Write {
                lba: 0,
                blocks: 4,
                fua: false
            })
        );
        for flush in [
            descriptor(UBLK_IO_OP_FLUSH, 0, 0),
            descriptor(UBLK_IO_OP_FLUSH, 120, 8),
            descriptor(UBLK_IO_OP_FLUSH, u64::MAX, u32::MAX),
        ] {
            assert_eq!(decode_request(&flush, dev_sectors), Ok(Request::Flush));
        }

        for invalid in [
            descriptor(UBLK_IO_OP_READ, 0, 7),
            descriptor(UBLK_IO_OP_READ, 1, 8),
            descriptor(UBLK_IO_OP_READ, 32, 8),
            descriptor(UBLK_IO_OP_READ, 33, 8),
            descriptor(UBLK_IO_OP_READ, u64::MAX, 8),
        ] {
            assert_eq!(decode_request(&invalid, dev_sectors), Err(-libc::EINVAL));
        }

        for (operation, flag) in [
            (UBLK_IO_OP_FLUSH, UBLK_IO_F_FUA),
            (UBLK_IO_OP_FLUSH, libublk::sys::UBLK_IO_F_META),
        ] {
            let mut flagged = descriptor(operation, 120, 8);
            flagged.op_flags |= flag;
            assert_eq!(
                decode_request(&flagged, dev_sectors),
                Err(-libc::EOPNOTSUPP)
            );
        }
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_DISCARD, 0, 8), dev_sectors),
            Ok(Request::Discard { lba: 0, blocks: 1 })
        );
        assert_eq!(
            decode_request(&descriptor(UBLK_IO_OP_WRITE_ZEROES, 8, 16), dev_sectors),
            Ok(Request::WriteZeroes {
                lba: 1,
                blocks: 2,
                fua: false
            })
        );
        let mut zeroes = descriptor(UBLK_IO_OP_WRITE_ZEROES, 8, 8);
        zeroes.op_flags |= UBLK_IO_F_NOUNMAP | UBLK_IO_F_FUA;
        assert_eq!(
            decode_request(&zeroes, dev_sectors),
            Ok(Request::WriteZeroes {
                lba: 1,
                blocks: 1,
                fua: true
            })
        );
        let mut flagged_discard = descriptor(UBLK_IO_OP_DISCARD, 8, 8);
        flagged_discard.op_flags |= UBLK_IO_F_FUA;
        assert_eq!(
            decode_request(&flagged_discard, dev_sectors),
            Err(-libc::EOPNOTSUPP)
        );
        for invalid in [
            descriptor(UBLK_IO_OP_DISCARD, 0, 7),
            descriptor(UBLK_IO_OP_DISCARD, 32, 8),
            descriptor(UBLK_IO_OP_WRITE_ZEROES, 1, 8),
            descriptor(UBLK_IO_OP_WRITE_ZEROES, 0, 0),
        ] {
            assert_eq!(decode_request(&invalid, dev_sectors), Err(-libc::EINVAL));
        }
        assert_eq!(
            decode_request(
                &descriptor(libublk::sys::UBLK_IO_OP_WRITE_SAME, 0, 8),
                dev_sectors
            ),
            Err(-libc::EOPNOTSUPP)
        );
    }

    #[test]
    fn discard_and_write_zeroes_unmap_blocks_and_persist() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(8)?;
        let mut volume = msfblk::open_live(&backing.0)?;
        let payload = [0x5a; LOGICAL_BLOCK_BYTES as usize];
        let mut buffer = payload;
        for lba in 0..4 {
            assert_eq!(
                handle_request(
                    &mut volume,
                    &descriptor(UBLK_IO_OP_WRITE, lba * 8, 8),
                    &mut buffer
                )
                .completion,
                4096
            );
        }
        // Discard LBAs 1..3; write zeroes with FUA over LBA 3 so it is released at once.
        assert_eq!(
            handle_request(
                &mut volume,
                &descriptor(UBLK_IO_OP_DISCARD, 8, 16),
                &mut buffer
            ),
            RequestOutcome {
                completion: 0,
                fatal: false
            }
        );
        let mut zeroes = descriptor(UBLK_IO_OP_WRITE_ZEROES, 24, 8);
        zeroes.op_flags |= UBLK_IO_F_FUA;
        assert_eq!(
            handle_request(&mut volume, &zeroes, &mut buffer),
            RequestOutcome {
                completion: 0,
                fatal: false
            }
        );
        drop(volume);
        let mut reopened = msfblk::open_live(&backing.0)?;
        let expected = [payload, [0; 4096], [0; 4096], [0; 4096]];
        for (lba, expected) in expected.iter().enumerate() {
            buffer.fill(0xff);
            let read = descriptor(UBLK_IO_OP_READ, lba as u64 * 8, 8);
            assert_eq!(
                handle_request(&mut reopened, &read, &mut buffer).completion,
                4096
            );
            assert_eq!(&buffer, expected, "LBA {lba}");
        }
        Ok(())
    }

    #[test]
    fn adapter_targets_exact_lba_and_flushes_with_stale_descriptor_geometry() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(4)?;
        let mut volume = msfblk::open_live(&backing.0)?;
        let write = descriptor(UBLK_IO_OP_WRITE, 16, 8);
        let flush = descriptor(UBLK_IO_OP_FLUSH, 120, 8);
        let read = descriptor(UBLK_IO_OP_READ, 16, 8);
        let read_neighbor = descriptor(UBLK_IO_OP_READ, 8, 8);
        let expected = [0xa5; LOGICAL_BLOCK_BYTES as usize];
        let mut buffer = expected;

        assert_eq!(
            handle_request(&mut volume, &write, &mut buffer),
            RequestOutcome {
                completion: 4096,
                fatal: false
            }
        );
        assert_eq!(
            handle_request(&mut volume, &flush, &mut buffer),
            RequestOutcome {
                completion: 0,
                fatal: false
            }
        );
        drop(volume);

        let mut reopened = msfblk::open_live(&backing.0)?;
        buffer.fill(0);
        assert_eq!(
            handle_request(&mut reopened, &read, &mut buffer).completion,
            4096
        );
        assert_eq!(buffer, expected);
        buffer.fill(0xff);
        assert_eq!(
            handle_request(&mut reopened, &read_neighbor, &mut buffer).completion,
            4096
        );
        assert_eq!(buffer, [0; LOGICAL_BLOCK_BYTES as usize]);
        Ok(())
    }

    #[test]
    fn multi_block_request_splits_into_consecutive_logical_blocks() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(8)?;
        let mut volume = msfblk::open_live(&backing.0)?;
        // One request covering three logical blocks starting at LBA 2.
        let write = descriptor(UBLK_IO_OP_WRITE, 16, 24);
        let read = descriptor(UBLK_IO_OP_READ, 16, 24);
        let mut buffer = [0_u8; 3 * LOGICAL_BLOCK_BYTES as usize];
        for (index, chunk) in buffer
            .as_chunks_mut::<{ LOGICAL_BLOCK_BYTES as usize }>()
            .0
            .iter_mut()
            .enumerate()
        {
            chunk.fill(0xb0 + index as u8);
        }
        let expected = buffer;

        assert_eq!(
            handle_request(&mut volume, &write, &mut buffer),
            RequestOutcome {
                completion: 3 * LOGICAL_BLOCK_BYTES as i32,
                fatal: false
            }
        );
        volume.flush()?;
        drop(volume);

        let mut reopened = msfblk::open_live(&backing.0)?;
        buffer.fill(0);
        assert_eq!(
            handle_request(&mut reopened, &read, &mut buffer).completion,
            3 * LOGICAL_BLOCK_BYTES as i32
        );
        assert_eq!(buffer, expected);
        // The block before the written range stays zero.
        let mut neighbor = [0xff_u8; LOGICAL_BLOCK_BYTES as usize];
        assert_eq!(
            handle_request(
                &mut reopened,
                &descriptor(UBLK_IO_OP_READ, 8, 8),
                &mut neighbor
            )
            .completion,
            LOGICAL_BLOCK_BYTES as i32
        );
        assert_eq!(neighbor, [0; LOGICAL_BLOCK_BYTES as usize]);
        Ok(())
    }

    #[test]
    fn fatal_engine_error_is_completed_before_post_failure_work_is_rejected() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(1)?;
        let mut volume = msfblk::open_live(&backing.0)?;
        let write = descriptor(UBLK_IO_OP_WRITE, 0, 8);
        let read = descriptor(UBLK_IO_OP_READ, 0, 8);
        let mut buffer = [0xa5; LOGICAL_BLOCK_BYTES as usize];
        assert_eq!(
            handle_request(&mut volume, &write, &mut buffer).completion,
            4096
        );

        let raw = OpenOptions::new().write(true).open(&backing.0)?;
        raw.write_all_at(&[0x5a], volume.space_usage()?.metadata_bytes)?;
        raw.sync_all()?;
        buffer.fill(0);
        let failure = handle_request(&mut volume, &read, &mut buffer);
        assert_eq!(
            failure,
            RequestOutcome {
                completion: -libc::EIO,
                fatal: true
            }
        );

        let drain = DrainState::new();
        let mut queue_error = None;
        assert_eq!(
            handle_queue_request(&mut volume, &read, &mut buffer, &drain, &mut queue_error),
            -libc::EIO
        );
        assert!(drain.queue_failed.load(Ordering::Acquire));
        assert!(queue_error.is_some());
        let close_result = volume.close();
        assert!(close_result.is_ok());
        assert!(combine_shutdown_results(queue_error.map_or(Ok(()), Err), close_result).is_err());
        let mut post_failure = (0, Vec::new());
        complete_fetched_request(
            drain.begin_engine_work(),
            &mut post_failure,
            |(engine_calls, _)| {
                *engine_calls += 1;
                4096
            },
            |(_, completions), result| {
                completions.push(result);
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        assert_eq!(post_failure, (0, vec![SHUTDOWN_COMPLETION]));
        Ok(())
    }

    #[test]
    fn latched_enospc_preserves_errno_and_fails_the_queue() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(8)?;
        let ledger = TemporaryPath::new()?;
        // Recovery sanitizes 31 + 32 blocks on this fresh two-head fixture. Leave
        // no accounting budget for the first foreground record.
        let limit = 63 * u64::from(LOGICAL_BLOCK_BYTES);
        // SAFETY: this test owns the ledger; it isn't truncated or mutated outside the API.
        let reader = unsafe { msfblk::io_accounting::Reader::create(&ledger.0, limit)? };
        let writer = io_ledger::open_optional(Some(ledger.0.as_os_str()))?.unwrap();
        let mut volume = msfblk::open_live_with_accounting(&backing.0, Default::default(), writer)?;
        assert_eq!(reader.snapshot()?.write_reserved_bytes, limit);
        let drain = DrainState::new();
        let mut queue_error = None;
        let completion = handle_queue_request(
            &mut volume,
            &descriptor(UBLK_IO_OP_WRITE, 0, 8),
            &mut [1; LOGICAL_BLOCK_USIZE],
            &drain,
            &mut queue_error,
        );
        assert_eq!(completion, -libc::ENOSPC);
        assert!(volume.is_failed());
        assert!(drain.queue_failed.load(Ordering::Acquire));
        assert!(queue_error.is_some());
        Ok(())
    }

    #[test]
    fn maps_engine_capacity_and_fatal_errors_to_stable_errno() {
        assert_eq!(
            engine_error(io::Error::from_raw_os_error(libc::ENOSPC)),
            -libc::ENOSPC
        );
        assert_eq!(
            engine_error(io::Error::new(
                io::ErrorKind::InvalidData,
                "payload checksum mismatch"
            )),
            -libc::EIO
        );
        assert_eq!(engine_error(io::Error::other("volume failed")), -libc::EIO);
    }

    #[test]
    fn rejects_a_short_libublk_buffer_without_engine_io() -> io::Result<()> {
        let backing = TemporaryBacking::formatted(1)?;
        let mut volume = msfblk::open_live(&backing.0)?;
        let mut short_buffer = [0xa5; LOGICAL_BLOCK_BYTES as usize - 1];

        assert_eq!(
            handle_request(
                &mut volume,
                &descriptor(UBLK_IO_OP_WRITE, 0, 8),
                &mut short_buffer
            ),
            RequestOutcome {
                completion: -libc::EIO,
                fatal: true
            }
        );

        let mut block = [0xff; LOGICAL_BLOCK_BYTES as usize];
        assert_eq!(
            handle_request(&mut volume, &descriptor(UBLK_IO_OP_READ, 0, 8), &mut block).completion,
            LOGICAL_BLOCK_BYTES as i32
        );
        assert_eq!(block, [0; LOGICAL_BLOCK_BYTES as usize]);
        Ok(())
    }

    #[test]
    fn fetched_requests_complete_once_without_shutdown_or_post_failure_engine_io() {
        let drain = DrainState::new();
        let mut accepted = (0, Vec::new());
        complete_fetched_request(
            drain.begin_engine_work(),
            &mut accepted,
            |(engine_calls, _)| {
                *engine_calls += 1;
                4096
            },
            |(_, completions), result| {
                completions.push(result);
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        assert_eq!(accepted, (1, vec![4096]));

        drain.queue_failed.store(true, Ordering::Release);
        let mut rejected = (0, Vec::new());
        complete_fetched_request(
            drain.begin_engine_work(),
            &mut rejected,
            |(engine_calls, _)| {
                *engine_calls += 1;
                4096
            },
            |(_, completions), result| {
                completions.push(result);
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        assert_eq!(rejected, (0, vec![SHUTDOWN_COMPLETION]));
    }

    #[test]
    fn signal_state_stops_new_work_and_handler_is_restored() -> io::Result<()> {
        const CHILD_ENV: &str = "BLOCK_STORAGE_SIGTERM_TEST_CHILD";
        const TIMEOUT: Duration = Duration::from_secs(10);

        if std::env::var_os(CHILD_ENV).is_some() {
            // SAFETY: sigaction writes to initialized storage and the signal number is valid.
            let before = unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(libc::SIGTERM, std::ptr::null(), &mut action) != 0 {
                    return Err(io::Error::last_os_error());
                }
                action
            };
            let guard = SignalGuard::install()?;
            // SAFETY: SIGTERM is handled by sigterm_handler for this process.
            if unsafe { libc::raise(libc::SIGTERM) } != 0 {
                return Err(io::Error::last_os_error());
            }
            assert!(SIGTERM_REQUESTED.load(Ordering::Relaxed));

            let drain = DrainState::new();
            let work = drain.begin_engine_work();
            assert!(matches!(&work, EngineWork::Rejected(Some(_))));
            assert_eq!(
                drain.queue_phase.load(Ordering::Acquire),
                QUEUE_RUNNING_IN_FLIGHT
            );
            drop(work);
            assert!(drain.stop_if_idle());
            assert_eq!(drain.queue_phase.load(Ordering::Acquire), QUEUE_STOPPING);
            guard.restore()?;

            // SAFETY: same query as above, after explicit restoration.
            let after = unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(libc::SIGTERM, std::ptr::null(), &mut action) != 0 {
                    return Err(io::Error::last_os_error());
                }
                action
            };
            assert_eq!(after.sa_sigaction, before.sa_sigaction);
            return Ok(());
        }

        let mut child = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "tests::signal_state_stops_new_work_and_handler_is_restored",
                "--nocapture",
            ])
            .env(CHILD_ENV, "1")
            .spawn()?;
        let status = wait_for_child_exit(&mut child, TIMEOUT).inspect_err(|_| {
            let _ = child.kill();
            let _ = child.wait();
        })?;
        assert!(status.success(), "signal test child failed: {status}");
        Ok(())
    }

    #[test]
    fn shutdown_waits_for_in_flight_work_before_stopping() {
        let drain = Arc::new(DrainState::new());
        let EngineWork::Accepted(in_flight) = drain.begin_engine_work() else {
            panic!("request was unexpectedly rejected");
        };
        let stop_drain = Arc::clone(&drain);
        let (stopped_sender, stopped_receiver) = mpsc::sync_channel(1);
        let stopper = std::thread::spawn(move || {
            while !stop_drain.stop_if_idle() {
                std::thread::yield_now();
            }
            stopped_sender.send(()).unwrap();
        });

        assert!(
            stopped_receiver
                .recv_timeout(Duration::from_millis(20))
                .is_err()
        );
        assert_eq!(
            drain.queue_phase.load(Ordering::Acquire),
            QUEUE_RUNNING_IN_FLIGHT
        );
        drop(in_flight);
        stopped_receiver
            .recv_timeout(Duration::from_secs(1))
            .unwrap();
        stopper.join().unwrap();

        assert_eq!(drain.queue_phase.load(Ordering::Acquire), QUEUE_STOPPING);
        assert!(matches!(
            drain.begin_engine_work(),
            EngineWork::Rejected(None)
        ));
    }

    #[test]
    fn daemon_shutdown_propagates_each_error() {
        let error = |message| Err(io::Error::other(message));
        let combined = combine_daemon_results(
            error("run"),
            error("flush"),
            error("kill"),
            error("checkpoint"),
            error("ublkc remained"),
            error("sigaction"),
        )
        .unwrap_err();
        assert_eq!(
            combined.to_string(),
            "target failed: run; readiness failed: flush; stop failed: kill; shutdown failed: checkpoint; device removal failed: ublkc remained; signal restoration failed: sigaction"
        );
        assert!(combine_daemon_results(Ok(()), Ok(()), Ok(()), Ok(()), Ok(()), Ok(())).is_ok());
    }

    #[test]
    fn shutdown_reports_queue_and_close_errors() {
        assert!(combine_shutdown_results(Ok(()), Ok(())).is_ok());

        let queue_only =
            combine_shutdown_results(Err(io::Error::other("queue")), Ok(())).unwrap_err();
        assert_eq!(queue_only.to_string(), "queue");

        let close_only =
            combine_shutdown_results(Ok(()), Err(io::Error::other("close"))).unwrap_err();
        assert_eq!(close_only.to_string(), "close");

        let both = combine_shutdown_results(
            Err(io::Error::other("completion")),
            Err(io::Error::other("checkpoint")),
        )
        .unwrap_err();
        assert_eq!(
            both.to_string(),
            "queue failed: completion; volume close failed: checkpoint"
        );
    }
}
