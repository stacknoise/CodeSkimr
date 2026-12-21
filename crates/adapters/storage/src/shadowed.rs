//! Level 2: the level 1 references that a verified reference answers (ADR 0033).
//!
//! The overlap of two ranges is decided in memory, with the verified ranges of the file sorted by
//! their start, so a file with many references costs a sort and not a comparison of every pair.

use codeskimr_domain::FileId;
use rusqlite::{Connection, params};

use crate::codec::column_int;
use crate::error::StorageResult;
use crate::sql;

/// A position in a file: line and column, compared in this order.
pub(crate) type Place = (i64, i64);

/// The range of a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Range {
    pub(crate) start: Place,
    pub(crate) end: Place,
}

/// The verified ranges of a file, ready to tell whether another range touches one of them.
#[derive(Debug)]
struct Verified {
    /// Sorted by start.
    ranges: Vec<Range>,
    /// `reach[i]` is the furthest end among `ranges[..=i]`.
    reach: Vec<Place>,
}

impl Verified {
    fn new(mut ranges: Vec<Range>) -> Self {
        ranges.sort_by_key(|range| range.start);
        let mut reach: Vec<Place> = Vec::with_capacity(ranges.len());
        for range in &ranges {
            let end = reach.last().map_or(range.end, |last| range.end.max(*last));
            reach.push(end);
        }
        Self { ranges, reach }
    }

    /// Whether `other` overlaps a verified range, the ends included.
    fn touches(&self, other: Range) -> bool {
        let starting_before_end = self
            .ranges
            .partition_point(|range| range.start <= other.end);
        starting_before_end
            .checked_sub(1)
            .and_then(|last| self.reach.get(last))
            .is_some_and(|reach| *reach >= other.start)
    }
}

/// Reads a range from four consecutive columns, beginning at `first`.
pub(crate) fn range_of(row: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<Range> {
    let mut next = first;
    let mut column = || {
        next += 1;
        row.get::<_, i64>(next - 1)
    };
    Ok(Range {
        start: (column()?, column()?),
        end: (column()?, column()?),
    })
}

/// Removes the level 1 references of the files whose range overlaps the range of a verified
/// reference (level 1 may start earlier than the indexer, as with `a::foo()`), because the
/// verified one answers there. A level 1 reference where level 2 found nothing stays.
pub(crate) fn drop_shadowed(conn: &Connection, files: &[FileId]) -> StorageResult<()> {
    for file in files {
        drop_in_file(conn, column_int(file.get())?)?;
    }
    Ok(())
}

fn drop_in_file(conn: &Connection, file: i64) -> StorageResult<()> {
    let verified = conn
        .prepare_cached(sql::VERIFIED_RANGES_OF_FILE)?
        .query_map(params![file], |row| range_of(row, 0))?
        .collect::<Result<Vec<_>, _>>()?;
    if verified.is_empty() {
        return Ok(());
    }
    let verified = Verified::new(verified);
    let unchecked = conn
        .prepare_cached(sql::UNVERIFIED_RANGES_OF_FILE)?
        .query_map(params![file], |row| {
            Ok((row.get::<_, i64>(0)?, range_of(row, 1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut delete = conn.prepare_cached(sql::REFERENCE_DELETE)?;
    for (id, range) in unchecked {
        if verified.touches(range) {
            delete.execute(params![id])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Range, Verified};

    fn range(from: (i64, i64), to: (i64, i64)) -> Range {
        Range {
            start: from,
            end: to,
        }
    }

    #[test]
    fn a_range_touching_a_verified_one_is_found_and_a_far_one_is_not() {
        let verified = Verified::new(vec![range((9, 0), (9, 5)), range((2, 3), (4, 0))]);
        assert!(verified.touches(range((1, 0), (2, 3))), "ends touch");
        assert!(verified.touches(range((3, 0), (3, 1))), "inside");
        assert!(verified.touches(range((4, 0), (5, 0))), "start touches");
        assert!(!verified.touches(range((5, 0), (8, 9))), "between two");
        assert!(!verified.touches(range((0, 0), (2, 2))), "before all");
        assert!(!verified.touches(range((9, 6), (10, 0))), "after all");
        assert!(!Verified::new(Vec::new()).touches(range((0, 0), (1, 0))));
    }
}
