use crate::io_accounting::{Operation, Writer};
use crate::{AlignedBlock, read_block_exact};
use io_uring::{IoUring, opcode, squeue};
use std::{fs::File, io};

/// Operations one batch submits at once, and so the ring's size (TODO-2): checkpoint-load reads
/// through `BackingIo::read_blocks`, and a grouped release's data-record writes through
/// `BackingIo::write_batch`. Every other operation keeps one request in flight.
pub(crate) const READ_BATCH_BLOCKS: usize = 64;

#[cfg(test)]
pub(crate) mod fault_plan;
#[cfg(test)]
pub(crate) mod fsync01;
pub(crate) mod split;

pub(crate) use split::WriteLimits;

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
    pub(super) mapping_io: crate::format_v4::metrics::MappingIo,
    #[cfg(test)]
    pub(super) metadata_short_write: Option<(u32, usize)>,
    #[cfg(test)]
    pub(super) metadata_short_read: Option<usize>,
    /// The next `write_batch` reports this entry as a short write (tests only).
    #[cfg(test)]
    pub(super) fail_batch_write: Option<usize>,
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
            mapping_io: crate::format_v4::metrics::MappingIo::default(),
            #[cfg(test)]
            metadata_short_write: None,
            #[cfg(test)]
            metadata_short_read: None,
            #[cfg(test)]
            fail_batch_write: None,
        })
    }
}

impl BackingIo {
    /// Whether `write_batch` may submit several writes at once: the I/O ledger and the test fault
    /// seams count operations one by one, so with either attached writes go one at a time.
    pub(crate) fn batches_writes(&self) -> bool {
        self.accounting.is_none() && !self.exact.has_seams()
    }

    /// Submits user data-record writes together and waits for all of them. Operation `i` must
    /// return `expected[i]`. Call only when `batches_writes` holds. Like `submit_user_record`,
    /// it keeps the records-only state, because these are foreground records.
    pub(crate) fn write_batch(
        &mut self,
        entries: &[squeue::Entry],
        expected: &[i32],
    ) -> io::Result<()> {
        assert!(
            self.batches_writes(),
            "a write batch has no ledger or test seam"
        );
        debug_assert!(
            entries
                .iter()
                .all(|entry| entry.get_opcode() == u32::from(opcode::Writev::CODE)),
            "a write batch holds data-record writevs only"
        );
        #[cfg(test)]
        if let Some(index) = self.fail_batch_write.take() {
            // The write at `index` reports one byte less than requested: a short write.
            let mut short = [0_i32; READ_BATCH_BLOCKS];
            short[..expected.len()].copy_from_slice(expected);
            short[index] += 1;
            return super::submit_batch_raw(
                &mut self.exact.ring,
                entries,
                &short[..expected.len()],
            );
        }
        super::submit_batch_raw(&mut self.exact.ring, entries, expected)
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

/// Only the foreground data-record writer retains bytes for this path.
/// Cleaner, checkpoint and metadata writes must use the invalidating path above.
pub(crate) fn submit_user_record(
    backing_io: &mut BackingIo,
    entry: squeue::Entry,
    user_data: u64,
    expected_result: i32,
) -> io::Result<()> {
    assert_eq!(entry.get_opcode(), u32::from(opcode::Writev::CODE));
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
