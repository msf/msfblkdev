# ADR-12 Format 5: 32-bit checksums, denser records and 16 TiB volumes

Date: 2026-11-29.
Author: Miguel Filipe. Authored by LLM from decisions agreed with the author on 2026-11-29; not yet reviewed.
Status: implemented in v3.0 (2026-11-29). The aged-workload matrix against v2.8 is open.
Updates: [ADR-01](ADR-01-LOG-STRUCTURED-BLOCK-DEVICE.md) (volume limit),
[ADR-07](ADR-07-PAGED-MAPPING-AND-CACHE.md) (mapping page layout),
[ADR-08](ADR-08-SEGMENTED-LOG-AND-SPACE-RECLAMATION.md) (encoding reference),
[ADR-09](ADR-09-RELOCATION-COMPRESSION.md) (address bit 31 is no longer reserved).

## Context

In format 4 every checksum is a 64-bit XXH3. The payload checksums take 8 of the 12 bytes of each
mapping entry and each data-footer entry. So a mapping page holds 336 LBAs, and a data record holds
at most 338 payloads.

A checkpoint writes every dirty mapping page. Under random writes almost every page is dirty, so
the number of mapping pages sets the metadata cost of a checkpoint. The mapping cache holds whole
pages, so the bytes per entry also set how many LBAs a cache of a given size covers.

The format-4 records also carry padding that format 3 needed and format 4 doesn't:

- 4 bytes at 36..40 that kept the `u64` checksum arrays 8-byte aligned;
- 8 zero bytes at 4080..4088 that were left when the header checksum took half of a 16-byte reserved area;
- a level byte in index pages and a head byte in segment links that push their bodies past byte 36.

Format 4 also limits volumes to 8 TiB. LBAs and physical addresses are `u32`, but ADR-01 requires
the LBA high bit to be zero, and ADR-08 reserves bit 31 of a mapping address. That bit was kept
free for a future growth to 16 TiB. ADR-09 planned to use it for compression too, but a record
kind can mark compressed data instead.

## Decision

Format 5 makes these changes:

- every checksum field shrinks from 8 to 4 bytes: payload, header, block and descriptor checksums;
- the metadata trailer shrinks from 24 to 8 bytes, and every padding that no longer has a reason goes away;
- the data footer holds 507 payloads instead of 338, and the mapping page holds 506 entries instead of 336;
- the index level and the segment-link head move into the record kind;
- `LbaDiscard` loses its range count;
- LBAs and physical addresses use all 32 bits, so a volume can hold up to 2^32 − 1 blocks (16 TiB − 4 KiB);
- the formatter can choose 64 MiB segments for a backing larger than 2 TiB;
- the in-memory structures that hold these values use struct-of-arrays layouts sized at open.

Format 5 doesn't read format 4, and there is no migration. A format-5 reader rejects any other
version byte before recovery writes anything. `msfblkctl` reads format 5 only.

All integers are little-endian. Codecs encode each field explicitly; no in-memory struct is cast to
bytes. Every byte that a layout below marks unused must be zero, and the block checksum covers it.

### Which checksums change?

Each 32-bit checksum is the low 32 bits of the XXH3-64 value of the same input. This keeps the
inputs and the cost of format 4 and adds no dependency. We can change the function later (for
example to CRC32C) without changing a layout.

| Checksum | Stored in | Covers | Format 4 | Format 5 |
|---|---|---|---|---|
| payload | data footer, mapping page | XXH3 seeded with `volume_id` over `LE(lba: u32) ‖ LE(physical_block: u32) ‖ payload[4096]` | `u64` | `u32` |
| header | metadata trailer | bytes 0..40 (format 4), 0..36 (format 5) | `u64` at 4072 | `u32` at 4088 |
| block | data footer, metadata trailer | the block, with the checksum field zeroed (format 4); bytes 0..4092 (format 5) | `u64` at 4088 | `u32` at 4092 |
| descriptor | checkpoint descriptor | as the block checksum | `u64` at 4088 | `u32` at 4092 |

### What does the record header hold?

The 32-byte header is the same in both formats, except for the version byte and the kind values.

