//! One logical backing write as several requests that the device accepts whole.
//!
//! io_uring first issues a write inline, with `REQ_NOWAIT`. A block device then returns `EAGAIN`
//! in two cases, and io_uring moves the write to an io-wq worker thread (`iou-wrk`):
//!
//! - The bio exceeds the queue limits, so the block layer must split it.
//! - A plain user buffer has more than `BIO_MAX_VECS` pages, so it needs more than one bio
//!   (`block/fops.c`).
//!
//! The engine prevents both: it cuts each write into requests within the backing's limits and
//! submits them together. The write is complete only when every request has completed in full.
use crate::BLOCK_SIZE;
use crate::backing::QueueLimits;
use io_uring::{opcode, squeue, types};
use std::ops::Range;

/// Pages one bio holds: `BIO_MAX_VECS` in `include/linux/bio.h`. `block/fops.c` returns
/// `EAGAIN` for an `IOCB_NOWAIT` direct write of a plain user buffer with more pages.
const BIO_MAX_VECS: u32 = 256;
/// Every request starts and ends on a 4 KiB block; each block is one page.
const SECTORS_PER_BLOCK: u64 = (BLOCK_SIZE / 512) as u64;

/// The smallest request the engine cuts (128 KiB). A device with smaller limits gets requests of
/// this size, and the kernel splits them, as it did before. With this floor, the largest write
/// (one `MAXIMUM_RECORD_BLOCKS` record) needs at most `most_requests(MAXIMUM_RECORD_BLOCKS)`
/// requests, which fits the ring. A 16-block floor does not fit a 508-block record.
const MINIMUM_REQUEST_BLOCKS: u32 = 32;

/// Requests that one write of `blocks` blocks can need under any accepted limits: requests cut by
/// size, requests cut by chunk boundaries, and a partial request at each end.
const fn most_requests(blocks: u64) -> usize {
    (2 * blocks.div_ceil(MINIMUM_REQUEST_BLOCKS as u64) + 2) as usize
}

const _: () = assert!(
    most_requests(crate::MAXIMUM_RECORD_BLOCKS) <= super::READ_BATCH_BLOCKS,
    "one maximal record fits one ring of requests"
);

/// The largest write the backing accepts as one request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WriteLimits {
    /// Most 4 KiB blocks in one request.
    max_blocks: u32,
    /// Sectors from one chunk boundary to the next; 0 when the device has none.
    chunk_sectors: u64,
    /// The backing's first sector on the disk whose chunks those are (a partition's start).
    start_sector: u64,
}

impl WriteLimits {
    /// A regular file: the filesystem builds the bios, so each write stays one request.
    pub(crate) const UNSPLIT: Self = Self {
        max_blocks: u32::MAX,
        chunk_sectors: 0,
        start_sector: 0,
    };

    /// The limits of a block device's queue. Each 4 KiB block counts as one segment, because the
    /// blocks of one write are separate pages, or physically scattered pages of one buffer.
    pub(crate) fn from_queue(queue: QueueLimits) -> Self {
        let by_bytes = queue.max_sectors_kb / (BLOCK_SIZE / 1024) as u32;
        let max_blocks = by_bytes
            .min(queue.max_segments)
            .clamp(MINIMUM_REQUEST_BLOCKS, BIO_MAX_VECS);
        let chunk_sectors = u64::from(queue.chunk_sectors);
        // Chunks smaller than the floor would need more requests than the ring holds.
        let chunk_sectors =
            if chunk_sectors >= u64::from(MINIMUM_REQUEST_BLOCKS) * SECTORS_PER_BLOCK {
                chunk_sectors
            } else {
                0
            };
        Self {
            max_blocks,
            chunk_sectors,
            start_sector: queue.start_sector,
        }
    }

    /// A test backing with these limits on a regular file.
    #[cfg(test)]
    pub(crate) fn for_test(max_blocks: u32, chunk_blocks: u32) -> Self {
        Self::from_queue(QueueLimits {
            max_sectors_kb: max_blocks * 4,
            max_segments: u32::MAX,
            chunk_sectors: chunk_blocks * SECTORS_PER_BLOCK as u32,
            start_sector: 0,
        })
    }

