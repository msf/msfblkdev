//! Format-time fit estimate. This is an admission calculation, not a measured endurance result.
use super::{Geometry, heads::Reserve, reservation::Reservation, volume};
use crate::{
    BLOCK_SIZE, MAX_BACKING_BLOCKS, MAX_VOLUME_BLOCKS, MAXIMUM_PAYLOAD_BLOCKS, invalid_input,
};
use std::io;

/// Default ublk write buffer. Format planning leaves room for this or a smaller buffer.
pub const DEFAULT_FORMAT_WRITE_BUFFER_BYTES: u64 = 4 * 1024 * 1024;

/// Selected segment size and whole percent of advertised logical bytes expected to fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatPlan {
    pub segment_bytes: u64,
    /// Whole segments in the raw capacity, after the two descriptors.
    pub segment_count: u32,
    /// Free segments that writes never use, kept for cleaning and checkpoints, with the
    /// daemon's default serve options. Other heap or cache options change it.
    pub reserve_segments: u32,
    pub expected_max_logical_fill: u8,
}

/// Backings larger than this also try 64 MiB segments (ADR-12). 32 MiB segments address at most
/// about 12.9 TiB of backing. When 32 and 64 MiB segments differ in cleaning cost is an open
/// question; below this size the formatter keeps the sizes that the tests exercise.
const LARGE_SEGMENT_MINIMUM_RAW_BYTES: u64 = 2 << 40;
const LARGE_SEGMENT_BYTES: u64 = 64 << 20;
const _: () = assert!(
    super::FIRST_SEGMENT_BLOCK as u64
        + super::geometry::MAX_SEGMENTS * (LARGE_SEGMENT_BYTES / BLOCK_SIZE as u64)
        >= MAX_BACKING_BLOCKS,
    "64 MiB segments address the largest backing"
);

/// Selects the largest supported segment size that meets a 1..=100 percent logical fill target.
/// `raw_bytes` is declared capacity, not free space on the host filesystem. No backing is opened.
pub fn plan_format(
    logical_bytes: u64,
    raw_bytes: u64,
    min_logical_fill: u8,
) -> io::Result<FormatPlan> {
    let logical = logical_bytes / BLOCK_SIZE as u64;
    let raw = raw_bytes / BLOCK_SIZE as u64;
    if logical == 0
        || logical > MAX_VOLUME_BLOCKS
        || !logical_bytes.is_multiple_of(BLOCK_SIZE as u64)
    {
        return Err(invalid_input("invalid logical size"));
    }
    if raw == 0 || raw > MAX_BACKING_BLOCKS || !raw_bytes.is_multiple_of(BLOCK_SIZE as u64) {
        return Err(invalid_input("invalid raw capacity"));
    }
    if !(1..=100).contains(&min_logical_fill) {
        return Err(invalid_input(
            "minimum logical fill must be within 1..=100 percent",
        ));
    }
    let mut best = 0;
    let large = raw_bytes > LARGE_SEGMENT_MINIMUM_RAW_BYTES;
    let sizes = [LARGE_SEGMENT_BYTES, 32 << 20, 16 << 20, 8 << 20];
    for segment_bytes in sizes.into_iter().skip(usize::from(!large)) {
        let blocks = (segment_bytes / BLOCK_SIZE as u64) as u32;
        let volume_blocks = u32::try_from(logical).expect("validated against MAX_VOLUME_BLOCKS");
        let Ok(geometry) = Geometry::new(volume_blocks, raw, blocks) else {
            continue;
        };
        let expected_max_logical_fill = expected_fill(geometry)?;
        if expected_max_logical_fill >= min_logical_fill {
            return Ok(FormatPlan {
                segment_bytes,
                segment_count: geometry.segment_count,
                reserve_segments: volume::default_reserve_segments(geometry)?,
                expected_max_logical_fill,
            });
        }
        best = best.max(expected_max_logical_fill);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "no supported segment size meets {min_logical_fill}% logical fill for {:.1} MiB logical and {:.1} MiB raw (best estimate {best}%)",
            logical_bytes as f64 / (1 << 20) as f64,
            raw_bytes as f64 / (1 << 20) as f64
        ),
    ))
}

