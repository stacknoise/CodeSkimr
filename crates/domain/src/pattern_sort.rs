//! The sort of the places of patterns (ADR 0205): the places are sorted by a column before the
//! answer is cut at the limit, so a sort shows the top of all places and not of the first ones.

use crate::consts::{
    PLACE_COLUMN_CERTAINTY, PLACE_COLUMN_PATTERN, PLACE_COLUMN_ROLE, SORT_COLUMN_PATH,
    SORT_COLUMN_SYMBOL,
};
use crate::pattern_find::{PatternPlace, PatternsFound, TypeFacts, all_places, cut_at_limit};
use crate::pattern_rule::PatternRule;
use crate::text_order::{TextKey, text_key};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The columns of the places of patterns that can be sorted on the server.
    PlaceColumn {
        /// The pattern, in the order of its name as the caller reads it.
        Pattern => PLACE_COLUMN_PATTERN,
        /// The qualified name of the symbol.
        Symbol => SORT_COLUMN_SYMBOL,
        /// The file.
        Path => SORT_COLUMN_PATH,
        /// The part the symbol plays.
        Role => PLACE_COLUMN_ROLE,
        /// How sure the place is.
        Certainty => PLACE_COLUMN_CERTAINTY,
    }
);

/// How the places are sorted: by this column, from the smallest or the largest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceSort {
    /// The column to sort by.
    pub column: PlaceColumn,
    /// Last text first.
    pub descending: bool,
    /// The ids of the patterns in the order of their names as the caller reads them; a pattern
    /// that is not named comes after those that are, by its id.
    pub patterns: Vec<String>,
}

impl PlaceSort {
    /// What a place holds in the column: a rank (only for the pattern) and a text that is
    /// compared like the browser does.
    fn key(&self, place: &PatternPlace) -> (usize, TextKey) {
        match self.column {
            PlaceColumn::Pattern => (
                self.patterns
                    .iter()
                    .position(|id| id == place.pattern)
                    .unwrap_or(self.patterns.len()),
                text_key(place.pattern),
            ),
            PlaceColumn::Symbol => (0, text_key(&place.qualified_name)),
            PlaceColumn::Path => (0, text_key(&place.path)),
            PlaceColumn::Role => (0, text_key(place.role.label())),
            PlaceColumn::Certainty => (0, text_key(place.certainty.label())),
        }
    }

    /// Sorts the places; places that are equal in the column keep the order they have.
    pub fn sort(&self, places: &mut [PatternPlace]) {
        places.sort_by(|a, b| {
            let order = self.key(a).cmp(&self.key(b));
            if self.descending {
                order.reverse()
            } else {
                order
            }
        });
    }
}

/// Like `find_patterns`, but the places are sorted by `sort` before the cut at the limit
/// (ADR 0205); places that are equal in the column stay in the order of pattern and name.
#[must_use]
pub fn find_patterns_sorted(
    rules: &[PatternRule],
    types: &[TypeFacts],
    sort: Option<&PlaceSort>,
) -> PatternsFound {
    let mut places = all_places(rules, types);
    if let Some(sort) = sort {
        sort.sort(&mut places);
    }
    cut_at_limit(places)
}
