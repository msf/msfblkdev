//! ADR-07's bounded cache. No backing I/O or persistence state lives here.
#![forbid(unsafe_code)]

mod clock;
pub(crate) mod sizing;
#[cfg(test)]
mod tests;

use crate::PayloadChecksum;
use clock::Clock;
use sizing::{Lookup, Sizing, filled_slice, new_lookup};

// ADR-12 packs 506 physical addresses and payload checksums into each mapping page.
pub(super) const ENTRIES_PER_PAGE: usize = 506;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MappingEntries {
    pub(super) physical_addr: [u32; ENTRIES_PER_PAGE],
    pub(super) payload_checksum: [PayloadChecksum; ENTRIES_PER_PAGE],
}

impl MappingEntries {
    pub(super) fn zeroed() -> Self {
        Self {
            physical_addr: [0; ENTRIES_PER_PAGE],
            payload_checksum: [PayloadChecksum::ZERO; ENTRIES_PER_PAGE],
        }
    }

    fn validate(&self, valid_entries: usize) -> Result<(), CacheError> {
        for (index, (&physical, &checksum)) in self
            .physical_addr
            .iter()
            .zip(&self.payload_checksum)
            .enumerate()
        {
            if (physical == 0 && checksum != PayloadChecksum::ZERO)
                || (index >= valid_entries && (physical != 0 || checksum != PayloadChecksum::ZERO))
            {
                return Err(CacheError::InvalidMapping);
            }
        }
        Ok(())
    }
}

/// One flag per cache slot, 64 slots to a word, so a walk over the flags reads no entries.
struct SlotFlags(Box<[u64]>);

impl SlotFlags {
    fn new(capacity: usize) -> Result<Self, CacheError> {
        Ok(Self(filled_slice(
            capacity.div_ceil(u64::BITS as usize),
            0,
        )?))
    }

    /// Bytes of the flags of `capacity` slots.
    const fn bytes(capacity: usize) -> usize {
        capacity.div_ceil(u64::BITS as usize) * size_of::<u64>()
    }

    fn get(&self, slot: usize) -> bool {
        self.0[slot / 64] & (1 << (slot % 64)) != 0
    }

    fn set(&mut self, slot: usize, value: bool) {
        let mask = 1 << (slot % 64);
        if value {
            self.0[slot / 64] |= mask;
        } else {
            self.0[slot / 64] &= !mask;
        }
    }

    fn clear_all(&mut self) {
        self.0.fill(0);
    }

