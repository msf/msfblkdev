//! Raw space reclamation: victim selection, bounded victim scans, proposals and release.
//!
//! The cleaner side (`scanner`) reads sealed segments through fixed windows that double as
//! proposal storage, so payload bytes are never copied between arenas. The writer side
//! (`volume/reclaim.rs`) validates every proposal against the live state, appends accepted
//! copies on the Relocation head and frees a victim only through two publications.
//!
//! # Cleaning strategy
//!
//! Cleaning has two modes. A third, pressure cleaning, is only the last resort for a write that
//! does not fit.
//!
//! - **Idle** runs in gaps between requests. It takes old, mostly dead victims (cost-benefit,
//!   `select`) and stops when half the log is free or no segment is a quarter dead.
//! - **Active** turns on when free segments fall a few segments above the throttle floor
//!   (`scheduler::ActiveWatermarks`) and runs until the stop threshold. It starts late on
//!   purpose: the longer overwrites run first, the more dead blocks each victim holds. It takes
//!   the emptiest victim.
//!
//! Every mode may spend the reserve, because one victim is cleaned at a time and user admission
//! never takes the reserve (`Volume::can_start_victim`).
//!
//! Active cleaning gets the writer's time in two ways:
//!
//! - Between requests, the daemon runs one step per tick. A step copies at most one chunk
//!   (`APPLY_CHUNK_PAYLOADS`), so a request waits behind at most one chunk.
//! - Inside writes, as a write controller (`debt`). Each user block admitted while the active
//!   cleaner runs adds the copies that keep free space level, `live / gain` for the current
//!   victim, raised by a ramp as free space nears the throttle floor. Past one window of debt a
//!   write runs one step without waiting (slowdown). Past four windows, or at the floor, it waits
//!   for the cleaner (stop). Writes slow down gradually instead of meeting a wall.
//!
//! Freeing is batched: up to eight cleaned victims share one pair of checkpoints, and the
//! checkpoint interval grows with the dirty mapping pages, so that checkpoints, which write every
//! dirty page, stay a small part of the log's writes (`Volume::checkpoint_due`).
use super::budget::CleanerShape;
use crate::{AlignedBlock, BLOCK_SIZE};
use std::io;

pub(crate) mod active;
pub(crate) mod cleaner;
pub(crate) mod debt;
pub(crate) mod scanner;
pub mod scheduler;
pub(crate) mod select;

/// Bytes of one proposal entry across the three entry arrays of a `ProposalBuffer`.
pub(crate) const ENTRY_BYTES: usize = size_of::<EntryKind>() + 2 * size_of::<u32>();

/// A current metadata record found in a victim. The writer re-emits it by marking the page
/// dirty; publication then writes it on the User head and the old record dies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MetadataKind {
    Direct,
    Indirect,
    Table,
}

/// One record found in a scan window. Its bytes are the window arena's block at `source_block`.
/// `ProposalBuffer` stores entries field by field; this is the decoded value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    /// A raw payload whose current mapping still named its source block when scanned.
    Payload { lba: u32, source_block: u32 },
    /// A mapping snapshot at `source_block`; the writer decides whether it is current.
    Snapshot { page_id: u32, source_block: u32 },
    Metadata {
        kind: MetadataKind,
        id: u32,
        source_block: u32,
    },
}

/// The variant of a stored entry: the first of the three entry arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum EntryKind {
    Payload,
    Snapshot,
    Direct,
    Indirect,
    Table,
}

impl Entry {
    /// The entry's arrays: its kind, its ID (LBA, mapping page ID or metadata page ID) and its
    /// source block.
    const fn fields(self) -> (EntryKind, u32, u32) {
        match self {
            Self::Payload { lba, source_block } => (EntryKind::Payload, lba, source_block),
            Self::Snapshot {
                page_id,
                source_block,
            } => (EntryKind::Snapshot, page_id, source_block),
            Self::Metadata {
                kind,
                id,
                source_block,
            } => {
                let kind = match kind {
                    MetadataKind::Direct => EntryKind::Direct,
                    MetadataKind::Indirect => EntryKind::Indirect,
                    MetadataKind::Table => EntryKind::Table,
                };
                (kind, id, source_block)
            }
        }
    }

