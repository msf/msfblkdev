use super::{
    BODY_END, Geometry, RecordHeader, RecordKind, decode_metadata_record, require_zero,
    seal_metadata_record,
};
use crate::mapping_cache::{ENTRIES_PER_PAGE, MappingEntries};
use crate::{BLOCK_SIZE, PayloadChecksum, invalid_data, read_u32};
use std::io;

// ADR-12's explicit offsets; native MappingEntries is never cast to bytes.
const PAGE_ID_OFFSET: usize = 32;
const ADDRESS_OFFSET: usize = 36;
const PAYLOAD_CHECKSUM_OFFSET: usize = ADDRESS_OFFSET + ENTRIES_PER_PAGE * 4;
const UNUSED_OFFSET: usize = PAYLOAD_CHECKSUM_OFFSET + ENTRIES_PER_PAGE * PayloadChecksum::BYTES;
const _: () = assert!(
    UNUSED_OFFSET <= BODY_END && BODY_END - UNUSED_OFFSET < 4 + PayloadChecksum::BYTES,
    "the entries fill the body"
);

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MappingPageRecord {
    pub(crate) header: RecordHeader,
    pub(crate) page_id: u32,
    pub(crate) entries: MappingEntries,
}

pub(crate) struct PageExpectation {
    pub(crate) geometry: Geometry,
    pub(crate) volume_id: u64,
    pub(crate) page_id: u32,
    pub(crate) boundary: u32,
    pub(crate) maximum_lsn: u64,
}

/// Validates entry arrays against the volume geometry. Format 5 addresses can precede or
/// follow the snapshot because segments are reused; every nonzero address lies in a segment.
pub(crate) fn validate_entries(
    entries: &MappingEntries,
    geometry: Geometry,
    page_id: u32,
) -> io::Result<()> {
    let valid_entries = geometry.page_entries(page_id)?;
    for index in 0..ENTRIES_PER_PAGE {
        let physical = entries.physical_addr[index];
        let checksum = entries.payload_checksum[index];
        if (physical == 0 && checksum != PayloadChecksum::ZERO)
            || (index >= valid_entries && (physical != 0 || checksum != PayloadChecksum::ZERO))
            || (physical != 0 && !geometry.contains_block(physical))
        {
            return Err(invalid_data("invalid mapping-page entry"));
        }
    }
    Ok(())
}

/// Encodes a mapping-page snapshot of `entries` into `bytes` and seals it. Fails, leaving
/// `bytes` unsealed, when the header or any entry is invalid (see `validate_entries`).
///
/// Every publication encodes each dirty page, and those pages are mostly out of cache. So this
/// takes the entries by reference instead of a cloned record, and copies them before it
/// validates them, so validation reads them from cache.
pub(crate) fn encode_snapshot(
    header: RecordHeader,
    page_id: u32,
    entries: &MappingEntries,
    geometry: Geometry,
    bytes: &mut [u8; BLOCK_SIZE],
) -> io::Result<()> {
    if header.kind != RecordKind::MappingPage {
        return Err(invalid_data("expected mapping-page record"));
    }
    header.validate(geometry, header.volume_id)?;
    header.encode(bytes);
    bytes[PAGE_ID_OFFSET..PAGE_ID_OFFSET + 4].copy_from_slice(&page_id.to_le_bytes());
    // A plain copy loop, which the compiler vectorizes; validation is a separate pass over the
    // entries the copy just brought into cache.
    for index in 0..ENTRIES_PER_PAGE {
        let address = ADDRESS_OFFSET + index * 4;
        let checksum = PAYLOAD_CHECKSUM_OFFSET + index * PayloadChecksum::BYTES;
        bytes[address..address + 4].copy_from_slice(&entries.physical_addr[index].to_le_bytes());
        bytes[checksum..checksum + PayloadChecksum::BYTES]
            .copy_from_slice(&entries.payload_checksum[index].to_le_bytes());
    }
    validate_entries(entries, geometry, page_id)?;
    seal_metadata_record(bytes);
    Ok(())
}