| Bytes | Field | Format 4 | Format 5 |
|---|---|---|---|
| 0..4 | magic `"VBLF"` | | |
| 4 | version | 4 | 5 |
| 5 | kind | see the next table | see the next table |
| 6..8 | zero | | |
| 8..16 | `volume_id: u64` | | |
| 16..24 | `lsn: u64` | | |
| 24..28 | `previous_boundary: u32` | | |
| 28..32 | `boundary: u32` | | |

We keep the 2 zero bytes at 6..8. Removing them would move every field of every record and would
not add an entry to any record.

| Kind | Format 4 | Format 5 |
|---|---|---|
| 1 | `Data` | `Data` |
| 2 | `MappingPage` | `MappingPage` |
| 3 | `SegmentTablePage` | `SegmentTablePage` |
| 4 | `SegmentLink` | `UserSegmentLink` |
| 5 | `BackingGrowth` | `BackingGrowth` |
| 6 | reserved for compression (ADR-09) | reserved for compression (ADR-09) |
| 7 | `LbaDiscard` | `LbaDiscard` |
| 8 | `MappingIndexPage` | `MappingDirectIndexPage` |
| 9 | | `MappingIndirectIndexPage` |
| 10 | | `RelocationSegmentLink` |

Readers reject kind 0, kind 6 and kinds 11..255.

### What does a metadata trailer hold?

Every one-block metadata record ends with the same trailer.

| Format 4 | | Format 5 | |
|---|---|---|---|
| 4072..4080 | header checksum `u64` over 0..40 | 4088..4092 | header checksum `u32` over 0..36 |
| 4080..4088 | zero | | |
| 4088..4096 | block checksum `u64` | 4092..4096 | block checksum `u32` over 0..4092 |

The body of a metadata record is bytes 32..4088 in format 5 (format 4: 32..4072).

Bytes 0..36 are the framing of a metadata record: the header and one `u32` that identifies the
record within its kind. Recovery may traverse a record whose framing is valid but whose body is
damaged, as ADR-07 requires for the fallback to the older checkpoint. Splitting the index level and
the link head into kinds keeps every traversal field inside 0..36.

### Data footer (kind 1)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 0..32 | header | 0..32 | header |
| 32..1384 | `lba_ids: [u32; 338]` | 32..2060 | `lba_ids: [u32; 507]` |
| 1384..4088 | `payload_checksums: [u64; 338]` | 2060..4088 | `payload_checksums: [u32; 507]` |
| | | 4088..4092 | unused |
| 4088..4096 | block checksum `u64` | 4092..4096 | block checksum `u32` |

A data record holds 1 to 507 payloads, then its footer, so it spans at most 508 blocks (format 4:
339). The rules of ADR-08 don't change: LBAs are unique and in range, entries past the payload
count are zero, and payload `i` is at `previous_boundary + 1 + i` within the segment.

### MappingPage (kind 2)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 0..32 | header | 0..32 | header |
| 32..36 | `page_id: u32` | 32..36 | `page_id: u32` |
| 36..40 | zero | | |
| 40..1384 | `physical_addr: [u32; 336]` | 36..2060 | `physical_addr: [u32; 506]` |
| 1384..4072 | `payload_checksum: [u64; 336]` | 2060..4084 | `payload_checksum: [u32; 506]` |
| | | 4084..4088 | unused |
| 4072..4096 | trailer | 4088..4096 | trailer |

Mapping page `p` covers LBAs `506 × p` to `506 × p + 505`. Address 0 means unmapped and requires
checksum 0. Entries past the last LBA of the volume are zero. A nonzero address must name a block
inside a whole segment. Bit 31 has no special meaning.

A mapped payload can have checksum 0. Nothing uses a zero checksum as a marker.

### SegmentTablePage (kind 3)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 32..36 | `page_id: u32` | 32..36 | `page_id: u32` |
| 36..40 | zero | | |
| 40..3624 | `segment_seal_lsn: [u64; 448]` | 36..3636 | `segment_seal_lsn: [u64; 450]` |
| 3624..4072 | `segment_flags: [u8; 448]` | 3636..4086 | `segment_flags: [u8; 450]` |
| | | 4086..4088 | unused |
| 4072..4096 | trailer | 4088..4096 | trailer |

Page `p` covers segments `450 × p` to `450 × p + 449`. The flags encoding of ADR-08 doesn't change.

