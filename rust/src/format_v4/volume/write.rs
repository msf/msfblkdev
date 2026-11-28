use super::*;
use crate::format_v4::{
    NO_PREVIOUS_BOUNDARY, RecordHeader, RecordKind,
    data_record::DataRecord,
    reservation::{Reservation, ensure_user_space},
};
use crate::{MAXIMUM_PAYLOAD_BLOCKS, accounted_io::submit_user_record};
use io_uring::{opcode, squeue, types};
use std::os::fd::AsRawFd;

/// Data records one release submits together before it waits for them. A full default buffer
/// (1,024 blocks) packs into at most four records.
const RECORDS_IN_FLIGHT: usize = 4;

/// Preallocated state for the records one grouped release has in flight: each record's LBAs and
/// checksums, its footer block and its `writev` iovecs.
pub(crate) struct ReleaseGroup {
    records: Box<[DataRecord]>,
    footers: Box<[AlignedBlock]>,
    iovecs: Box<[ReleaseIovecs]>,
}

impl ReleaseGroup {
    pub(crate) fn new() -> Self {
        let header = RecordHeader {
            kind: RecordKind::Data,
            volume_id: 0,
            lsn: 0,
            previous_boundary: NO_PREVIOUS_BOUNDARY,
            boundary: 0,
        };
        Self {
            records: (0..RECORDS_IN_FLIGHT)
                .map(|_| DataRecord::empty(header))
                .collect(),
            footers: (0..RECORDS_IN_FLIGHT)
                .map(|_| AlignedBlock([0; BLOCK_SIZE]))
                .collect(),
            iovecs: (0..RECORDS_IN_FLIGHT)
                .map(|_| ReleaseIovecs(Vec::with_capacity(MAXIMUM_PAYLOAD_BLOCKS + 1)))
                .collect(),
        }
    }

    /// Heap this state holds, for the fixed-scratch account.
    pub(crate) const fn allocated_bytes() -> u64 {
        (RECORDS_IN_FLIGHT
            * (size_of::<DataRecord>()
                + BLOCK_SIZE
                + (MAXIMUM_PAYLOAD_BLOCKS + 1) * size_of::<libc::iovec>())) as u64
    }
}

/// Encodes the record of `buffer.lbas[range]` under `header` and its footer into `footer`.
fn encode_data_record(
    buffer: &WriteBackBuffer,
    volume_id: u64,
    geometry: Geometry,
    header: RecordHeader,
    range: std::ops::Range<usize>,
    footer: &mut [u8; BLOCK_SIZE],
) -> io::Result<DataRecord> {
    let start = header.start(geometry)?;
    let mut record = DataRecord::empty(header);
    for (index, &lba) in buffer.lbas[range].iter().enumerate() {
        record.lba_ids[index] = lba;
        record.checksums[index] = payload_checksum(
            volume_id,
            lba,
            start + index as u32,
            buffer
                .get(lba)
                .expect("buffered payload retains its arena slot"),
        );
    }
    record.encode(geometry, footer)?;
    Ok(record)
}

/// The `writev` of `record`: its payloads by reference from the buffer arena, then `footer`.
/// `iovecs` must stay untouched until the write completes.
fn record_write(
    backing: &File,
    buffer: &WriteBackBuffer,
    record: &DataRecord,
    geometry: Geometry,
    footer: &AlignedBlock,
    iovecs: &mut ReleaseIovecs,
) -> io::Result<(squeue::Entry, i32)> {
    let count = record.header.payload_count(geometry)?;
    let start = record.header.start(geometry)?;
    let iovecs = &mut iovecs.0;
    iovecs.clear();
    for &lba in record.lba_ids.iter().take(count) {
        let payload = buffer
            .get(lba)
            .expect("buffered payload retains its arena slot");
        iovecs.push(libc::iovec {
            iov_base: payload.as_ptr() as *mut libc::c_void,
            iov_len: BLOCK_SIZE,
        });
    }
    iovecs.push(libc::iovec {
        iov_base: footer.0.as_ptr() as *mut libc::c_void,
        iov_len: BLOCK_SIZE,
    });
    let write = opcode::Writev::new(
        types::Fd(backing.as_raw_fd()),
        iovecs.as_ptr(),
        iovecs.len() as u32,
    )
    .offset(u64::from(start) * BLOCK_SIZE as u64)
    .build();
    Ok((write, ((count + 1) * BLOCK_SIZE) as i32))
}

