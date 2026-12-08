//! The cleaner and the two modes that run it. The threaded mode (the production default) owns a
//! duplicate backing descriptor, its own io_uring and the scanner scratch on a cleaner thread;
//! window buffers travel through bounded channels, so every payload byte and cursor has exactly
//! one owner at a time and no lock guards shared state. The inline mode runs the same commands
//! in the writer's thread inside `send`, so one scripted request sequence gives a byte-identical
//! backing (TODO-1 step 1). Both modes share `CleanerState::handle`, so a command does the same
//! work in either.
use super::{
    ProposalBuffer,
    scanner::{ScanContext, ScanCursor, ScanReport, Scanner},
};
use crate::{BLOCK_SIZE, BackingKind, format_v5::Geometry, wakeup::Wakeup};
use std::{
    collections::VecDeque,
    fs::File,
    io,
    os::fd::RawFd,
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError},
    thread::JoinHandle,
    time::Duration,
};

/// Backing discards the writer may hand over before waiting for completions.
pub(crate) const DISCARD_SLOTS: usize = 4;

/// Work the writer hands to the cleaner. Each command carries what it needs and nothing shared.
pub(crate) enum Command {
    /// Read one window of `cursor`'s victim into `buffer`, proposing the payloads whose live bit
    /// the writer set.
    Scan {
        cursor: ScanCursor,
        buffer: ProposalBuffer,
    },
    /// Punch a hole over a free segment.
    Discard {
        segment: u32,
    },
    /// The backing grew: later scans and discards address segments in the new range.
    Geometry(Geometry),
    /// Sleep before every scan (tests of delayed cleaner I/O).
    #[cfg(test)]
    Delay(Duration),
    /// Report the next scan as failed without reading (tests of cleaner failure).
    #[cfg(test)]
    FailNextScan,
    Shutdown,
}

impl Command {
    /// Whether the cleaner answers this command with an event.
    fn reports(&self) -> bool {
        match self {
            Command::Scan { .. } | Command::Discard { .. } => true,
            Command::Geometry(_) => false,
            #[cfg(test)]
            Command::Delay(_) | Command::FailNextScan => false,
            Command::Shutdown => false,
        }
    }
}

/// What the cleaner sends back. Every buffer and view the writer lent returns exactly once.
pub(crate) enum Event {
    Scanned {
        cursor: ScanCursor,
        buffer: ProposalBuffer,
        report: ScanReport,
    },
    Discarded {
        segment: u32,
        result: io::Result<()>,
    },
    /// A backing read failed; the writer latches the volume. The window buffer is lost with it.
    ScanFailed(io::Error),
}

/// The writer's side of the cleaner as one dynamic object. `Volume` holds a
/// `Box<dyn CleanerPort + Send>`: the dynamic call happens once per window and `Volume` stays
/// non-generic.
pub(crate) trait CleanerPort: Send {
    /// Hands a command over. The inline mode does the work inside this call.
    fn send(&mut self, command: Command) -> io::Result<()>;
    /// Takes one ready event without blocking.
    fn try_recv(&mut self) -> io::Result<Option<Event>>;
    /// Waits up to `timeout` for one event; `None` when the wait timed out.
    fn recv_timeout(&mut self, timeout: Duration) -> io::Result<Option<Event>>;
    /// Commands sent whose buffer or completion has not come back yet.
    fn outstanding(&self) -> usize;
    /// The descriptor that becomes readable when events wait. The inline mode returns `None`:
    /// its work is done when `send` returns, so there is nothing to wait for.
    fn wakeup_fd(&self) -> Option<RawFd>;
    /// Clears the wake-up counter so the next poll reports only events sent after this point.
    fn drain_wakeup(&self);
    /// Stops the cleaner after the command it is on.
    fn shutdown(&mut self);
}

/// The cleaner's engine: backing, scanner and scan state. One instance runs on the cleaner
/// thread (threaded mode) or inside the writer's thread (inline mode).
struct CleanerState {
    backing: File,
    backing_kind: BackingKind,
    geometry: Geometry,
    volume_id: u64,
    scanner: Scanner,
    #[cfg(test)]
    delay: Duration,
    #[cfg(test)]
    fail_next_scan: bool,
}