    const fn from_fields(kind: EntryKind, id: u32, source_block: u32) -> Self {
        let metadata = match kind {
            EntryKind::Payload => {
                return Self::Payload {
                    lba: id,
                    source_block,
                };
            }
            EntryKind::Snapshot => {
                return Self::Snapshot {
                    page_id: id,
                    source_block,
                };
            }
            EntryKind::Direct => MetadataKind::Direct,
            EntryKind::Indirect => MetadataKind::Indirect,
            EntryKind::Table => MetadataKind::Table,
        };
        Self::Metadata {
            kind: metadata,
            id,
            source_block,
        }
    }
}

/// A scan window over one victim. Its arena holds the raw blocks that were read; `entries`
/// name the live candidates inside it. Ownership moves to the writer and back.
pub(crate) struct ProposalBuffer {
    pub(crate) victim: u32,
    /// The victim's seal LSN when scanned: the source identity the writer checks at apply.
    pub(crate) seal_lsn: u64,
    /// The first physical block held in `arena[0]`.
    pub(crate) window_start: u32,
    pub(crate) arena: Box<[AlignedBlock]>,
    /// The entries, one array per field; `entry_count` of each are in use.
    entry_kind: Box<[EntryKind]>,
    entry_id: Box<[u32]>,
    entry_source_block: Box<[u32]>,
    pub(crate) entry_count: usize,
    /// Payload entry indexes sorted by LBA, filled by the scanner.
    pub(crate) payload_order: Box<[u32]>,
    pub(crate) payload_count: usize,
    /// Whether this window reached the victim's closing link.
    pub(crate) last_window: bool,
    /// One bit per window block, set when the writer saw a live payload there at dispatch.
    /// The scanner proposes only those payloads; the writer checks each again at apply, so a
    /// bit that went stale costs a wasted proposal, never a lost block.
    live: Box<[u64]>,
}

impl ProposalBuffer {
    pub(crate) fn new(shape: CleanerShape) -> io::Result<Self> {
        let blocks = shape.window_blocks as usize;
        let mut arena = Vec::new();
        arena
            .try_reserve_exact(blocks)
            .map_err(|_| io::Error::other("proposal arena allocation failed"))?;
        arena.resize_with(blocks, || AlignedBlock([0; BLOCK_SIZE]));
        Ok(Self {
            victim: 0,
            seal_lsn: 0,
            window_start: 0,
            arena: arena.into_boxed_slice(),
            entry_kind: super::segments::filled(blocks, EntryKind::Table)?,
            entry_id: super::segments::filled(blocks, 0)?,
            entry_source_block: super::segments::filled(blocks, 0)?,
            entry_count: 0,
            payload_order: super::segments::filled(blocks, 0)?,
            payload_count: 0,
            last_window: false,
            live: super::segments::filled(blocks.div_ceil(64), 0)?,
        })
    }

    pub(crate) fn allocated_bytes(&self) -> usize {
        std::mem::size_of_val(self.arena.as_ref())
            + std::mem::size_of_val(self.entry_kind.as_ref())
            + std::mem::size_of_val(self.entry_id.as_ref())
            + std::mem::size_of_val(self.entry_source_block.as_ref())
            + std::mem::size_of_val(self.payload_order.as_ref())
            + std::mem::size_of_val(self.live.as_ref())
    }

    /// The writer's side of a dispatch: records which blocks of the window starting at
    /// `window_start` hold live payloads, for `blocks` blocks.
    pub(crate) fn fill_live(
        &mut self,
        window_start: u32,
        blocks: usize,
        live: impl Fn(u32) -> bool,
    ) {
        assert!(blocks <= self.arena.len(), "a window fits its buffer");
        self.window_start = window_start;
        self.live.fill(0);
        for offset in 0..blocks {
            if live(window_start + offset as u32) {
                self.live[offset / 64] |= 1 << (offset % 64);
            }
        }
    }

    /// Whether the writer saw a live payload at `block` when it dispatched this window.
    pub(crate) fn is_live(&self, block: u32) -> bool {
        let offset = (block - self.window_start) as usize;
        self.live[offset / 64] & (1 << (offset % 64)) != 0
    }