impl Volume {
    pub fn write_block(&mut self, lba: u32, data: &[u8; BLOCK_SIZE]) -> io::Result<()> {
        self.check_operational()?;
        if lba >= self.volume_blocks() {
            return Err(invalid_input("invalid logical block"));
        }
        if self.write_buffer.get(lba).is_some() {
            self.write_buffer.store(lba, data);
            return Ok(());
        }
        let mut reservation = Reservation::admit(
            &self.write_buffer.lbas,
            self.buffered_pages,
            self.mapping.cache.dirty_count(),
            lba,
        )?;
        let demanded = reservation.demanded_blocks(self.log.geometry) + self.maintenance_debt();
        if ensure_user_space(&self.log, self.reserve, demanded).is_err() {
            self.reclaim_for_space(demanded)?;
            // Pressure may have released the buffer: count the pending pages again.
            reservation = Reservation::admit(
                &self.write_buffer.lbas,
                self.buffered_pages,
                self.mapping.cache.dirty_count(),
                lba,
            )?;
        }
        assert!(self.write_buffer.store(lba, data), "new buffered LBA");
        self.buffered_pages = reservation.pending_pages as usize;
        if self.write_buffer.len() == self.write_buffer.capacity() {
            self.release_records(ReleaseTrigger::Full)?;
        }
        Ok(())
    }

    pub(super) fn release_records(&mut self, trigger: ReleaseTrigger) -> io::Result<()> {
        if self.write_buffer.len() == 0 {
            return Ok(());
        }
        match trigger {
            ReleaseTrigger::Full => self.release_stats.full_releases += 1,
            ReleaseTrigger::Flush => self.release_stats.flush_releases += 1,
            ReleaseTrigger::Pressure => self.release_stats.pressure_releases += 1,
        }
        self.write_buffer.sort_by_lba();
        let preparation = self.prepare_release();
        self.latch(preparation)?;
        if self.release_can_group() {
            self.release_stats.grouped_releases += 1;
            let released = self.release_grouped();
            self.latch(released)?;
            self.write_buffer.clear();
            self.buffered_pages = 0;
            return Ok(());
        }
        let mut start = 0;
        // Bounded by the buffer: every iteration writes payloads or opens a segment with room.
        while start < self.write_buffer.len() {
            let room = self.log.head(HeadId::User).payload_room(self.log.geometry);
            if room == 0 {
                let advanced =
                    self.log
                        .advance_head(&mut self.backing_io, &self.backing, HeadId::User);
                self.latch(advanced)?;
                continue;
            }
            let end = (start + room.min(MAXIMUM_PAYLOAD_BLOCKS)).min(self.write_buffer.len());
            let result = self.write_record(start..end);
            self.latch(result)?;
            start = end;
        }
        self.write_buffer.clear();
        self.buffered_pages = 0;
        Ok(())
    }

    /// Publishes first when the group's pages would not fit the cache or the replay bound.
    fn prepare_release(&mut self) -> io::Result<()> {
        let payloads = self.write_buffer.len();
        let record_bytes =
            (payloads + payloads.div_ceil(MAXIMUM_PAYLOAD_BLOCKS)) as u64 * BLOCK_SIZE as u64;
        let since_checkpoint = self.log.blocks_since_checkpoint * BLOCK_SIZE as u64;
        // Dirty pages this buffer does not touch: all dirty pages minus the touched ones that
        // are dirty. Counting from the buffer's side costs one lookup per touched page; walking
        // the cache cost one cache miss per resident slot on every release.
        let unrelated_dirty = self.mapping.cache.dirty_count() - self.touched_dirty_pages();
        debug_assert_eq!(
            unrelated_dirty,
            self.mapping
                .cache
                .dirty_pages()
                .filter(|(page_id, _)| {
                    self.write_buffer
                        .lbas
                        .binary_search_by(|lba| (lba / ENTRIES_PER_PAGE as u32).cmp(page_id))
                        .is_err()
                })
                .count(),
            "the union count matches a scan of the cache"
        );
        let pressure =
            unrelated_dirty + self.buffered_pages > self.mapping.cache.snapshot().sizing.capacity;
        if pressure || since_checkpoint + record_bytes > self.checkpoint_after_bytes {
            self.mapping
                .publish(&mut self.backing_io, &self.backing, &mut self.log)?;
            if pressure {
                self.mapping.pressure_checkpoints += 1;
            }
        }
        Ok(())
    }

