//! `get_review` against fake ports (ADR 0291): what is left to look at, the list of reviews and
//! that no author is ever shown.

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::Principal;
use codeskimr_mcp::ReviewArgs;
use common::tools;

#[cfg(test)]
fn args(review: Option<u64>) -> ReviewArgs {
    ReviewArgs {
        project: None,
        review,
        limit: None,
        offset: None,
    }
}

#[test]
fn a_review_lists_the_items_that_are_left_and_leaves_the_checked_ones_out() {
    let answer = tools()
        .get_review(&Principal::local_owner(), &args(Some(1)))
        .unwrap();
    assert_eq!(answer["review"]["name"], "Checkout rework");
    assert_eq!(answer["review"]["total"], 3);
    let names: Vec<&str> = answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Shop.Cart.Pay", "Shop.Cart.Total"]);
    assert_eq!(answer["items"][0]["parameters"][0], "int count");
    assert_eq!(answer["items"][1]["state"], "later");
    assert!(!answer.to_string().contains("anna"), "{answer}");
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
