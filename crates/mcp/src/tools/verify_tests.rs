use super::{next_offset, read_pages};
use crate::consts::VERIFY_MAX_PAGES;
use serde_json::json;

#[test]
fn every_page_is_read_until_one_has_no_next_offset() {
    let mut asked = Vec::new();
    let parts = read_pages(|offset| {
        asked.push(offset);
        let next = offset.map_or(Some(2), |at| (at < 4).then_some(at + 2));
        Some((Some(offset.unwrap_or_default()), next))
    })
    .unwrap();
    assert_eq!(asked, [None, Some(2), Some(4)]);
    assert_eq!(parts, [0, 2, 4]);
}

#[test]
fn a_page_that_cannot_be_read_gives_nothing() {
    let parts = read_pages(|offset| offset.is_none().then_some((Some(1), Some(1))));
    assert_eq!(parts, None::<Vec<i32>>);
}

#[test]
fn the_next_offset_is_taken_from_the_answer() {
    assert_eq!(next_offset(&json!({"next_offset": 7})), Some(7));
    assert_eq!(next_offset(&json!({"total": 1})), None);
}

#[test]
fn a_check_that_does_not_end_within_the_page_limit_says_nothing() {
    let mut count = 0;
    let parts = read_pages(|_| {
        count += 1;
        Some((Some(count), Some(1)))
    });
    assert_eq!(parts, None);
    assert_eq!(count, VERIFY_MAX_PAGES);
}