### UserSegmentLink and RelocationSegmentLink (kinds 4 and 10)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 32..36 | `next_segment: u32` | 32..36 | `next_segment: u32` |
| 36 | `head_id: u8` | | the kind names the head |
| 37..4072 | zero | 36..4088 | unused |
| 4072..4096 | trailer | 4088..4096 | trailer |

The kind of a link must match the head whose chain contains it.

### BackingGrowth (kind 5)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 32..40 | `previous_backing_blocks: u64` | 32..40 | `previous_backing_blocks: u64` |
| 40..48 | `new_backing_blocks: u64` | 40..48 | `new_backing_blocks: u64` |
| 48..4072 | zero | 48..4088 | unused |
| 4072..4096 | trailer | 4088..4096 | trailer |

The header checksum covers the low half of `previous_backing_blocks`. The block checksum covers
the record. Recovery never needs the framing of this record without its body.

### LbaDiscard (kind 7)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 32..36 | `range_count: u32` | | |
| 36..40 | zero | | |
| 40..2056 | `start_lbas: [u32; 504]` | 32..2060 | `start_lbas: [u32; 507]` |
| 2056..4072 | `block_counts: [u32; 504]` | 2060..4088 | `block_counts: [u32; 507]` |
| 4072..4096 | trailer | 4088..4096 | trailer |

The ranges in use are the leading entries with a nonzero block count. A record holds at least one
range. After the first zero block count, every start and count must be zero. A range must satisfy
`start <= volume_blocks` and `count <= volume_blocks - start`.

### MappingDirectIndexPage and MappingIndirectIndexPage (kinds 8 and 9)

| Format 4 | | Format 5 | |
|---|---|---|---|
| 32..36 | `page_id: u32` | 32..36 | `page_id: u32` |
| 36 | `level: u8` | | the kind names the level |
| 37..40 | zero | | |
| 40..4072 | `child_blocks: [u32; 1008]` | 36..4088 | `child_blocks: [u32; 1013]` |
| 4072..4096 | trailer | 4088..4096 | trailer |

A direct page `p` covers mapping pages `1013 × p` to `1013 × p + 1012`. Direct pages 0..64 hang
from the descriptor. Direct page `64 + 1013 × q + i` is child `i` of indirect page `q`. A child
block of zero means "nothing below".

### Checkpoint descriptor

The two descriptors stay at backing blocks 0 (green) and 1 (blue). Startup selects the valid one
with the higher `checkpoint_lsn`, as in ADR-08.

| Format 4 | | Format 5 | |
|---|---|---|---|
| 0..4 | magic `"VBLC"` | 0..4 | magic `"VBLC"` |
| 4 | version 4 | 4 | version 5 |
| 5 | `slot: u8` | 5 | `slot: u8` |
| 6..8 | zero | 6..8 | zero |
| 8..16 | `volume_id: u64` | 8..16 | `volume_id: u64` |
| 16..20 | `logical_block_size: u32` | 16..20 | `logical_block_size: u32` |
| 20..24 | `volume_blocks: u32` | 20..24 | `volume_blocks: u32` |
| 24..32 | `backing_blocks: u64` | 24..32 | `backing_blocks: u64` |
| 32..40 | `checkpoint_lsn: u64` | 32..40 | `checkpoint_lsn: u64` |
| 40..48 | zero | | |
| 48..52 | `blocks_per_segment: u32` | 40..44 | `blocks_per_segment: u32` |
| 52..56 | `user_last_record_boundary: u32` | 44..48 | `user_last_record_boundary: u32` |
| 56..60 | `relocation_last_record_boundary: u32` | 48..52 | `relocation_last_record_boundary: u32` |
| 60..316 | `mapping_index_direct_pages: [u32; 64]` | 52..308 | `mapping_index_direct_pages: [u32; 64]` |
| 316..348 | `mapping_index_indirect_pages: [u32; 8]` | 308..344 | `mapping_index_indirect_pages: [u32; 9]` |
| 348..352 | `segment_table_page_count: u32` | 344..348 | `segment_table_page_count: u32` |
| 352..4072 | `segment_table_pages: [u32; 930]` | 348..4092 | `segment_table_pages: [u32; 936]` |
| 4072..4088 | zero | | |
| 4088..4096 | descriptor checksum `u64` | 4092..4096 | descriptor checksum `u32` |

