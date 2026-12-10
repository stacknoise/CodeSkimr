//! `CHK-102` against the stored project: a function that copies code outside the checked files.

use std::collections::HashSet;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{LanguageId, RelativePath};

use super::duplicates::Fingerprinted;
use super::model::{Detail, Finding, Location, StoredProject};
use crate::consts::STORED_DUPLICATE_HITS;
use crate::error::CodedError;
use crate::ports::{SimilarHit, SimilarQuery};

/// What decides which functions are compared and which stored hits count.
pub(super) struct Rules<'a> {
    pub minimum_percent: u32,
    pub minimum_lines: u32,
    /// Files that are checked now: their stored versions are older and must not match.
    pub checked: &'a HashSet<RelativePath>,
    /// Whether a stored file is a test; tests are no original to copy from.
    pub is_test: &'a dyn Fn(&RelativePath, Option<&LanguageId>) -> bool,
}

/// For every function of `items` that is long enough and not reported yet (`reported` holds the
/// locations that are), the most similar stored function outside the checked files.
///
/// # Errors
/// A coded failure of the `STO` group.
pub(super) fn against_stored(
    items: &[Fingerprinted<'_>],
    stored: &StoredProject<'_>,
    rules: &Rules<'_>,
    reported: &[Finding],
) -> Result<Vec<Finding>, CodedError> {
    let Some(excluded) = excluded_files(stored, rules)? else {
        return Ok(Vec::new());
    };
    let compared: Vec<&Fingerprinted<'_>> = items
        .iter()
        .filter(|item| item.callable.lines >= rules.minimum_lines)
        .filter(|item| {
            let place = &item.callable.location;
            !reported.iter().any(|finding| finding.location == *place)
        })
        .collect();
    let queries: Vec<SimilarQuery<'_>> = compared
        .iter()
        .map(|item| SimilarQuery {
            fingerprints: item.fingerprints,
            minimum_percent: rules.minimum_percent,
            exclude: None,
            exclude_paths: &excluded,
            limit: STORED_DUPLICATE_HITS,
        })
        .collect();
    // One batch: the index shares what the functions of one project have in common.
    let answers = stored.index.similar_each(stored.snapshot, &queries)?;
    Ok(compared
        .iter()
        .zip(answers)
        .filter_map(|(item, hits)| {
            let hit = original(hits, rules)?;
            Some(finding(&item.callable.location, hit))
        })
        .collect())
}

/// The files that cannot be an original: the checked ones and, when the index can list its files,
/// the tests among them. They are left out of the query itself. `None` if they are all there is,
/// so nothing needs to be asked.
fn excluded_files(
    stored: &StoredProject<'_>,
    rules: &Rules<'_>,
) -> Result<Option<Vec<RelativePath>>, CodedError> {
    let listed = stored.index.fingerprinted_files(stored.snapshot)?;
    let mut excluded: Vec<RelativePath> = rules.checked.iter().cloned().collect();
    let Some(files) = listed else {
        return Ok(Some(excluded));
    };
    let tests = files
        .iter()
        .filter(|(path, language)| (rules.is_test)(path, Some(language)));
    excluded.extend(tests.map(|(path, _)| path.clone()));
    let known: HashSet<&RelativePath> = excluded.iter().collect();
    let all_known = files.iter().all(|(path, _)| known.contains(path));
    Ok((!all_known).then_some(excluded))
}

/// The most similar of `hits` that counts as an original: not in a checked file, not in a test.
/// The language of a hit is not known here, so a test file is told by its path only; the files
/// that the index listed with their language are already out of the answer.
fn original(hits: Vec<SimilarHit>, rules: &Rules<'_>) -> Option<SimilarHit> {
    hits.into_iter()
        .find(|hit| !rules.checked.contains(&hit.path) && !(rules.is_test)(&hit.path, None))
}

fn finding(place: &Location, hit: SimilarHit) -> Finding {
    Finding {
        code: ErrorCode::DuplicateBlock,
        location: place.clone(),
        detail: Detail::Duplicate {
            of: Location {
                path: hit.path,
                span: hit.span,
                symbol: hit.qualified_name,
            },
            similarity_percent: hit.percent,
        },
    }
}
