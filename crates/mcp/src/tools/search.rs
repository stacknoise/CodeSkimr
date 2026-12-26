//! `search_symbols`.

use std::str::FromStr;

use codeskimr_application::access;
use codeskimr_application::ports::SearchHit;
use codeskimr_domain::{Principal, SymbolKind};
use serde::Serialize;
use serde_json::Value;

use super::{PageWindow, Scope, SnapshotInfo, Tools, to_json};
use crate::args::SearchArgs;
use crate::consts::{
    ARG_KIND, ARG_QUERY, FIT_CONTAINS, FIT_EXACT, FIT_FUZZY, FIT_PREFIX, NAME_PART_SEPARATORS,
    PATH_CURRENT_DIR, PATH_SEPARATOR, PATH_SEPARATOR_WINDOWS, READ_TOOL_PERMISSION,
    SEARCH_FILTER_FETCH,
};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct Hit {
    id: u64,
    name: String,
    qualified_name: String,
    kind: &'static str,
    path: String,
    /// How the query fits the name: `exact`, `prefix`, `contains` or `fuzzy` (the characters of
    /// the query occur in this order, with others between them; issue 2159).
    fit: &'static str,
}

/// How `query` fits `hit`: by its name, or by its qualified name if the query has a separator.
fn fit_of(query: &str, hit: &SearchHit) -> &'static str {
    let query = query.to_lowercase();
    let qualified = NAME_PART_SEPARATORS
        .iter()
        .any(|part| query.contains(*part));
    let text = if qualified {
        hit.qualified_name.as_str().to_lowercase()
    } else {
        hit.name.as_str().to_lowercase()
    };
    if text == query {
        FIT_EXACT
    } else if text.starts_with(&query) {
        FIT_PREFIX
    } else if text.contains(&query) {
        FIT_CONTAINS
    } else {
        FIT_FUZZY
    }
}

/// Leaves out the fuzzy hits (only the order of the characters fits) if the name was found as
/// it is: they are noise next to an exact hit (issue 2353).
fn without_loose_hits(query: &str, hits: &mut Vec<SearchHit>) {
    if hits.iter().any(|hit| fit_of(query, hit) == FIT_EXACT) {
        hits.retain(|hit| fit_of(query, hit) != FIT_FUZZY);
    }
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// The `offset` of the next page of `hits`; nothing if the last hit is listed.
    next_offset: Option<usize>,
    hits: Vec<Hit>,
    notice: Option<CodeReport>,
}

fn invalid(detail: &str) -> McpError {
    McpError::ArgumentsInvalid(detail.to_owned())
}

/// What a search keeps of the best hits: a kind and the files below a path.
#[derive(Default)]
pub(crate) struct SearchFilter {
    pub(crate) kind: Option<SymbolKind>,
    /// A path with `/` as separator; a hit stays if its file path starts with it.
    pub(crate) path: Option<String>,
}

impl SearchFilter {
    fn is_set(&self) -> bool {
        self.kind.is_some() || self.path.is_some()
    }

    fn keeps(&self, hit: &SearchHit) -> bool {
        self.kind.is_none_or(|wanted| hit.kind == wanted)
            && self
                .path
                .as_deref()
                .is_none_or(|prefix| hit.path.as_str().starts_with(prefix))
    }
}

/// `path` as the scan stores paths: `/` as separator and no `./` in front.
fn normalized_path(path: &str) -> String {
    path.replace(PATH_SEPARATOR_WINDOWS, PATH_SEPARATOR)
        .trim_start_matches(PATH_CURRENT_DIR)
        .to_owned()
}

fn parse_kind(kind: Option<&str>) -> Result<Option<SymbolKind>, McpError> {
    kind.map(|text| SymbolKind::from_str(text).map_err(|_| invalid(ARG_KIND)))
        .transpose()
}

impl Tools {
    /// Fuzzy search over symbol names, best match first.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an empty query or an unknown
    /// kind, `MCP-201` and `MCP-203` for the project, or the code of a failing port.
    pub fn search_symbols(
        &self,
        principal: &Principal,
        args: &SearchArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        if args.query.trim().is_empty() {
            return Err(invalid(ARG_QUERY));
        }
        let kind = parse_kind(args.kind.as_deref())?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let filter = SearchFilter {
            kind,
            path: args.path.as_deref().map(normalized_path),
        };
        let (found, next_offset) = self.search_of_kind(&scope, &args.query, &filter, window)?;
        let hits: Vec<Hit> = found
            .into_iter()
            .map(|hit| Hit {
                id: hit.symbol.get(),
                name: hit.name.as_str().to_owned(),
                qualified_name: hit.qualified_name.as_str().to_owned(),
                kind: hit.kind.label(),
                path: hit.path.as_str().to_owned(),
                fit: fit_of(&args.query, &hit),
            })
            .collect();
        to_json(&Answer {
            snapshot: scope.info.clone(),
            next_offset,
            hits,
            notice: window.notice(next_offset, None),
        })
    }

    /// The best hits of a name search, restricted to one kind and to the files below one path if
    /// given, one page of them, and the `offset` of the next page if the list goes on. A filter is
    /// applied after the search, so far more hits than one page are looked at first.
    pub(crate) fn search_of_kind(
        &self,
        scope: &Scope,
        query: &str,
        filter: &SearchFilter,
        window: PageWindow,
    ) -> Result<(Vec<SearchHit>, Option<usize>), McpError> {
        let fetch = if filter.is_set() {
            window.fetch_limit().max(SEARCH_FILTER_FETCH)
        } else {
            window.fetch_limit()
        };
        let mut hits = self.index().search(scope.snapshot.id, query, fetch)?;
        hits.retain(|hit| filter.keeps(hit));
        without_loose_hits(query, &mut hits);
        Ok(window.page_of(hits))
    }
}