### What are the limits?

| Limit | Format 4 | Format 5 | Set by |
|---|---|---|---|
| Volume | 2^31 blocks (8 TiB) | 2^32 − 1 blocks (16 TiB − 4 KiB) | `volume_blocks: u32` |
| Payload storage in the backing | first 2^31 blocks | 2^32 blocks | `u32` physical address |
| Mapping pages the index can address | (64 + 8 × 1008) × 1008 = 8,193,024 | (64 + 9 × 1013) × 1013 = 9,300,353 | descriptor pointers, index fan-out |
| Mapping pages the largest volume needs | 6,391,321 | 8,488,078 | volume ÷ entries per page |
| Segments | 930 × 448 = 416,640 | 936 × 450 = 421,200 | descriptor table pointers |
| Backing with 32 MiB segments | 12.7 TiB | 12.9 TiB | segments |
| Backing with 64 MiB segments | | 16 TiB | `u32` physical address |
| Segment sizes the formatter tries | 32, 16, 8 MiB | 64 (backing > 2 TiB), 32, 16, 8 MiB | formatter |

A volume of exactly 16 TiB would need a `u64` block count. We accept the loss of one block.

The code must stay correct for every LBA, count and physical block up to 2^32 − 1. Every `u32`
expression that can reach 2^32, such as `start + count` or `(page + 1) × entries`, must use `u64`
or checked arithmetic. Compile-time assertions check that the index covers `MAX_VOLUME_BLOCKS` and
that every layout fills its block exactly as the tables above state.

## In-memory structures

These structures are not part of the format. We list the ones that hold format-5 values or that
the record sizes change. Each array keeps a fixed size that open computes from the geometry and the
heap budget. Writes, reads, checkpoints and cleaning allocate nothing new.

### Payload checksum type

LBAs, physical addresses and payload checksums are all `u32` in format 5. A wrapper type keeps the
compiler from accepting one in place of another:

```rust
/// The low 32 bits of XXH3-64(seed = volume_id, LE(lba) ‖ LE(physical_block) ‖ payload).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PayloadChecksum(u32);
```

### Mapping cache: struct of arrays

Format 4 keeps an array of slots. Each slot holds the entries of one page, its page ID and two
flags. Format 5 keeps one array per field. The entries of one page stay together, because a
lookup and a snapshot read the two arrays of the same page:

```rust
pub(super) struct MappingEntries {
    pub(super) physical_addr: [u32; ENTRIES_PER_PAGE],                // 2024 B
    pub(super) payload_checksum: [PayloadChecksum; ENTRIES_PER_PAGE], // 2024 B
}

pub(super) struct MappingCache {
    entries: Box<[MappingEntries]>, // capacity × 4048 B
    page_ids: Box<[u32]>,           // capacity × 4 B
    dirty: SlotFlags,               // one bit per slot
    prefetched: SlotFlags,          // one bit per slot
    // lookup, CLOCK reference bits and dirty_order are unchanged
}
```

| | Format 4 slot | Format 5 slot |
|---|---|---|
| Entries | 4032 B | 4048 B |
| Page ID and flags | 6 B, then 2 B of padding | 4 B, plus 2 bits in bitmaps |
| Total | 4040 B | 4052.25 B |
| Bytes per LBA | 12.02 | 8.01 |

Eviction and the dirty-page walk read the bitmaps and the page IDs, not the 4 KiB entries. The
cache size calculation counts 4052 bytes per slot, and the flag bitmaps with the CLOCK bits.

### Data record

```rust
pub(crate) struct DataRecord {
    pub(crate) header: RecordHeader,
    pub(crate) lba_ids: [u32; MAXIMUM_PAYLOAD_BLOCKS],                   // 507
    pub(crate) checksums: [PayloadChecksum; MAXIMUM_PAYLOAD_BLOCKS],     // 507
}
```

The size stays 4088 bytes. The write path keeps four records in flight, each with 508 `iovec`
entries (format 4: 339).

On a block device, the engine cuts each write into requests within the queue limits, and all
requests of one record must fit one 64-entry ring. A 508-block record needs up to 66 requests of
16 blocks, so the smallest request the engine cuts grows from 16 to 32 blocks (128 KiB). A device
with a smaller request limit gets 128 KiB requests, which the kernel splits.

