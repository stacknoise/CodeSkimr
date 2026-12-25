//! The list tools read their answer in pages: the pages one after the other are the list that
//! comes without paging, in the same order (ADR 0278).

#[cfg(test)]
mod common;

use codeskimr_domain::Principal;
use codeskimr_mcp::{ConstantsArgs, CouplingArgs, HotspotsArgs, PatternsArgs, SimilarArgs};
use common::tools_listing;
use serde_json::Value;

/// The size of a page in these tests, small enough that every list needs several.
#[cfg(test)]
const PAGE: u32 = 1;
/// The most pages one list may take before the test gives up.
#[cfg(test)]
const MOST_PAGES: usize = 50;
/// A limit that no fake list reaches.
#[cfg(test)]
const WHOLE: u32 = 100;
/// A column of the places whose values repeat, so that the order inside a value matters.
#[cfg(test)]
const SORT_COLUMN: &str = "certainty";
/// Few enough shared scans that the two pairs of `src/Cart.cs` show, with the same coupling.
#[cfg(test)]
const FEW_SHARED: u32 = 3;

#[cfg(test)]
/// The items under `key` of every page, read one after the other with `ask(limit, offset)`
/// until a page names no next offset, and how many pages that took.
fn read_in_pages(key: &str, ask: impl Fn(u32, u32) -> Value) -> (Vec<Value>, usize) {
    let mut items = Vec::new();
    let mut offset = 0;
    for page in 1..=MOST_PAGES {
        let answer = ask(PAGE, offset);
        items.extend(answer[key].as_array().expect("a list").iter().cloned());
        match answer["next_offset"].as_u64() {
            Some(next) => offset = u32::try_from(next).unwrap(),
            None => return (items, page),
        }
    }
    panic!("the list of {key} did not end after {MOST_PAGES} pages");
}

#[cfg(test)]
/// Asserts that the pages of `key` add up to the whole list, which has at least `least` items.
fn assert_pages_add_up(key: &str, least: usize, ask: impl Fn(u32, u32) -> Value) {
    let whole = ask(WHOLE, 0);
    let expected = whole[key].as_array().expect("a list").clone();
    assert!(
        expected.len() >= least,
        "the fake list of {key} is too short"
    );
    assert!(
        whole["next_offset"].is_null(),
        "{key}: the whole list has no next page"
    );
    let (concatenated, count) = read_in_pages(key, ask);
    assert!(count >= 2, "{key}: one page is no paging");
    assert_eq!(concatenated, expected, "{key}: the pages are not the list");
}

#[test]
fn the_pages_of_get_hotspots_add_up_to_the_list() {
    assert_pages_add_up("files", 3, |limit, offset| {
        let args = HotspotsArgs {
            project: None,
            window: None,
            limit: Some(limit),
            offset: Some(offset),
        };
        tools_listing(WHOLE)
            .get_hotspots(&Principal::local_owner(), &args)
            .unwrap()
    });
}

#[cfg(test)]
/// The pages of the places of `find_patterns`, sorted by `sort` if it is named.
fn assert_pattern_pages_add_up(sort: Option<&str>) {
    assert_pages_add_up("places", 3, |limit, offset| {
        let args = PatternsArgs {
            project: None,
            pattern: None,
            certainty: None,
            sort: sort.map(str::to_owned),
            descending: sort.map(|_| true),
            limit: Some(limit),
            offset: Some(offset),
        };
        tools_listing(WHOLE)
            .find_patterns(&Principal::local_owner(), &args)
            .unwrap()
    });
}

#[test]
fn the_pages_of_find_patterns_add_up_to_the_list() {
    assert_pattern_pages_add_up(None);
}

#[test]
fn the_pages_of_find_patterns_add_up_to_the_list_sorted_by_a_column() {
    assert_pattern_pages_add_up(Some(SORT_COLUMN));
}

#[test]
fn the_pages_of_find_similar_code_add_up_to_the_list() {
    assert_pages_add_up("matches", 2, |limit, offset| {
        let args = SimilarArgs {
            symbol: Some("1".to_owned()),
            snippet: None,
            language: None,
            min_similarity_percent: None,
            project: None,
            limit: Some(limit),
            offset: Some(offset),
        };
        tools_listing(WHOLE)
            .find_similar_code(&Principal::local_owner(), &args)
            .unwrap()
    });
}

#[test]
fn the_pages_of_find_constants_add_up_to_the_list() {
    assert_pages_add_up("keys", 3, |limit, offset| {
        let args = ConstantsArgs {
            query: "LIMIT".to_owned(),
            project: None,
            limit: Some(limit),
            offset: Some(offset),
        };
        tools_listing(WHOLE)
            .find_constants(&Principal::local_owner(), &args)
            .unwrap()
    });
}

#[test]
fn the_pages_of_find_change_coupling_add_up_to_the_list_with_a_tie() {
    let ask = |limit: u32, offset: u32| {
        let args = CouplingArgs {
            project: None,
            window: None,
            min_shared: Some(FEW_SHARED),
            only_hidden: None,
            limit: Some(limit),
            offset: Some(offset),
        };
        tools_listing(WHOLE)
            .find_change_coupling(&Principal::local_owner(), &args)
            .unwrap()
    };
    let whole = ask(WHOLE, 0);
    let pairs = whole["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 3, "{whole}");
    assert_eq!(pairs[1]["coupling"], pairs[2]["coupling"], "a tie to break");
    assert_eq!(pairs[1]["shared"], pairs[2]["shared"], "a tie to break");
    assert!(pairs[1]["a"].as_str() <= pairs[2]["a"].as_str());
    assert_pages_add_up("pairs", 3, ask);
}