    /// Distinct mapping pages of the buffered LBAs that are already dirty. The LBAs are sorted,
    /// so equal pages are adjacent.
    fn touched_dirty_pages(&self) -> usize {
        debug_assert!(
            self.write_buffer.lbas.is_sorted(),
            "release sorts the buffer first"
        );
        let mut previous = None;
        let mut dirty = 0;
        for &lba in &self.write_buffer.lbas {
            let page_id = lba / ENTRIES_PER_PAGE as u32;
            if previous != Some(page_id) {
                previous = Some(page_id);
                dirty += usize::from(self.mapping.cache.is_dirty(page_id));
            }
        }
        dirty
    }

    /// Whether this release can submit its records in groups: nothing observes writes one at a
    /// time (I/O ledger, test seams, retained records for FSYNC-01 replay), and every record
    /// fits the User head's open segment, so no link block separates them.
    fn release_can_group(&self) -> bool {
        if !self.backing_io.batches_writes() || self.records_epoch.is_some() {
            return false;
        }
        let geometry = self.log.geometry;
        let mut head = self.log.head(HeadId::User);
        let mut remaining = self.write_buffer.len();
        let mut lsn = self.log.next_lsn;
        // Bounded by the buffer: every iteration places at least one payload or returns.
        while remaining > 0 {
            let room = head.payload_room(geometry);
            if room == 0 {
                return false;
            }
            let count = room.min(remaining);
            head.advance(head.header(RecordKind::Data, self.log.volume_id, lsn, count as u32));
            remaining -= count;
            lsn += 1;
        }
        true
    }

    fn release_grouped(&mut self) -> io::Result<()> {
        let mut group = self.release_group.take().expect("one release at a time");
        let result = self.release_groups(&mut group);
        self.release_group = Some(group);
        result
    }

    /// Writes the buffer as groups of up to `RECORDS_IN_FLIGHT` records: it submits a group's
    /// writes together and waits for all of them, then commits each record and installs its
    /// mappings in LSN order. A failed or short write installs nothing of its group; the caller
    /// latches the volume. Records that completed beside a failed one are never acknowledged,
    /// and recovery replays only the log's valid prefix.
    fn release_groups(&mut self, group: &mut ReleaseGroup) -> io::Result<()> {
        let geometry = self.log.geometry;
        let volume_id = self.log.volume_id;
        let mut start = 0;
        // Bounded by the buffer: every group writes at least one payload.
        while start < self.write_buffer.len() {
            let mut head = self.log.head(HeadId::User);
            let mut entries: [squeue::Entry; RECORDS_IN_FLIGHT] =
                std::array::from_fn(|_| opcode::Nop::new().build());
            let mut expected = [0_i32; RECORDS_IN_FLIGHT];
            let mut records = 0;
            while records < RECORDS_IN_FLIGHT && start < self.write_buffer.len() {
                let room = head.payload_room(geometry);
                assert!(room > 0, "a grouped release fits the open segment");
                let end = (start + room).min(self.write_buffer.len());
                let header = head.header(
                    RecordKind::Data,
                    volume_id,
                    self.log.next_lsn + records as u64,
                    (end - start) as u32,
                );
                head.advance(header);
                group.records[records] = encode_data_record(
                    &self.write_buffer,
                    volume_id,
                    geometry,
                    header,
                    start..end,
                    &mut group.footers[records].0,
                )?;
                (entries[records], expected[records]) = record_write(
                    &self.backing,
                    &self.write_buffer,
                    &group.records[records],
                    geometry,
                    &group.footers[records],
                    &mut group.iovecs[records],
                )?;
                records += 1;
                start = end;
            }
            self.backing_io
                .write_batch(&entries[..records], &expected[..records])?;
            for record in &group.records[..records] {
                #[cfg(any(test, feature = "test-failpoints"))]
                crate::pause_at_test_failpoint(crate::RECORD_WRITE_COMPLETE_FAILPOINT)?;
                let count = record.header.payload_count(geometry)?;
                self.log.data_committed(HeadId::User, record.header)?;
                self.install_record_mappings(record, count)?;
                self.release_stats.record(count);
            }
        }
        Ok(())
    }

