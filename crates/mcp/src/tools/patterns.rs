//! `find_patterns` (ADR 0152).

use codeskimr_application::access;
use codeskimr_application::patterns::{PatternsOut, PlaceOut, find_in_project_sorted};
use codeskimr_domain::{PATTERN_RULES, PatternCertainty, PlaceColumn, PlaceSort, Principal};
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, optional_label, to_json};
use crate::args::PatternsArgs;
use crate::consts::{ARG_CERTAINTY, ARG_PATTERN, ARG_SORT, READ_TOOL_PERMISSION};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// The places that match the filter, before the cut by `limit`.
    total: usize,
    /// The `offset` of the next page of `places`; nothing if the last place is listed.
    next_offset: Option<usize>,
    places: Vec<PlaceOut>,
    /// Whether the search itself was cut at its limit of places, and how many it left out.
    truncated: bool,
    left_out: u64,
    /// The languages of the project that the rules do not judge.
    not_judged: Vec<String>,
    notice: Option<CodeReport>,
}

/// The id of a pattern that has a rule, or the error for an unknown one.
fn known_pattern(asked: Option<&str>) -> Result<Option<&str>, McpError> {
    match asked {
        Some(id) if !PATTERN_RULES.iter().any(|rule| rule.id == id) => {
            Err(McpError::ArgumentsInvalid(ARG_PATTERN.to_owned()))
        }
        other => Ok(other),
    }
}

/// The certainty that was asked for, or the error for an unknown one.
fn known_certainty(asked: Option<&str>) -> Result<Option<PatternCertainty>, McpError> {
    asked
        .map(|label| {
            label
                .parse()
                .map_err(|_| McpError::ArgumentsInvalid(ARG_CERTAINTY.to_owned()))
        })
        .transpose()
}

/// The sort that was asked for, or the error for an unknown column.
fn sort_of(args: &PatternsArgs) -> Result<Option<PlaceSort>, McpError> {
    Ok(
        optional_label::<PlaceColumn>(args.sort.as_deref(), ARG_SORT)?.map(|column| PlaceSort {
            column,
            descending: args.descending.unwrap_or(false),
            patterns: Vec::new(),
        }),
    )
}

fn filtered(
    found: PatternsOut,
    pattern: Option<&str>,
    certainty: Option<PatternCertainty>,
) -> PatternsOut {
    let places = found
        .places
        .into_iter()
        .filter(|place| pattern.is_none_or(|id| place.pattern == id))
        .filter(|place| certainty.is_none_or(|sure| place.certainty == sure.label()))
        .collect();
    PatternsOut { places, ..found }
}

impl Tools {
    /// Lists the design patterns that the structure of the newest scan shows: pattern, symbol, role,
    /// certainty and path. A place is `certain` when the structure and a name hint agree and
    /// `probable` when only the structure matches; only direct relations count, so the answer is an
    /// approximation and no quality mark.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, `MCP-101`
    /// for an unknown pattern, certainty or sort column, or the code of a failing port.
    pub fn find_patterns(
        &self,
        principal: &Principal,
        args: &PatternsArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let pattern = known_pattern(args.pattern.as_deref())?;
        let certainty = known_certainty(args.certainty.as_deref())?;
        let sort = sort_of(args)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let found = find_in_project_sorted(
            (self.projects.as_ref(), self.pattern_languages.as_ref()),
            scope.project.id.get(),
            sort.as_ref(),
        )?;
        let found = filtered(found, pattern, certainty);
        let total = found.places.len();
        let next_offset = window.next_offset(total);
        to_json(&Answer {
            snapshot: scope.info.clone(),
            total,
            next_offset,
            places: found
                .places
                .into_iter()
                .skip(window.offset)
                .take(window.limit)
                .collect(),
            truncated: found.truncated,
            left_out: found.left_out,
            not_judged: found.not_judged,
            notice: window.notice(next_offset, Some(total)),
        })
    }
}
