//! `get_review` against fake ports (ADR 0291): what is left to look at, the list of reviews and
//! that no author is ever shown.

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::ReviewArgs;
use common::{FakeIndex, tools, tools_with};

#[cfg(test)]
fn args(review: Option<u64>) -> ReviewArgs {
    ReviewArgs {
        project: None,
        review,
        limit: None,
        offset: None,
    }
}

/// A page that holds every item of the review.
#[cfg(test)]
fn wide(review: Option<u64>) -> ReviewArgs {
    ReviewArgs {
        limit: Some(10),
        ..args(review)
    }
}

#[test]
fn a_review_lists_the_items_that_are_left_and_leaves_the_checked_ones_out() {
    let answer = tools()
        .get_review(&Principal::local_owner(), &wide(Some(1)))
        .unwrap();
    assert_eq!(answer["review"]["name"], "Checkout rework");
    assert_eq!(answer["review"]["total"], 4);
    let names: Vec<&str> = answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Shop.Cart.Pay", "Shop.Cart.Total", "docs/pay.md"]);
    assert_eq!(answer["items"][0]["parameters"][0], "int count");
    assert_eq!(answer["items"][1]["state"], "later");
    assert!(!answer.to_string().contains("anna"), "{answer}");
}

#[test]
fn a_checked_item_that_changed_since_is_listed_as_changed_again() {
    let answer = tools()
        .get_review(&Principal::local_owner(), &wide(Some(1)))
        .unwrap();
    let changed = &answer["items"][2];
    assert_eq!(changed["name"], "docs/pay.md");
    assert_eq!(changed["state"], "checked");
    assert_eq!(changed["freshness"], "content");
    assert_eq!(answer["review"]["changed_again"], 1);
    // An item that is checked and unchanged is not left.
    assert!(!answer.to_string().contains("ci/build.yml"), "{answer}");
}

#[test]
fn without_a_scan_there_is_no_review_to_read() {
    let tools = tools_with(FakeIndex {
        scanned: false,
        fail: false,
    });
    let error = tools
        .get_review(&Principal::local_owner(), &args(Some(1)))
        .unwrap_err();
    assert_eq!(error.report().code, "MCP-203");
}

#[test]
fn a_principal_without_the_right_to_read_is_denied() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools().get_review(&nobody, &args(Some(1))).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    assert!(tools().get_review(&reader, &args(Some(1))).is_ok());
}

#[test]
fn without_a_review_the_reviews_of_the_project_are_listed_with_their_progress() {
    let answer = tools()
        .get_review(&Principal::local_owner(), &args(None))
        .unwrap();
    assert_eq!(answer["reviews"][0]["id"], 1);
    assert_eq!(answer["reviews"][0]["checked"], 1);
    assert_eq!(answer["reviews"][0]["later"], 1);
    assert!(answer.get("items").is_none());
}

#[test]
fn a_page_names_where_the_next_one_starts_and_an_unknown_review_has_its_code() {
    let page = ReviewArgs {
        limit: Some(1),
        ..args(Some(1))
    };
    let answer = tools()
        .get_review(&Principal::local_owner(), &page)
        .unwrap();
    assert_eq!(answer["items"].as_array().unwrap().len(), 1);
    assert_eq!(answer["next_offset"], 1);
    let error = tools()
        .get_review(&Principal::local_owner(), &args(Some(9)))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ReviewNotFound);
}