    fn write_record(&mut self, range: std::ops::Range<usize>) -> io::Result<()> {
        let count = range.len();
        let header = self.log.data_header(HeadId::User, count);
        let record = self.encode_record(header, range.clone())?;
        self.submit_record(&record)?;
        #[cfg(any(test, feature = "test-failpoints"))]
        crate::pause_at_test_failpoint(crate::RECORD_WRITE_COMPLETE_FAILPOINT)?;
        self.log.data_committed(HeadId::User, header)?;
        self.install_record_mappings(&record, count)?;
        self.release_stats.record(count);
        Ok(())
    }

    fn encode_record(
        &mut self,
        header: RecordHeader,
        range: std::ops::Range<usize>,
    ) -> io::Result<DataRecord> {
        encode_data_record(
            &self.write_buffer,
            self.log.volume_id,
            self.log.geometry,
            header,
            range,
            &mut self.footer_scratch.0,
        )
    }

    fn submit_record(&mut self, record: &DataRecord) -> io::Result<()> {
        let count = record.header.payload_count(self.log.geometry)?;
        let start = record.header.start(self.log.geometry)?;
        self.retain_user_record(start, &record.lba_ids[..count])?;
        let (write, expected) = record_write(
            &self.backing,
            &self.write_buffer,
            record,
            self.log.geometry,
            &self.footer_scratch,
            &mut self.release_iovecs,
        )?;
        submit_user_record(&mut self.backing_io, write, record.header.lsn, expected)
    }

    /// Installs the mappings of a completed record, one mapping page at a time.
    pub(crate) fn install_record_mappings(
        &mut self,
        record: &DataRecord,
        count: usize,
    ) -> io::Result<()> {
        let geometry = self.log.geometry;
        let start = record.header.start(geometry)?;
        let mut first = 0;
        while first < count {
            let page_id = record.lba_ids[first] / ENTRIES_PER_PAGE as u32;
            let end = first
                + record.lba_ids[first..count]
                    .partition_point(|lba| *lba / ENTRIES_PER_PAGE as u32 == page_id);
            let mut remaps = [(0_u32, 0_u32); MAXIMUM_PAYLOAD_BLOCKS];
            let applied = self.mapping.with_page(
                &mut self.backing_io,
                &self.backing,
                &mut self.log,
                page_id,
                CheckpointPolicy::Forbid,
                |mut page| {
                    for index in first..end {
                        let entry = (record.lba_ids[index] % ENTRIES_PER_PAGE as u32) as usize;
                        let physical = start + index as u32;
                        remaps[index - first] = (page.entries().physical_addr[entry], physical);
                        page.update(entry, physical, record.checksums[index])
                            .map_err(|error| {
                                io::Error::other(format!("mapping update: {error:?}"))
                            })?;
                    }
                    #[cfg(any(test, feature = "test-failpoints"))]
                    crate::pause_at_test_failpoint(crate::MAPPING_PUBLISHED_FAILPOINT)?;
                    Ok(end - first)
                },
            )?;
            for &(old, new) in &remaps[..applied] {
                self.remap(old, new)?;
            }
            first = end;
        }
        Ok(())
    }
}