    /// Starts a scan of the window. Keeps the live bits the writer filled at dispatch.
    pub(crate) fn reset(&mut self, victim: u32, seal_lsn: u64, window_start: u32) {
        self.victim = victim;
        self.seal_lsn = seal_lsn;
        self.window_start = window_start;
        self.entry_count = 0;
        self.payload_count = 0;
        self.last_window = false;
    }

    pub(crate) fn entry(&self, index: usize) -> Entry {
        assert!(index < self.entry_count, "entry in use");
        Entry::from_fields(
            self.entry_kind[index],
            self.entry_id[index],
            self.entry_source_block[index],
        )
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = Entry> + '_ {
        (0..self.entry_count).map(|index| self.entry(index))
    }

    /// The bytes of `block`, which this window read.
    pub(crate) fn block(&self, block: u32) -> &[u8; BLOCK_SIZE] {
        &self.arena[(block - self.window_start) as usize].0
    }

    fn push(&mut self, entry: Entry) {
        assert!(
            self.entry_count < self.entry_kind.len(),
            "one entry per window block"
        );
        let (kind, id, source_block) = entry.fields();
        self.entry_kind[self.entry_count] = kind;
        self.entry_id[self.entry_count] = id;
        self.entry_source_block[self.entry_count] = source_block;
        if kind == EntryKind::Payload {
            self.payload_order[self.payload_count] = self.entry_count as u32;
            self.payload_count += 1;
        }
        self.entry_count += 1;
    }

    pub(crate) fn payload_count(&self) -> usize {
        self.payload_count
    }

    /// Payload entries in LBA order, as the writer packs them.
    pub(crate) fn sorted_payloads(&self) -> impl Iterator<Item = Entry> + '_ {
        self.payload_order[..self.payload_count]
            .iter()
            .map(|&index| self.entry(index as usize))
    }

    /// The payload entry at position `order` of the LBA order.
    pub(crate) fn sorted_payload(&self, order: usize) -> Entry {
        self.entry(self.payload_order[order] as usize)
    }

    fn sort_payloads(&mut self) {
        // Payload entries hold their LBA in the ID array.
        let lbas = &self.entry_id;
        self.payload_order[..self.payload_count]
            .sort_unstable_by_key(|&index| lbas[index as usize]);
    }
}

/// Counters for reclamation work and progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReclaimStats {
    pub victims_selected: u64,
    pub windows_scanned: u64,
    pub scan_blocks_read: u64,
    pub payloads_proposed: u64,
    pub payloads_copied: u64,
    /// Proposed payloads whose mapping moved before apply.
    pub payloads_stale: u64,
    /// Proposals rejected because the victim was no longer the same sealed incarnation.
    pub proposals_rejected_source: u64,
    pub snapshots_copied: u64,
    pub snapshots_dirtied: u64,
    pub index_pages_dirtied: u64,
    pub table_pages_dirtied: u64,
    pub victims_pending: u64,
    /// Sealed segments released without a scan: remaps or a publication emptied them.
    pub segments_released_without_scan: u64,
    /// Segments freed by barrier publications.
    pub segments_freed: u64,
    /// Segments freed by any publication: barriers, checkpoints and pressure publications. The
    /// active cleaner's progress check credits this count.
    pub segments_freed_total: u64,
    pub barrier_publications: u64,
    pub discards_issued: u64,
    pub discards_failed: u64,
    /// Live payloads whose bytes failed their checksum in a scan; never relocated.
    pub payloads_corrupt: u64,
    pub pressure_steps: u64,
    /// Pressure steps that blocked on the cleaner's report.
    pub pressure_waits: u64,
    pub enospc_all_live: u64,
    /// Victim selections. Each one examines every segment, so the selection cost is this
    /// count times the segment count.
    pub select_calls: u64,
    /// Windows of active victims that freed no more blocks than their cleaning appended.
    pub active_stalls: u64,
    /// Active steps that found no victim to start and paused the active cleaner.
    pub active_pauses: u64,
    /// Steps a write ran, before taking a new block, because the active cleaner owed more than
    /// one window of copies.
    pub throttle_steps: u64,
    /// Throttle steps that blocked on the cleaner's report.
    pub throttle_waits: u64,
}

