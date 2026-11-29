use crate::io_accounting::{Operation, Writer};
use crate::{AlignedBlock, read_block_exact};
use io_uring::{IoUring, opcode, squeue};
use std::{fs::File, io};

/// Operations one batch submits at once, and so the ring's size (TODO-2): checkpoint-load reads
/// through `BackingIo::read_blocks`, and the requests of one or more writes through
/// `BackingIo::write`. Every other operation keeps one request in flight.
pub(crate) const READ_BATCH_BLOCKS: usize = 64;

#[cfg(test)]
pub(crate) mod fault_plan;
#[cfg(test)]
pub(crate) mod fsync01;
pub(crate) mod split;

pub(crate) use split::{WriteLimits, WriteRequests};

/// What a `BackingIo::write` writes, which decides whether FSYNC-01 can still replay the epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WriteKind {
    /// Foreground data records. Only the foreground writer retains their bytes for FSYNC-01, so
    /// they keep the records-only state.
    UserRecords,
    /// Every other write: metadata, stale-tail zeroing, cleaner relocations and FSYNC-01
    /// replays. It ends the records-only state, as `submit_exact` does.
    Other,
}

struct ExactIo {
    ring: Option<IoUring>,
    #[cfg(test)]
    plan: Option<fault_plan::FaultPlan>,
    #[cfg(test)]
    lost_writeback: Option<Box<fsync01::Medium>>,
}

impl ExactIo {
    /// Whether a test seam observes each operation, so reads must go one at a time.
    #[cfg(test)]
    fn has_seams(&self) -> bool {
        self.plan.is_some() || self.lost_writeback.is_some()
    }

    #[cfg(not(test))]
    fn has_seams(&self) -> bool {
        false
    }

    fn submit(&mut self, entry: squeue::Entry, tag: u64, expected: i32) -> io::Result<()> {
        #[cfg(test)]
        if let Some(medium) = &mut self.lost_writeback {
            return medium.submit(&mut self.ring, entry, tag, expected);
        }
        #[cfg(test)]
        if let Some(action) = self.plan.as_mut().and_then(|plan| plan.hit(&entry)) {
            return action.submit(&mut self.ring, entry, tag, expected);
        }
        super::submit_exact_raw(&mut self.ring, entry, tag, expected)
    }
}

pub(super) struct BackingIo {
    exact: ExactIo,
    /// The largest write the backing accepts as one request; see `split`.
    pub(crate) write_limits: WriteLimits,
    /// Set only after a successful FSYNC-01 baseline. Any unretained mutation invalidates it.
    pub(crate) records_only: bool,
    accounting: Option<Writer>,
    pub(super) mapping_io: crate::format_v5::metrics::MappingIo,
    #[cfg(test)]
    pub(super) metadata_short_write: Option<(u32, usize)>,
    #[cfg(test)]
    pub(super) metadata_short_read: Option<usize>,
    /// The next batched `write` reports this request as a short write (tests only).
    #[cfg(test)]
    pub(super) fail_batch_write: Option<usize>,
    /// When set, each `write` appends its requests as (first block, bytes) pairs (tests only).
    #[cfg(test)]
    pub(crate) observed_writes: Option<Vec<Vec<(u64, i32)>>>,
}

impl BackingIo {
    pub(crate) fn can_retry_completed_io(&self) -> bool {
        // A wait failure consumes the ring. A ledger failure is not a backing CQE.
        self.exact.ring.is_some() && self.accounting.is_none()
    }

    pub(super) fn new(accounting: Option<Writer>) -> io::Result<Self> {
        Ok(Self {
            exact: ExactIo {
                ring: Some(IoUring::new(READ_BATCH_BLOCKS as u32)?),
                #[cfg(test)]
                plan: None,
                #[cfg(test)]
                lost_writeback: None,
            },
            write_limits: WriteLimits::UNSPLIT,
            accounting,
            records_only: false,
            mapping_io: crate::format_v5::metrics::MappingIo::default(),
            #[cfg(test)]
            metadata_short_write: None,
            #[cfg(test)]
            metadata_short_read: None,
            #[cfg(test)]
            fail_batch_write: None,
            #[cfg(test)]
            observed_writes: None,
        })
    }
}

impl BackingIo {
    /// Whether `write` may submit several requests at once: the I/O ledger and the test fault
    /// seams count operations one by one, so with either attached requests go one at a time.
    pub(crate) fn batches_writes(&self) -> bool {
        self.accounting.is_none() && !self.exact.has_seams()
    }