impl CleanerState {
    fn new(
        backing: &File,
        backing_kind: BackingKind,
        geometry: Geometry,
        volume_id: u64,
    ) -> io::Result<Self> {
        Ok(Self {
            backing: backing.try_clone()?,
            backing_kind,
            geometry,
            volume_id,
            scanner: Scanner::new()?,
            #[cfg(test)]
            delay: Duration::ZERO,
            #[cfg(test)]
            fail_next_scan: false,
        })
    }

    /// Does one command and returns the event it reports. Callers handle `Shutdown` before this
    /// call; that arm only keeps the match exhaustive.
    fn handle(&mut self, command: Command) -> Option<Event> {
        match command {
            Command::Scan { cursor, buffer } => Some(self.scan(cursor, buffer)),
            Command::Discard { segment } => Some(Event::Discarded {
                segment,
                result: self.discard(segment),
            }),
            Command::Geometry(geometry) => {
                self.geometry = geometry;
                None
            }
            #[cfg(test)]
            Command::Delay(delay) => {
                self.delay = delay;
                None
            }
            #[cfg(test)]
            Command::FailNextScan => {
                self.fail_next_scan = true;
                None
            }
            Command::Shutdown => None,
        }
    }

    fn scan(&mut self, mut cursor: ScanCursor, mut buffer: ProposalBuffer) -> Event {
        #[cfg(test)]
        if !self.delay.is_zero() {
            std::thread::sleep(self.delay);
        }
        #[cfg(test)]
        if std::mem::take(&mut self.fail_next_scan) {
            return Event::ScanFailed(io::Error::other("injected cleaner read failure"));
        }
        let context = ScanContext {
            backing: &self.backing,
            geometry: self.geometry,
            volume_id: self.volume_id,
        };
        match self.scanner.scan_window(&context, &mut cursor, &mut buffer) {
            Ok(report) => Event::Scanned {
                cursor,
                buffer,
                report,
            },
            Err(error) => Event::ScanFailed(error),
        }
    }

    /// Releases the whole segment: a hole punch through the cleaner's ring on a regular file,
    /// a blocking `BLKDISCARD` on a block device. Discards are neither reads nor writes, so the
    /// accounting ledger does not see them.
    fn discard(&mut self, segment: u32) -> io::Result<()> {
        let start = u64::from(self.geometry.segment_start(segment)?) * BLOCK_SIZE as u64;
        let length = u64::from(self.geometry.blocks_per_segment) * BLOCK_SIZE as u64;
        let result = match self.backing_kind {
            BackingKind::RegularFile => self.scanner.punch_hole(&self.backing, start, length),
            BackingKind::BlockDevice => {
                crate::backing::discard_device_range(&self.backing, start, length)
            }
        };
        #[cfg(any(test, feature = "test-failpoints"))]
        crate::pause_at_test_failpoint("backing-discard-complete")?;
        result
    }
}

/// The threaded mode's runner: the state plus the thread's channels and wake-up.
struct CleanerThread {
    state: CleanerState,
    commands: Receiver<Command>,
    events: SyncSender<Event>,
    wakeup: Wakeup,
}

impl CleanerThread {
    fn run(&mut self) {
        // Bounded by the command stream: Shutdown or a closed channel ends the loop.
        loop {
            let Ok(command) = self.commands.recv() else {
                return;
            };
            if matches!(command, Command::Shutdown) {
                return;
            }
            let Some(event) = self.state.handle(command) else {
                continue;
            };
            if self.events.send(event).is_err() {
                return;
            }
            self.wakeup.signal();
        }
    }
}

/// The writer's handle, threaded mode. At most one scan and `DISCARD_SLOTS` discards are
/// outstanding, so the bounded channels never fill.
pub(crate) struct ThreadedCleaner {
    commands: SyncSender<Command>,
    events: Receiver<Event>,
    wakeup: Wakeup,
    thread: Option<JoinHandle<()>>,
    /// Commands sent whose buffer or completion has not come back yet.
    outstanding: usize,
}

impl ThreadedCleaner {
    pub(crate) fn spawn(
        backing: &File,
        backing_kind: BackingKind,
        geometry: Geometry,
        volume_id: u64,
    ) -> io::Result<Self> {
        let capacity = 1 + DISCARD_SLOTS;
        let (command_sender, command_receiver) = mpsc::sync_channel(capacity);
        let (event_sender, event_receiver) = mpsc::sync_channel(capacity);
        let wakeup = Wakeup::new()?;
        let state = CleanerState::new(backing, backing_kind, geometry, volume_id)?;
        let mut runner = CleanerThread {
            state,
            commands: command_receiver,
            events: event_sender,
            wakeup: wakeup.try_clone()?,
        };
        let thread = std::thread::Builder::new()
            .name("msfblk-cleaner".to_owned())
            .spawn(move || runner.run())?;
        Ok(Self {
            commands: command_sender,
            events: event_receiver,
            wakeup,
            thread: Some(thread),
            outstanding: 0,
        })
    }
}