impl ReclaimStats {
    pub fn summary(&self) -> String {
        format!(
            "reclaim_victims_selected={} reclaim_windows_scanned={} reclaim_scan_blocks_read={} reclaim_payloads_proposed={} reclaim_payloads_copied={} reclaim_payloads_stale={} reclaim_proposals_rejected_source={} reclaim_snapshots_copied={} reclaim_snapshots_dirtied={} reclaim_index_pages_dirtied={} reclaim_table_pages_dirtied={} reclaim_victims_pending={} reclaim_segments_released_without_scan={} reclaim_segments_freed={} reclaim_segments_freed_total={} reclaim_barrier_publications={} reclaim_discards_issued={} reclaim_discards_failed={} reclaim_payloads_corrupt={} reclaim_pressure_steps={} reclaim_pressure_waits={} reclaim_enospc_all_live={} reclaim_select_calls={} reclaim_active_stalls={} reclaim_active_pauses={} reclaim_throttle_steps={} reclaim_throttle_waits={}",
            self.victims_selected,
            self.windows_scanned,
            self.scan_blocks_read,
            self.payloads_proposed,
            self.payloads_copied,
            self.payloads_stale,
            self.proposals_rejected_source,
            self.snapshots_copied,
            self.snapshots_dirtied,
            self.index_pages_dirtied,
            self.table_pages_dirtied,
            self.victims_pending,
            self.segments_released_without_scan,
            self.segments_freed,
            self.segments_freed_total,
            self.barrier_publications,
            self.discards_issued,
            self.discards_failed,
            self.payloads_corrupt,
            self.pressure_steps,
            self.pressure_waits,
            self.enospc_all_live,
            self.select_calls,
            self.active_stalls,
            self.active_pauses,
            self.throttle_steps,
            self.throttle_waits,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_round_trip_through_their_arrays_and_sort_payloads_by_lba() {
        let shape = CleanerShape {
            window_blocks: 8,
            proposal_buffers: 1,
        };
        let mut buffer = ProposalBuffer::new(shape).unwrap();
        assert_eq!(
            buffer.allocated_bytes(),
            8 * (BLOCK_SIZE + ENTRY_BYTES + 4) + 8
        );
        buffer.reset(1, 2, 100);
        let entries = [
            Entry::Payload {
                lba: 9,
                source_block: 100,
            },
            Entry::Snapshot {
                page_id: 3,
                source_block: 101,
            },
            Entry::Payload {
                lba: 4,
                source_block: 102,
            },
            Entry::Metadata {
                kind: MetadataKind::Direct,
                id: 5,
                source_block: 103,
            },
            Entry::Metadata {
                kind: MetadataKind::Indirect,
                id: 6,
                source_block: 104,
            },
            Entry::Metadata {
                kind: MetadataKind::Table,
                id: 7,
                source_block: 105,
            },
        ];
        for entry in entries {
            buffer.push(entry);
        }
        buffer.sort_payloads();
        assert!(buffer.entries().eq(entries));
        assert_eq!(buffer.payload_count(), 2);
        assert_eq!(
            buffer.sorted_payloads().collect::<Vec<_>>(),
            [entries[2], entries[0]]
        );
        buffer.arena[2].0[0] = 7;
        assert_eq!(buffer.block(102)[0], 7);
    }

    #[test]
    fn live_bits_cover_a_window_across_word_boundaries() {
        let shape = CleanerShape {
            window_blocks: 130,
            proposal_buffers: 1,
        };
        let mut buffer = ProposalBuffer::new(shape).unwrap();
        let live = [1000_u32, 1063, 1064, 1128, 1129];
        buffer.fill_live(1000, 130, |block| live.contains(&block));
        for block in 1000..1130 {
            assert_eq!(
                buffer.is_live(block),
                live.contains(&block),
                "block {block}"
            );
        }
        // A shorter window clears what the previous one set.
        buffer.fill_live(2000, 10, |_| false);
        assert!((2000..2010).all(|block| !buffer.is_live(block)));
        buffer.reset(7, 9, 2000);
        assert_eq!(
            buffer.window_start, 2000,
            "reset keeps the dispatched window"
        );
    }
}