    /// The set slots below `limit`, in slot order.
    fn ones(&self, limit: usize) -> impl Iterator<Item = usize> + '_ {
        self.0
            .iter()
            .enumerate()
            .take(limit.div_ceil(64))
            .flat_map(|(word_index, &word)| {
                // Bounded by the 64 bits of the word: each step clears the lowest set bit.
                std::iter::successors((word != 0).then_some(word), |&rest| {
                    let rest = rest & (rest - 1);
                    (rest != 0).then_some(rest)
                })
                .map(move |rest| word_index * 64 + rest.trailing_zeros() as usize)
            })
            .take_while(move |&slot| slot < limit)
    }

    fn allocated_bytes(&self) -> usize {
        size_of_val(self.0.as_ref())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CacheError {
    InvalidGeometry,
    InvalidCapacity,
    InvalidPage,
    InvalidEntry,
    InvalidMapping,
    SizeOverflow,
    AllocationFailed,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Access {
    Foreground,
    Recovery,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lookups {
    pub hits: u64,
    pub misses: u64,
}

impl Lookups {
    pub fn hit_rate(self) -> Option<f64> {
        let total = u128::from(self.hits) + u128::from(self.misses);
        (total != 0).then(|| self.hits as f64 / total as f64)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub foreground: Lookups,
    pub recovery: Lookups,
    pub clean_evictions: u64,
    pub victim_slots_examined: u64,
    pub checkpoint_required: u64,
    pub prefetched_pages: u64,
    pub prefetch_hits: u64,
    pub prefetch_unused_evictions: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub counters: Counters,
    pub resident_slots: usize,
    pub dirty_slots: usize,
    pub sizing: Sizing,
}

/// The cache keeps one array per slot field: entries, page IDs and two flag bitmaps.
pub(super) struct MappingCache {
    entries: Box<[MappingEntries]>,
    page_ids: Box<[u32]>,
    /// Pages changed since the last publication; they stay resident until it succeeds.
    dirty: SlotFlags,
    /// Pages loaded ahead of a demand read and not read since.
    prefetched: SlotFlags,
    dirty_order: Box<[u32]>,
    lookup: Lookup,
    clock: Clock,
    sizing: Sizing,
    volume_blocks: u32,
    resident: usize,
    /// Resident slots whose dirty flag is set. Every flag change goes through
    /// `CachedPage::set_dirty`, `checkpoint_published` or `reset`, so the hot write path reads
    /// this instead of scanning every slot.
    dirty_slots: usize,
    counters: Counters,
}

// A retry carries the already-counted acquisition, not a second hit or miss.
pub(super) struct PendingPage(u32);

pub(super) enum Acquisition<'a> {
    Resident(CachedPage<'a>),
    Vacant(VacantPage<'a>),
    CheckpointRequired(PendingPage),
}

pub(super) struct CachedPage<'a> {
    entries: &'a mut MappingEntries,
    slot: usize,
    dirty: &'a mut SlotFlags,
    valid_entries: usize,
    dirty_slots: &'a mut usize,
}

pub(super) struct VacantPage<'a> {
    cache: &'a mut MappingCache,
    page_id: u32,
    slot: usize,
}

impl MappingCache {
    pub(super) fn new(logical_bytes: u64, budget: Option<u64>) -> Result<Self, CacheError> {
        let sizing = Sizing::new(logical_bytes, budget)?;
        let lookup = new_lookup(sizing.capacity)?;
        let clock = Clock::new(sizing.capacity)?;
        let entries = filled_slice(sizing.capacity, MappingEntries::zeroed())?;
        let page_ids = filled_slice(sizing.capacity, 0)?;
        let dirty = SlotFlags::new(sizing.capacity)?;
        let prefetched = SlotFlags::new(sizing.capacity)?;
        assert_eq!(
            lookup.allocation_size(),
            sizing.lookup_bytes,
            "lookup allocation must match sizing"
        );
        assert_eq!(
            clock.allocated_bytes() + dirty.allocated_bytes() + prefetched.allocated_bytes(),
            sizing.policy_bytes,
            "policy allocation must match sizing"
        );
        assert_eq!(
            size_of_val(entries.as_ref()) + size_of_val(page_ids.as_ref()),
            sizing.slot_bytes,
            "slot allocation must match sizing"
        );
        Ok(Self {
            entries,
            page_ids,
            dirty,
            prefetched,
            dirty_order: filled_slice(sizing.capacity, 0)?,
            lookup,
            clock,
            sizing,
            volume_blocks: u32::try_from(logical_bytes / crate::BLOCK_SIZE as u64)
                .expect("validated geometry"),
            resident: 0,
            dirty_slots: 0,
            counters: Counters::default(),
        })
    }

    pub(super) fn acquire(
        &mut self,
        page_id: u32,
        access: Access,
    ) -> Result<Acquisition<'_>, CacheError> {
        self.validate_page(page_id)?;
        let hit = self.lookup.contains_key(&page_id);
        let counters = match access {
            Access::Foreground => &mut self.counters.foreground,
            Access::Recovery => &mut self.counters.recovery,
        };
        if hit {
            counters.hits += 1;
        } else {
            counters.misses += 1;
        }
        Ok(self.resolve(page_id))
    }

    pub(super) fn retry(&mut self, pending: PendingPage) -> Result<Acquisition<'_>, CacheError> {
        self.validate_page(pending.0)?;
        Ok(self.resolve(pending.0))
    }

    fn validate_page(&self, page_id: u32) -> Result<(), CacheError> {
        if page_id >= self.sizing.page_count {
            return Err(CacheError::InvalidPage);
        }
        Ok(())
    }

    fn valid_entries(&self, page_id: u32) -> usize {
        assert!(page_id < self.sizing.page_count, "validated page ID");
        usize::try_from(self.volume_blocks - page_id * ENTRIES_PER_PAGE as u32)
            .expect("volume blocks fit usize")
            .min(ENTRIES_PER_PAGE)
    }

    fn resolve(&mut self, page_id: u32) -> Acquisition<'_> {
        if let Some(&slot) = self.lookup.get(&page_id) {
            let slot = usize::try_from(slot).expect("slot fits usize");
            if self.prefetched.get(slot) {
                self.counters.prefetch_hits += 1;
                self.prefetched.set(slot, false);
            }
            self.clock.access(slot);
            let valid_entries = self.valid_entries(page_id);
            return Acquisition::Resident(CachedPage {
                entries: self.entries.get_mut(slot).expect("resident slot in range"),
                slot,
                dirty: &mut self.dirty,
                valid_entries,
                dirty_slots: &mut self.dirty_slots,
            });
        }
        let slot = if self.resident < self.entries.len() {
            Some(self.resident)
        } else {
            let dirty = &self.dirty;
            let (victim, examined) = self.clock.victim(|slot| !dirty.get(slot));
            self.counters.victim_slots_examined += examined;
            victim
        };
        match slot {
            Some(slot) => Acquisition::Vacant(VacantPage {
                cache: self,
                page_id,
                slot,
            }),
            None => {
                self.counters.checkpoint_required += 1;
                Acquisition::CheckpointRequired(PendingPage(page_id))
            }
        }
    }

    /// Whether `page_id` is resident, and if so whether it is dirty.
    pub(super) fn residency(&self, page_id: u32) -> Option<bool> {
        self.lookup
            .get(&page_id)
            .map(|slot| self.dirty.get(*slot as usize))
    }

    pub(super) fn dirty_pages(&self) -> impl Iterator<Item = (u32, &MappingEntries)> {
        self.dirty
            .ones(self.resident)
            .map(|slot| (self.page_ids[slot], &self.entries[slot]))
    }

    pub(super) fn sorted_dirty_pages(&mut self) -> impl Iterator<Item = (u32, &MappingEntries)> {
        let mut count = 0;
        for slot in self.dirty.ones(self.resident) {
            self.dirty_order[count] = self.page_ids[slot];
            count += 1;
        }
        self.dirty_order[..count].sort_unstable();
        self.dirty_order[..count].iter().map(|&id| {
            let slot = self.lookup[&id] as usize;
            (id, &self.entries[slot])
        })
    }

    pub(super) fn prefetch(
        &mut self,
        page_id: u32,
        entries: MappingEntries,
    ) -> Result<bool, CacheError> {
        self.validate_page(page_id)?;
        if self.lookup.contains_key(&page_id) {
            return Ok(false);
        }
        let slot = if self.resident < self.entries.len() {
            self.resident
        } else {
            let Some(slot) = self
                .clock
                .cold_candidates()
                .find(|&slot| !self.dirty.get(slot))
            else {
                return Ok(false);
            };
            self.clock.advance_past(slot);
            slot
        };
        VacantPage {
            cache: self,
            page_id,
            slot,
        }
        .install(entries)?;
        self.prefetched.set(slot, true);
        self.clock.remove(slot);
        self.counters.prefetched_pages += 1;
        Ok(true)
    }

    /// Forgets every resident page without reallocating. Recovery windows use this between
    /// passes after their snapshots are appended; dirty pages are discarded deliberately.
    pub(super) fn reset(&mut self) {
        self.lookup.clear();
        self.clock = Clock::new(self.sizing.capacity).expect("validated capacity");
        self.resident = 0;
        self.dirty_slots = 0;
        self.dirty.clear_all();
        self.prefetched.clear_all();
        assert_eq!(
            self.lookup.allocation_size(),
            self.sizing.lookup_bytes,
            "clearing keeps the lookup allocation"
        );
    }

    /// The caller must invoke this only after successful checkpoint publication.
    pub(super) fn checkpoint_published(&mut self) {
        self.dirty.clear_all();
        self.dirty_slots = 0;
    }

    /// The number of dirty resident pages, without scanning the slots.
    /// Whether `page_id` is resident and dirty: one lookup, no slot scan.
    pub(super) fn is_dirty(&self, page_id: u32) -> bool {
        self.lookup.get(&page_id).is_some_and(|&slot| {
            let slot = usize::try_from(slot).expect("slot fits usize");
            self.dirty.get(slot)
        })
    }

    pub(super) fn dirty_count(&self) -> usize {
        debug_assert_eq!(
            self.dirty_slots,
            self.dirty_pages().count(),
            "dirty counter must match the dirty flags"
        );
        self.dirty_slots
    }

    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            counters: self.counters,
            resident_slots: self.resident,
            dirty_slots: self.dirty_count(),
            sizing: self.sizing,
        }
    }
}