impl MappingPageRecord {
    fn validate(&self, geometry: Geometry) -> io::Result<()> {
        if self.header.kind != RecordKind::MappingPage {
            return Err(invalid_data("expected mapping-page record"));
        }
        self.header.validate(geometry, self.header.volume_id)?;
        validate_entries(&self.entries, geometry, self.page_id)
    }

    pub(crate) fn encode(
        &self,
        geometry: Geometry,
        bytes: &mut [u8; BLOCK_SIZE],
    ) -> io::Result<()> {
        encode_snapshot(self.header, self.page_id, &self.entries, geometry, bytes)
    }

    /// Validates traversal fields and the page ID without accepting the mapping entries.
    #[cfg(test)]
    pub(crate) fn decode_framing(
        bytes: &[u8],
        geometry: Geometry,
        volume_id: u64,
    ) -> io::Result<(RecordHeader, u32)> {
        let header = super::decode_metadata_framing(bytes, geometry, volume_id)?;
        if header.kind != RecordKind::MappingPage {
            return Err(invalid_data("expected mapping-page framing"));
        }
        let page_id = read_u32(bytes, PAGE_ID_OFFSET);
        geometry.page_entries(page_id)?;
        Ok((header, page_id))
    }

    pub(crate) fn decode(bytes: &[u8], expected: &PageExpectation) -> io::Result<Self> {
        let (header, bytes) = decode_metadata_record(bytes, expected.geometry, expected.volume_id)?;
        if header.kind != RecordKind::MappingPage
            || header.boundary != expected.boundary
            || header.lsn > expected.maximum_lsn
            || read_u32(bytes, PAGE_ID_OFFSET) != expected.page_id
        {
            return Err(invalid_data("mapping-page identity or LSN mismatch"));
        }
        require_zero(&bytes[UNUSED_OFFSET..BODY_END], "mapping page padding")?;
        let mut entries = MappingEntries::zeroed();
        for index in 0..ENTRIES_PER_PAGE {
            entries.physical_addr[index] = read_u32(bytes, ADDRESS_OFFSET + index * 4);
            entries.payload_checksum[index] = PayloadChecksum::read(
                bytes,
                PAYLOAD_CHECKSUM_OFFSET + index * PayloadChecksum::BYTES,
            );
        }
        let record = Self {
            header,
            page_id: expected.page_id,
            entries,
        };
        record.validate(expected.geometry)?;
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format_v5::NO_PREVIOUS_BOUNDARY;

    // 1013 = 2 * 506 + 1: pages 0 and 1 are full, page 2 holds one entry.
    const VOLUME_BLOCKS: u32 = 1013;

    fn fixture() -> (MappingPageRecord, PageExpectation) {
        let geometry = Geometry::new(VOLUME_BLOCKS, 2 + 4 * 256, 256).unwrap();
        let mut entries = MappingEntries::zeroed();
        // Format 5 lets a snapshot point behind or ahead of itself.
        entries.physical_addr[0] = 2;
        entries.payload_checksum[0] = PayloadChecksum(0x0102_0304);
        entries.physical_addr[1] = 2 + 4 * 256 - 1;
        entries.payload_checksum[1] = PayloadChecksum(9);
        // A mapped payload may have checksum zero.
        entries.physical_addr[505] = 3;
        let record = MappingPageRecord {
            header: RecordHeader {
                kind: RecordKind::MappingPage,
                volume_id: 17,
                lsn: 3,
                previous_boundary: NO_PREVIOUS_BOUNDARY,
                boundary: 2 + 256,
            },
            page_id: 1,
            entries,
        };
        let expected = PageExpectation {
            geometry,
            volume_id: 17,
            page_id: 1,
            boundary: 2 + 256,
            maximum_lsn: 3,
        };
        (record, expected)
    }

    #[test]
    fn mapping_snapshot_has_the_format_5_layout() {
        let (record, expected) = fixture();
        let mut bytes = [0xff; BLOCK_SIZE];
        record.encode(expected.geometry, &mut bytes).unwrap();
        assert_eq!(bytes[4], 5);
        assert_eq!(bytes[5], 2);
        assert_eq!(&bytes[32..36], &[1, 0, 0, 0]);
        // physical_addr: [u32; 506] at 36..2060.
        assert_eq!(&bytes[36..40], &[2, 0, 0, 0]);
        assert_eq!(read_u32(&bytes, 40), 2 + 4 * 256 - 1);
        assert!(bytes[44..36 + 505 * 4].iter().all(|byte| *byte == 0));
        assert_eq!(read_u32(&bytes, 36 + 505 * 4), 3);
        // payload_checksum: [u32; 506] at 2060..4084.
        assert_eq!(&bytes[2060..2064], &[4, 3, 2, 1]);
        assert_eq!(read_u32(&bytes, 2064), 9);
        assert!(bytes[2068..4088].iter().all(|byte| *byte == 0));
        assert_eq!(
            read_u32(&bytes, 4088),
            xxhash_rust::xxh3::xxh3_64(&bytes[..36]) as u32
        );
        assert_eq!(
            read_u32(&bytes, 4092),
            xxhash_rust::xxh3::xxh3_64(&bytes[..4092]) as u32
        );
        assert_eq!(
            MappingPageRecord::decode(&bytes, &expected).unwrap(),
            record
        );
        assert_eq!(
            MappingPageRecord::decode_framing(&bytes, expected.geometry, 17).unwrap(),
            (record.header, 1)
        );
    }

    #[test]
    fn rejects_malformed_snapshots() {
        let (record, expected) = fixture();
        let mut original = [0; BLOCK_SIZE];
        record.encode(expected.geometry, &mut original).unwrap();
        for (offset, value) in [
            (5, 1),
            (8, 18),
            (16, 4),
            (24, 1),
            (28, 10),
            (32, 2),
            // Address 1 is a descriptor block; an unmapped entry with a checksum.
            (36, 1),
            (41, 0),
            (2068, 1),
            // Unused bytes and the header checksum.
            (4084, 1),
            (4090, 1),
        ] {
            let mut bytes = original;
            bytes[offset] = value;
            crate::format_v5::test_support::reseal_metadata(&mut bytes, offset);
            assert!(
                MappingPageRecord::decode(&bytes, &expected).is_err(),
                "offset={offset} value={value}"
            );
        }
        // Bit 31 is an ordinary address bit: only the segment area bounds an address.
        let mut beyond = original;
        beyond[36..40].copy_from_slice(&(2 + 4 * 256_u32).to_le_bytes());
        seal_metadata_record(&mut beyond);
        assert!(MappingPageRecord::decode(&beyond, &expected).is_err());
        for length in [0, 35, 4088, 4095] {
            assert!(MappingPageRecord::decode(&original[..length], &expected).is_err());
        }
        original[100] ^= 1;
        assert!(MappingPageRecord::decode(&original, &expected).is_err());
        // Partial last page: only entry 0 may be mapped.
        let (mut record, mut expected) = fixture();
        record.page_id = 2;
        expected.page_id = 2;
        record.entries = MappingEntries::zeroed();
        record.entries.physical_addr[0] = 2;
        record.encode(expected.geometry, &mut original).unwrap();
        assert_eq!(
            MappingPageRecord::decode(&original, &expected).unwrap(),
            record
        );
        record.entries.physical_addr[1] = 2;
        record.entries.payload_checksum[1] = PayloadChecksum(1);
        assert!(record.encode(expected.geometry, &mut original).is_err());
    }

    #[test]
    fn mapping_framing_survives_only_body_damage() {
        let (record, expected) = fixture();
        let mut original = [0; BLOCK_SIZE];
        record.encode(expected.geometry, &mut original).unwrap();
        for offset in 0..BLOCK_SIZE {
            let mut damaged = original;
            damaged[offset] ^= 1;
            let framing = MappingPageRecord::decode_framing(&damaged, expected.geometry, 17);
            if offset < 36 || (4088..4092).contains(&offset) {
                assert!(framing.is_err(), "framing byte {offset}");
            } else {
                assert_eq!(framing.unwrap(), (record.header, 1), "body byte {offset}");
            }
            assert!(MappingPageRecord::decode(&damaged, &expected).is_err());
        }
    }
}