    /// The requests of a write of `blocks` consecutive blocks from `physical_block`, in order,
    /// as block ranges relative to the write's first block. Each holds at most `max_blocks`
    /// blocks and crosses no chunk boundary, unless a single block straddles one.
    pub(crate) fn requests(
        self,
        physical_block: u64,
        blocks: usize,
    ) -> impl Iterator<Item = Range<usize>> {
        let mut start = 0;
        // Bounded by `blocks`: every request takes at least one block.
        std::iter::from_fn(move || {
            if start >= blocks {
                return None;
            }
            let mut length = (blocks - start).min(self.max_blocks as usize);
            if self.chunk_sectors != 0 {
                let sector =
                    self.start_sector + (physical_block + start as u64) * SECTORS_PER_BLOCK;
                let to_boundary = self.chunk_sectors - sector % self.chunk_sectors;
                let whole_blocks = (to_boundary / SECTORS_PER_BLOCK).max(1);
                length = length.min(usize::try_from(whole_blocks).unwrap_or(usize::MAX));
            }
            let request = start..start + length;
            start += length;
            Some(request)
        })
    }
}

/// The requests of one batch: at most one ring of entries, each with its expected byte count and
/// its first physical block as the tag.
pub(crate) struct WriteRequests {
    entries: [squeue::Entry; super::READ_BATCH_BLOCKS],
    expected: [i32; super::READ_BATCH_BLOCKS],
    tags: [u64; super::READ_BATCH_BLOCKS],
    len: usize,
}

impl WriteRequests {
    pub(crate) fn new() -> Self {
        Self {
            entries: std::array::from_fn(|_| opcode::Nop::new().build()),
            expected: [0; super::READ_BATCH_BLOCKS],
            tags: [0; super::READ_BATCH_BLOCKS],
            len: 0,
        }
    }

    /// Entries this batch can still take.
    pub(crate) fn remaining(&self) -> usize {
        super::READ_BATCH_BLOCKS - self.len
    }

    pub(crate) fn entries(&self) -> &[squeue::Entry] {
        &self.entries[..self.len]
    }

    pub(crate) fn expected(&self) -> &[i32] {
        &self.expected[..self.len]
    }

    pub(crate) fn tags(&self) -> &[u64] {
        &self.tags[..self.len]
    }

    /// Adds one request that writes `bytes` from its first block `physical_block`.
    pub(crate) fn push(&mut self, entry: squeue::Entry, bytes: usize, physical_block: u64) {
        assert!(self.len < super::READ_BATCH_BLOCKS, "a batch fits the ring");
        self.entries[self.len] = entry;
        self.expected[self.len] = i32::try_from(bytes).expect("a request is below 2 GiB");
        self.tags[self.len] = physical_block;
        self.len += 1;
    }