impl CleanerPort for ThreadedCleaner {
    fn send(&mut self, command: Command) -> io::Result<()> {
        let reports = command.reports();
        match self.commands.try_send(command) {
            Ok(()) => {
                if reports {
                    self.outstanding += 1;
                }
                Ok(())
            }
            Err(TrySendError::Full(_)) => {
                unreachable!("cleaner command channel is bounded by outstanding work")
            }
            Err(TrySendError::Disconnected(_)) => Err(cleaner_gone()),
        }
    }

    fn try_recv(&mut self) -> io::Result<Option<Event>> {
        match self.events.try_recv() {
            Ok(event) => {
                self.outstanding -= 1;
                Ok(Some(event))
            }
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(cleaner_gone()),
        }
    }

    fn recv_timeout(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        match self.events.recv_timeout(timeout) {
            Ok(event) => {
                self.outstanding -= 1;
                Ok(Some(event))
            }
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(cleaner_gone()),
        }
    }

    fn outstanding(&self) -> usize {
        self.outstanding
    }

    fn wakeup_fd(&self) -> Option<RawFd> {
        Some(self.wakeup.as_raw_fd())
    }

    fn drain_wakeup(&self) {
        self.wakeup.drain();
    }

    /// Stops the thread after the command it is on. Bounded by one window read or one discard.
    fn shutdown(&mut self) {
        let _ = self.commands.send(Command::Shutdown);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ThreadedCleaner {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The inline mode: each command runs in the writer's thread inside `send`, and the event it
/// reports waits in a deque reserved at open for `1 + DISCARD_SLOTS` events. The next poll
/// applies it. Nothing allocates after open.
pub(crate) struct InlineCleaner {
    state: CleanerState,
    events: VecDeque<Event>,
    /// Commands whose event is queued for the next poll.
    outstanding: usize,
    shutdown: bool,
}

impl InlineCleaner {
    pub(crate) fn new(
        backing: &File,
        backing_kind: BackingKind,
        geometry: Geometry,
        volume_id: u64,
    ) -> io::Result<Self> {
        let mut events = VecDeque::new();
        events
            .try_reserve_exact(1 + DISCARD_SLOTS)
            .map_err(|_| io::Error::other("cleaner event deque allocation failed"))?;
        Ok(Self {
            state: CleanerState::new(backing, backing_kind, geometry, volume_id)?,
            events,
            outstanding: 0,
            shutdown: false,
        })
    }
}

impl CleanerPort for InlineCleaner {
    fn send(&mut self, command: Command) -> io::Result<()> {
        if self.shutdown {
            return Err(cleaner_gone());
        }
        if matches!(command, Command::Shutdown) {
            self.shutdown = true;
            return Ok(());
        }
        let reports = command.reports();
        debug_assert!(
            self.events.len() < 1 + DISCARD_SLOTS,
            "the writer keeps outstanding work under the reserve"
        );
        if let Some(event) = self.state.handle(command) {
            self.events.push_back(event);
            if reports {
                self.outstanding += 1;
            }
        }
        Ok(())
    }

    fn try_recv(&mut self) -> io::Result<Option<Event>> {
        match self.events.pop_front() {
            Some(event) => {
                self.outstanding -= 1;
                Ok(Some(event))
            }
            None => Ok(None),
        }
    }

    /// The inline mode has no thread to wait on: events are in the deque when `send` returned,
    /// so the timeout never matters.
    fn recv_timeout(&mut self, _timeout: Duration) -> io::Result<Option<Event>> {
        self.try_recv()
    }

    fn outstanding(&self) -> usize {
        self.outstanding
    }

    fn wakeup_fd(&self) -> Option<RawFd> {
        None
    }

    fn drain_wakeup(&self) {}

    fn shutdown(&mut self) {
        self.shutdown = true;
        self.events.clear();
    }
}

fn cleaner_gone() -> io::Error {
    io::Error::other("cleaner thread is gone")
}