fn expected_fill(g: Geometry) -> io::Result<u8> {
    // No cache can hold more dirty mapping pages than exist, for either default buffer size.
    let pages = u64::from(g.page_count);
    let reserve = Reserve::compute(g, pages);
    let usable_segments = g.segment_count.saturating_sub(2 + reserve.segments);
    let writable = u64::from(g.blocks_per_segment - 1);
    let usable = u64::from(usable_segments) * writable;
    let index_and_table = u64::from(g.direct_pages + g.indirect_pages + g.table_pages);
    let metadata = pages + index_and_table;
    let buffer = (DEFAULT_FORMAT_WRITE_BUFFER_BYTES / BLOCK_SIZE as u64)
        .min(u64::from(g.volume_blocks)) as usize;
    let admission = Reservation::for_counts(
        buffer,
        buffer.min(g.page_count as usize),
        g.page_count as usize,
    )?;
    // One pending checkpoint publication (volume::maintenance_debt) plus a full buffer release.
    let debt = metadata + 2;
    let available = usable.saturating_sub(metadata + admission.demanded_blocks(g) + debt);
    if available == 0 || !volume::format_heap_fits(g)? {
        return Ok(0);
    }
    // Each segment crossing can require another packed footer. Deduct one per usable segment,
    // then invert live + ceil(live / MAXIMUM_PAYLOAD_BLOCKS) <= remaining exactly.
    let remaining = available.saturating_sub(u64::from(usable_segments));
    let slots = MAXIMUM_PAYLOAD_BLOCKS as u64;
    let live = (remaining * slots / (slots + 1)).min(u64::from(g.volume_blocks));
    Ok((live * 100 / u64::from(g.volume_blocks)) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    const MIB: u64 = 1 << 20;
    const HEADER: u64 = 2 * BLOCK_SIZE as u64;

    #[test]
    fn format_plan_selects_largest_qualifying_size() {
        let logical = 128 * MIB;
        for (raw_mib, expected_mib) in [(192, 8), (320, 16), (512, 32)] {
            let plan = plan_format(logical, raw_mib * MIB + HEADER, 100).unwrap();
            assert_eq!(plan.segment_bytes, expected_mib * MIB);
            assert_eq!(plan.expected_max_logical_fill, 100);
        }
        // The same backing has room for only partial logical fill at the larger size.
        let raw = 320 * MIB + HEADER;
        let partial = plan_format(logical, raw, 75).unwrap();
        assert_eq!(partial.segment_bytes, 32 * MIB);
        assert!((75..100).contains(&partial.expected_max_logical_fill));
        assert_eq!(
            plan_format(logical, raw, partial.expected_max_logical_fill).unwrap(),
            partial
        );
        assert_eq!(
            plan_format(logical, raw, partial.expected_max_logical_fill + 1)
                .unwrap()
                .segment_bytes,
            16 * MIB
        );
    }

    #[test]
    fn format_plan_rejects_invalid_sizes_targets_and_insufficient_capacity() {
        for args in [
            (0, MIB, 100),
            (1, MIB, 100),
            (MIB, 0, 100),
            (MIB, MIB + 1, 100),
            ((MAX_VOLUME_BLOCKS + 1) * BLOCK_SIZE as u64, MIB, 1),
            (MIB, (MAX_BACKING_BLOCKS + 1) * BLOCK_SIZE as u64, 1),
            (MIB, 512 * MIB, 0),
            (MIB, 512 * MIB, 101),
            (128 * MIB, 128 * MIB, 100),
        ] {
            assert_eq!(
                plan_format(args.0, args.1, args.2).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
        // Eight-MiB candidates need a seventh segment above the reserve for one live block.
        assert!(
            plan_format(
                BLOCK_SIZE as u64,
                56 * MIB + HEADER - BLOCK_SIZE as u64,
                100
            )
            .is_err()
        );
        assert_eq!(
            plan_format(BLOCK_SIZE as u64, 56 * MIB + HEADER, 100)
                .unwrap()
                .segment_bytes,
            8 * MIB
        );
    }

    #[test]
    fn format_plan_caps_fill_at_the_logical_size_and_respects_table_reach() {
        assert_eq!(
            plan_format(4 << 30, 6 << 30, 100).unwrap(),
            FormatPlan {
                segment_bytes: 32 * MIB,
                segment_count: 191,
                reserve_segments: 4,
                expected_max_logical_fill: 100
            }
        );
        // Above 2 TiB of backing the formatter tries 64 MiB segments first.
        assert_eq!(
            plan_format(1 << 40, 2 << 40, 100).unwrap().segment_bytes,
            32 * MIB
        );
        assert_eq!(
            plan_format(4 << 40, 6 << 40, 100).unwrap().segment_bytes,
            64 * MIB
        );
        // Only 64 MiB segments address the largest backing.
        let largest = plan_format(
            MAX_VOLUME_BLOCKS * BLOCK_SIZE as u64,
            MAX_BACKING_BLOCKS * BLOCK_SIZE as u64,
            1,
        )
        .unwrap();
        assert_eq!(largest.segment_bytes, 64 * MIB);
        // The table can address 12 TiB at 32 MiB, but the tiny logical volume's default heap
        // cannot hold the segment state and the daemon working set. Extra raw bytes do not help.
        assert!(plan_format(128 * MIB, 12 << 40, 100).is_err());
        // A backing past the largest one is rejected.
        assert!(plan_format(4 << 40, (16 << 40) + BLOCK_SIZE as u64, 1).is_err());
    }
}