    /// Adds the `writev` requests of `iovecs`, one 4 KiB block each, to consecutive blocks from
    /// `physical_block`. The iovecs and their buffers must stay unchanged until the requests
    /// complete. The caller checks the requests fit with `limits.requests(..).count()`.
    pub(crate) fn push_vectored(
        &mut self,
        fd: types::Fd,
        iovecs: &[libc::iovec],
        physical_block: u32,
        limits: WriteLimits,
    ) {
        debug_assert!(
            iovecs.iter().all(|iovec| iovec.iov_len == BLOCK_SIZE),
            "each iovec is one block"
        );
        for range in limits.requests(u64::from(physical_block), iovecs.len()) {
            let first = u64::from(physical_block) + range.start as u64;
            let pieces = &iovecs[range];
            let write = opcode::Writev::new(fd, pieces.as_ptr(), pieces.len() as u32)
                .offset(first * BLOCK_SIZE as u64)
                .build();
            self.push(write, pieces.len() * BLOCK_SIZE, first);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue(max_sectors_kb: u32, max_segments: u32, chunk_sectors: u32) -> QueueLimits {
        QueueLimits {
            max_sectors_kb,
            max_segments,
            chunk_sectors,
            start_sector: 0,
        }
    }

    fn lengths(limits: WriteLimits, physical_block: u64, blocks: usize) -> Vec<usize> {
        limits
            .requests(physical_block, blocks)
            .map(|range| range.len())
            .collect()
    }

    #[test]
    fn the_smallest_of_bytes_segments_and_bio_pages_limits_a_request() {
        // This machine's NVMe and dm devices: 512 KiB and 129 segments are 128 blocks.
        assert_eq!(WriteLimits::from_queue(queue(512, 129, 0)).max_blocks, 128);
        assert_eq!(WriteLimits::from_queue(queue(1280, 64, 0)).max_blocks, 64);
        assert_eq!(
            WriteLimits::from_queue(queue(4096, 1024, 0)).max_blocks,
            BIO_MAX_VECS
        );
        // A byte limit that is not whole blocks rounds down.
        assert_eq!(WriteLimits::from_queue(queue(510, 129, 0)).max_blocks, 127);
        // Smaller limits than the floor give requests of the floor; the kernel splits those.
        assert_eq!(
            WriteLimits::from_queue(queue(4, 1, 0)).max_blocks,
            MINIMUM_REQUEST_BLOCKS
        );
    }

    #[test]
    fn a_maximal_record_becomes_four_requests_on_this_machine() {
        let limits = WriteLimits::from_queue(queue(512, 129, 0));
        assert_eq!(lengths(limits, 1_000, 508), [128, 128, 128, 124]);
        assert_eq!(lengths(limits, 0, 256), [128, 128]);
        assert_eq!(lengths(limits, 0, 128), [128]);
        assert_eq!(lengths(limits, 0, 1), [1]);
        assert_eq!(lengths(WriteLimits::UNSPLIT, 0, 508), [508]);
    }

    #[test]
    fn no_request_crosses_a_chunk_boundary() {
        // 64-block chunks (256 KiB) under a 128-block request limit.
        let limits = WriteLimits::from_queue(queue(512, 129, 512));
        assert_eq!(
            lengths(limits, 60, 508),
            [4, 64, 64, 64, 64, 64, 64, 64, 56]
        );
        assert_eq!(lengths(limits, 64, 128), [64, 64]);
        // A partition that starts 8 blocks into a chunk moves the boundaries.
        let shifted = WriteLimits::from_queue(QueueLimits {
            start_sector: 64,
            ..queue(512, 129, 512)
        });
        assert_eq!(lengths(shifted, 0, 70), [56, 14]);
        // A chunk smaller than the floor is ignored rather than overflowing the ring.
        assert_eq!(
            lengths(WriteLimits::from_queue(queue(512, 129, 128)), 3, 200),
            [128, 72]
        );
    }

    #[test]
    fn requests_cover_the_write_in_order_within_the_worst_case_count() {
        let limits = [
            WriteLimits::from_queue(queue(128, 129, 256)),
            WriteLimits::from_queue(queue(128, 129, 272)),
            WriteLimits::from_queue(queue(512, 129, 0)),
            WriteLimits::from_queue(queue(4096, 4096, 0)),
        ];
        for limits in limits {
            for physical_block in [0, 1, 7, 15, 16, 4_095] {
                for blocks in [1, 2, 127, 128, 129, 256, 338, 339, 507, 508] {
                    let requests: Vec<_> = limits.requests(physical_block, blocks).collect();
                    assert!(requests.len() <= most_requests(blocks as u64));
                    let mut next = 0;
                    for request in requests {
                        assert_eq!(request.start, next, "requests are consecutive");
                        assert!(!request.is_empty() && request.len() <= limits.max_blocks as usize);
                        let first = (physical_block + request.start as u64) * SECTORS_PER_BLOCK;
                        let last = first + request.len() as u64 * SECTORS_PER_BLOCK - 1;
                        if let Some(chunk) = first.checked_div(limits.chunk_sectors) {
                            assert_eq!(chunk, last / limits.chunk_sectors, "{request:?}");
                        }
                        next = request.end;
                    }
                    assert_eq!(next, blocks, "requests cover the write");
                }
            }
        }
    }
}
