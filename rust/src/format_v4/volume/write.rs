use super::*;
use crate::MAXIMUM_PAYLOAD_BLOCKS;
use crate::accounted_io::{WriteKind, WriteRequests};
use crate::format_v4::{
    NO_PREVIOUS_BOUNDARY, RecordHeader, RecordKind,
    data_record::DataRecord,
    heads::plan_append,
    reservation::{Reservation, ensure_user_space},
};
use io_uring::types;
use std::os::fd::AsRawFd;

/// Data records one release submits together before it waits for them. A full default buffer
/// (1,014 blocks) packs into three records; a larger configured buffer takes several groups. A
/// group holds fewer records when their write requests would not fit one ring.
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

/// Fills `iovecs` with the blocks of `record`, one iovec each: its payloads by reference from
/// the buffer arena, then `footer`. `iovecs` must stay untouched until the record's writes
/// complete.
fn record_iovecs(
    buffer: &WriteBackBuffer,
    record: &DataRecord,
    geometry: Geometry,
    footer: &AlignedBlock,
    iovecs: &mut ReleaseIovecs,
) -> io::Result<()> {
    let count = record.header.payload_count(geometry)?;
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
    Ok(())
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
        let room = self.log.head(HeadId::User).room(geometry);
        plan_append(geometry, room, self.write_buffer.len() as u64, 0).links == 0
    }

    fn release_grouped(&mut self) -> io::Result<()> {
        let mut group = self.release_group.take().expect("one release at a time");
        let result = self.release_groups(&mut group);
        self.release_group = Some(group);
        result
    }

    /// Writes the buffer as groups of up to `RECORDS_IN_FLIGHT` records: it submits the write
    /// requests of a group together and waits for all of them, then commits each record and
    /// installs its mappings in LSN order. A record counts as written only when all its requests
    /// have completed. A failed or short request installs nothing of its group; the caller
    /// latches the volume. Records that completed beside a failed one are never acknowledged,
    /// and recovery replays only the log's valid prefix. A crash can leave completed records
    /// after a missing one; this is safe only because no group crosses a segment link and
    /// recovery zeroes from the tail to the end of the open segment.
    fn release_groups(&mut self, group: &mut ReleaseGroup) -> io::Result<()> {
        let geometry = self.log.geometry;
        let mut start = 0;
        // Bounded by the buffer: every group writes at least one payload.
        while start < self.write_buffer.len() {
            let mut requests = WriteRequests::new();
            let records;
            (records, start) = self.encode_group(group, start, &mut requests)?;
            self.backing_io.write(&requests, WriteKind::UserRecords)?;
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

    /// Encodes the next group from buffer position `start`: up to `RECORDS_IN_FLIGHT` records
    /// whose write requests fit one batch, and adds those requests to `requests`. Returns the
    /// group's record count and the buffer position after it.
    fn encode_group(
        &self,
        group: &mut ReleaseGroup,
        mut start: usize,
        requests: &mut WriteRequests,
    ) -> io::Result<(usize, usize)> {
        let geometry = self.log.geometry;
        let volume_id = self.log.volume_id;
        let limits = self.backing_io.write_limits;
        let mut head = self.log.head(HeadId::User);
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
            let first_block = header.start(geometry)?;
            // The first record always fits: one record needs at most one batch of requests.
            let needed = limits.requests(u64::from(first_block), end - start + 1);
            if needed.count() > requests.remaining() {
                break;
            }
            head.advance(header);
            group.records[records] = encode_data_record(
                &self.write_buffer,
                volume_id,
                geometry,
                header,
                start..end,
                &mut group.footers[records].0,
            )?;
            record_iovecs(
                &self.write_buffer,
                &group.records[records],
                geometry,
                &group.footers[records],
                &mut group.iovecs[records],
            )?;
            let fd = types::Fd(self.backing.as_raw_fd());
            requests.push_vectored(fd, &group.iovecs[records].0, first_block, limits);
            records += 1;
            start = end;
        }
        Ok((records, start))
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
        record_iovecs(
            &self.write_buffer,
            record,
            self.log.geometry,
            &self.footer_scratch,
            &mut self.release_iovecs,
        )?;
        let mut requests = WriteRequests::new();
        requests.push_vectored(
            types::Fd(self.backing.as_raw_fd()),
            &self.release_iovecs.0,
            start,
            self.backing_io.write_limits,
        );
        self.backing_io.write(&requests, WriteKind::UserRecords)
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