impl CachedPage<'_> {
    pub(super) fn entries(&self) -> &MappingEntries {
        self.entries
    }

    /// Forces the next publication to rewrite this page's snapshot without changing entries.
    pub(super) fn mark_dirty(&mut self) {
        self.set_dirty();
    }

    fn set_dirty(&mut self) {
        if !self.dirty.get(self.slot) {
            self.dirty.set(self.slot, true);
            *self.dirty_slots += 1;
        }
    }

    pub(super) fn update(
        &mut self,
        entry: usize,
        physical: u32,
        checksum: PayloadChecksum,
    ) -> Result<(), CacheError> {
        if entry >= self.valid_entries {
            return Err(CacheError::InvalidEntry);
        }
        if physical == 0 && checksum != PayloadChecksum::ZERO {
            return Err(CacheError::InvalidMapping);
        }
        *self
            .entries
            .physical_addr
            .get_mut(entry)
            .expect("validated entry") = physical;
        *self
            .entries
            .payload_checksum
            .get_mut(entry)
            .expect("validated entry") = checksum;
        self.set_dirty();
        Ok(())
    }
}

impl<'a> VacantPage<'a> {
    pub(super) fn prefetch_limit(&self, maximum: usize) -> usize {
        assert!(maximum > 0);
        let unused = self.cache.entries.len() - self.cache.resident;
        let available = unused.saturating_sub(usize::from(self.slot == self.cache.resident))
            + self
                .cache
                .clock
                .cold_candidates()
                .filter(|&slot| {
                    slot < self.cache.resident && slot != self.slot && !self.cache.dirty.get(slot)
                })
                .take(maximum - 1)
                .count();
        (1..maximum.min(available + 1))
            .take_while(|offset| {
                let id = self.page_id + *offset as u32;
                id < self.cache.sizing.page_count && !self.cache.lookup.contains_key(&id)
            })
            .count()
            + 1
    }