    /// Writes `requests`, the requests of one or more writes, and returns when all of them have
    /// completed. It submits them together when `batches_writes` holds, else one at a time and
    /// stops at the first failure. It fails if any request fails or is short, and does not tell
    /// which requests completed: the caller then counts none of these writes as written.
    pub(crate) fn write(&mut self, requests: &WriteRequests, kind: WriteKind) -> io::Result<()> {
        match kind {
            // Data records keep the records-only state of FSYNC-01.
            WriteKind::UserRecords => debug_assert!(
                requests
                    .entries()
                    .iter()
                    .all(|entry| entry.get_opcode() == u32::from(opcode::Writev::CODE)),
                "data records are writevs"
            ),
            WriteKind::Other => self.records_only = false,
        }
        #[cfg(test)]
        if let Some(observed) = &mut self.observed_writes {
            let pairs = requests.tags().iter().copied();
            observed.push(pairs.zip(requests.expected().iter().copied()).collect());
        }
        if !self.batches_writes() {
            let expected = requests.expected().iter().zip(requests.tags());
            for (entry, (&expected, &tag)) in requests.entries().iter().zip(expected) {
                submit_accounted(self, entry.clone(), tag, expected)?;
            }
            return Ok(());
        }
        #[cfg(test)]
        if let Some(index) = self.fail_batch_write.take() {
            // The request at `index` reports one byte less than requested: a short write.
            let count = requests.entries().len();
            let mut short = [0_i32; READ_BATCH_BLOCKS];
            short[..count].copy_from_slice(requests.expected());
            short[index] += 1;
            return super::submit_batch_raw(
                &mut self.exact.ring,
                requests.entries(),
                &short[..count],
            );
        }
        super::submit_batch_raw(
            &mut self.exact.ring,
            requests.entries(),
            requests.expected(),
        )
    }

    /// Reads block `blocks[i]` into `buffers[i]` for every `i`, submitting all of them at once.
    ///
    /// The I/O ledger and the test fault seams count operations one by one, so with either
    /// attached the reads go one at a time. Fails if any read fails or is short.
    pub(crate) fn read_blocks(
        &mut self,
        backing: &File,
        blocks: &[u32],
        buffers: &mut [AlignedBlock],
    ) -> io::Result<()> {
        assert!(
            blocks.len() <= buffers.len() && blocks.len() <= READ_BATCH_BLOCKS,
            "a read batch fits its buffers and the ring"
        );
        if self.accounting.is_some() || self.exact.has_seams() {
            for (&block, buffer) in blocks.iter().zip(buffers) {
                read_block_exact(self, backing, block, buffer)?;
            }
            return Ok(());
        }
        super::read_batch_raw(&mut self.exact.ring, backing, blocks, buffers)
    }
}

pub(super) fn submit_exact(
    backing_io: &mut BackingIo,
    entry: squeue::Entry,
    user_data: u64,
    expected_result: i32,
) -> io::Result<()> {
    if entry.get_opcode() != u32::from(opcode::Read::CODE) {
        backing_io.records_only = false;
    }
    submit_accounted(backing_io, entry, user_data, expected_result)
}

fn submit_accounted(
    backing_io: &mut BackingIo,
    entry: squeue::Entry,
    user_data: u64,
    expected_result: i32,
) -> io::Result<()> {
    let Some(writer) = backing_io.accounting.as_mut() else {
        return backing_io.exact.submit(entry, user_data, expected_result);
    };
    let operation = match classify_operation(&entry, expected_result) {
        Ok(operation) => operation,
        Err(error) => return reject_unclassified(writer, error),
    };
    let pending = writer.begin(operation)?;
    let io_result = backing_io.exact.submit(entry, user_data, expected_result);
    let accounting_result = pending.finish(io_result.is_ok());
    match io_result {
        Err(error) => Err(error),
        Ok(()) => accounting_result,
    }
}

/// Submits an operation the ledger does not classify, such as a hole punch.
pub(super) fn submit_exact_unaccounted(
    backing_io: &mut BackingIo,
    entry: squeue::Entry,
    user_data: u64,
    expected_result: i32,
) -> io::Result<()> {
    backing_io.records_only = false;
    backing_io.exact.submit(entry, user_data, expected_result)
}

fn classify_operation(entry: &squeue::Entry, expected_result: i32) -> io::Result<Operation> {
    let code = entry.get_opcode();
    if code == u32::from(opcode::Read::CODE) {
        return Ok(Operation::Read {
            bytes: positive_bytes(expected_result)?,
        });
    }
    if code == u32::from(opcode::Write::CODE) || code == u32::from(opcode::Writev::CODE) {
        return Ok(Operation::Write {
            bytes: positive_bytes(expected_result)?,
        });
    }
    if code != u32::from(opcode::Fsync::CODE) {
        return Err(invalid_input("unsupported accounted io_uring opcode"));
    }
    if expected_result != 0 {
        return Err(invalid_input("fsync expected result must be zero"));
    }
    Ok(Operation::Flush)
}

fn positive_bytes(expected_result: i32) -> io::Result<u64> {
    u64::try_from(expected_result)
        .ok()
        .filter(|bytes| *bytes != 0)
        .ok_or_else(|| invalid_input("I/O expected result must be positive"))
}

fn reject_unclassified(writer: &mut Writer, error: io::Error) -> io::Result<()> {
    writer.begin(Operation::Flush)?.finish(false)?;
    Err(error)
}

fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