### Cleaner window

The cleaner reads one window per proposal buffer. A window is one maximal record, so it grows from
339 to 508 blocks (1.3 MiB to 2.0 MiB). Each proposal entry names one record found in the window.
Format 5 stores the entries as three arrays and drops two fields:

- `checksum`: the writer never reads it, because it computes a new checksum for the destination block;
- `slot`: it always equals `source_block - window_start`.

```rust
entry_kind: Box<[EntryKind]>,    // u8: Payload, Snapshot, Direct, Indirect, Table
entry_id: Box<[u32]>,            // LBA, mapping page ID or metadata page ID
entry_source_block: Box<[u32]>,
```

| | Format 4 | Format 5 |
|---|---|---|
| Window | 339 blocks | 508 blocks |
| Entry | 24 B (enum) | 9 B (three arrays) |
| One proposal buffer | 1,398,084 B | 2,087,436 B |
| Default cleaner share with a 4 MiB write buffer | 4 MiB, 2 buffers | 6.3 MB, 3 buffers |

The default cleaner share is the write buffer's size, but at least three window buffers. With
two 508-block buffers the writer waited for the cleaner's next read much more often: a near-full
write benchmark (1 GiB logical on 1300 MiB raw, 2M random writes, 4 MiB buffer, 2026-11-29) ran
14% longer than v2.8. A third buffer removed the difference. The default heap therefore grows by
about 2.1 MB.

### Other structures

| Structure | Format 4 | Format 5 |
|---|---|---|
| `MappingIndexPage` children | `[u32; 1008]` | `[u32; 1013]` |
| `SegmentTablePage` | 448 segments | 450 segments |
| `LbaDiscard` | count and `2 × [u32; 504]` | count (in memory only) and `2 × [u32; 507]` |
| Resident mapping index, largest volume | 6,391,321 pointers | 8,488,078 pointers (32 MiB) |
| `Segments.live_bits` | one bit per backing block | the same; 512 MiB at a 16 TiB backing |

## Consequences

The mapping cache covers 1.5 times more LBAs per byte. A volume has 1.5 times fewer mapping pages,
so a checkpoint that writes every dirty page writes fewer pages. A data record carries 1.5 times
more payloads per footer. These are expectations; the measurements against v2.8 will confirm or
reject them.

A damaged block now passes a 32-bit checksum with probability 2^-32 per check, instead of 2^-64.
We accept this for each checksum:

- payload: a read, the cleaner and `msfblkctl check` can accept damaged payload bytes. Replay
  doesn't read payloads, so a payload that a crash lost behind a durable footer is detected only by
  these later checks. If the cleaner accepts such a block, it relocates it with a new checksum, and
  no later check can find the damage;
- block: recovery can accept a damaged footer or metadata record;
- header: recovery can traverse a metadata record with damaged framing;
- descriptor: startup can select a damaged root.

The identity checks don't change. Magic, version, the 64-bit `volume_id`, LSN order and the
boundary position still decide whether a block belongs to the current chain. The checksums only
detect damaged bytes. Btrfs uses 32-bit CRC32C for data blocks by default, so 32 bits is an
accepted strength for block checksums. CRC32C also detects every 1-bit and 2-bit error and every
burst of up to 32 bits. A truncated XXH3 detects them only with probability 1 − 2^-32.

A crash can still leave a durable footer whose payloads were lost. Format 5 doesn't change how
replay treats such a record.

## Open questions

- When are 64 MiB segments better than 32 MiB segments? The 2 TiB threshold is a starting value,
  not a measured result.
- Should replay verify payload checksums? It would read every replayed payload, which is 64 MiB to
  1 GiB per recovery, and it needs a rule for a record that fails.
- Should the 32-bit checksums switch to CRC32C? The layouts don't depend on the function.
- `tools/adr05-fault-lab/checker/check.py` decodes the format independently of the engine. It is
  ported to format 5, because `msfblkctl check` doesn't cover all its checks: it doesn't check
  that a newer root keeps every segment the older root needs, doesn't walk the older root, and
  doesn't build the mapping after replay. Replacing `check.py` needs those checks in
  `msfblkctl check` first.