    pub(super) fn install(self, entries: MappingEntries) -> Result<CachedPage<'a>, CacheError> {
        let valid_entries = self.cache.valid_entries(self.page_id);
        entries.validate(valid_entries)?;
        assert!(
            self.slot < self.cache.entries.len(),
            "reserved slot in range"
        );
        assert!(
            !self.cache.dirty.get(self.slot),
            "dirty pages cannot be replaced"
        );
        if self.slot < self.cache.resident {
            if self.cache.prefetched.get(self.slot) {
                self.cache.counters.prefetch_unused_evictions += 1;
            }
            let removed = self.cache.lookup.remove(&self.cache.page_ids[self.slot]);
            assert_eq!(
                removed,
                Some(u32::try_from(self.slot).expect("slot fits")),
                "victim must be indexed"
            );
            self.cache.clock.remove(self.slot);
            self.cache.counters.clean_evictions += 1;
        } else {
            assert_eq!(
                self.slot, self.cache.resident,
                "unused slots fill sequentially"
            );
            self.cache.resident += 1;
        }
        let previous = self
            .cache
            .lookup
            .insert(self.page_id, u32::try_from(self.slot).expect("slot fits"));
        assert!(previous.is_none(), "page cannot occupy two slots");
        assert_eq!(
            self.cache.lookup.allocation_size(),
            self.cache.sizing.lookup_bytes,
            "lookup must not grow"
        );
        self.cache.page_ids[self.slot] = self.page_id;
        self.cache.prefetched.set(self.slot, false);
        let slot_entries = &mut self.cache.entries[self.slot];
        *slot_entries = entries;
        self.cache.clock.insert(self.slot);
        Ok(CachedPage {
            entries: slot_entries,
            slot: self.slot,
            dirty: &mut self.cache.dirty,
            valid_entries,
            dirty_slots: &mut self.cache.dirty_slots,
        })
    }
}
