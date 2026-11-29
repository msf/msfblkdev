use super::*;
use crate::format_v5::{
    RecordKind,
    reservation::{Reservation, ensure_user_space},
    small_records::LbaDiscard,
};

impl Volume {
    /// Unmaps `count` blocks from `lba`. Buffered writes inside the range are dropped first, so
    /// request order wins: a discard after a buffered write removes that value (review T5).
    /// Reads return zeros afterwards; FLUSH makes the discard durable like a write.
    pub fn discard_blocks(&mut self, lba: u32, count: u32) -> io::Result<()> {
        self.check_operational()?;
        let volume_blocks = self.volume_blocks();
        if count == 0 || lba > volume_blocks || count > volume_blocks - lba {
            return Err(invalid_input("invalid discard range"));
        }
        if self.write_buffer.remove_range(lba, count) {
            self.buffered_pages = self.write_buffer.distinct_pages();
        }
        let capacity = self.mapping.cache.snapshot().sizing.capacity as u32;
        let mut start = lba;
        let end = lba + count;
        // Bounded: each chunk unmaps at least one page.
        while start < end {
            let first_page = start / ENTRIES_PER_PAGE as u32;
            let last_page = ((end - 1) / ENTRIES_PER_PAGE as u32).min(first_page + capacity - 1);
            // In u64: the end of the volume's last page can pass u32::MAX.
            let page_end = (u64::from(last_page) + 1) * ENTRIES_PER_PAGE as u64;
            let chunk_end = u32::try_from(u64::from(end).min(page_end)).expect("at most end");
            let result = self.discard_chunk(start, chunk_end - start, first_page..=last_page);
            self.latch(result)?;
            start = chunk_end;
        }
        Ok(())
    }

    /// Write-zeroes has the same durable effect as a discard on this device: reads return
    /// zeros. NOUNMAP hints are honored by unmapping anyway, which preserves the contract.
    pub fn write_zeroes(&mut self, lba: u32, count: u32) -> io::Result<()> {
        self.discard_blocks(lba, count)
    }

    fn discard_chunk(
        &mut self,
        lba: u32,
        count: u32,
        pages: std::ops::RangeInclusive<u32>,
    ) -> io::Result<()> {
        let page_count = (*pages.end() - *pages.start() + 1) as usize;
        let capacity = self.mapping.cache.snapshot().sizing.capacity;
        assert!(page_count <= capacity, "chunk fits the cache");
        // Every page must be unmapped before any checkpoint can pass the record's LSN. Dirty
        // pages outside the chunk: all dirty pages minus the chunk's dirty ones, one lookup per
        // chunk page instead of a walk over every cache slot.
        let chunk_dirty = pages
            .clone()
            .filter(|&page_id| self.mapping.cache.is_dirty(page_id))
            .count();
        let unrelated_dirty = self.mapping.cache.dirty_count() - chunk_dirty;
        debug_assert_eq!(
            unrelated_dirty,
            self.mapping
                .cache
                .dirty_pages()
                .filter(|(page_id, _)| !pages.contains(page_id))
                .count(),
            "the union count matches a scan of the cache"
        );
        if unrelated_dirty + page_count > capacity {
            self.mapping
                .publish(&mut self.backing_io, &self.backing, &mut self.log)?;
            self.mapping.pressure_checkpoints += 1;
        }
        let reservation =
            Reservation::for_metadata(1, page_count, self.mapping.cache.dirty_count())?;
        let demanded = reservation.demanded_blocks(self.log.geometry) + self.maintenance_debt();
        if ensure_user_space(&self.log, self.reserve, demanded).is_err() {
            self.reclaim_for_space(demanded)?;
        }
        self.log.append_metadata(
            &mut self.backing_io,
            &self.backing,
            HeadId::User,
            RecordKind::LbaDiscard,
            |log, header, bytes| {
                let mut record = LbaDiscard::empty(header);
                assert!(record.push(lba, count));
                record.encode(log.geometry, bytes)
            },
        )?;
        #[cfg(any(test, feature = "test-failpoints"))]
        crate::pause_at_test_failpoint("discard-write-complete")?;
        for page_id in pages {
            let page_first = page_id * ENTRIES_PER_PAGE as u32;
            let range_last = lba + count - 1;
            let first = (lba.max(page_first) - page_first) as usize;
            // Computed from the page's first LBA: its last LBA can pass u32::MAX.
            let last = if range_last / ENTRIES_PER_PAGE as u32 == page_id {
                (range_last - page_first) as usize
            } else {
                ENTRIES_PER_PAGE - 1
            };
            let mut unmapped = [0_u32; ENTRIES_PER_PAGE];
            let applied = self.mapping.with_page(
                &mut self.backing_io,
                &self.backing,
                &mut self.log,
                page_id,
                CheckpointPolicy::Forbid,
                |mut page| {
                    let mut applied = 0;
                    for entry in first..=last {
                        let old = page.entries().physical_addr[entry];
                        if old == 0 {
                            continue;
                        }
                        page.update(entry, 0, crate::PayloadChecksum::ZERO)
                            .map_err(|error| {
                                io::Error::other(format!("mapping update: {error:?}"))
                            })?;
                        unmapped[applied] = old;
                        applied += 1;
                    }
                    Ok(applied)
                },
            )?;
            for &old in &unmapped[..applied] {
                self.remap(old, 0)?;
            }
        }
        Ok(())
    }
}
