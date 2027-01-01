//! The pure rules of a review (ADR 0291): names, states and the progress.

use codeskimr_domain::{
    Freshness, ItemState, ItemTarget, ModelError, RelativePath, ReviewItem, ReviewName, progress,
};

#[cfg(test)]
fn item(state: ItemState, freshness: Freshness) -> ReviewItem {
    ReviewItem {
        target: ItemTarget::File(RelativePath::new("ci/build.yml").unwrap()),
        state,
        freshness,
        seen: None,
        env: None,
        checked_at: None,
        author: None,
        note: None,
    }
}

#[test]
fn a_name_is_trimmed_one_line_and_not_empty() {
    assert_eq!(
        ReviewName::new("  Checkout rework ").unwrap().as_str(),
        "Checkout rework"
    );
    assert_eq!(ReviewName::new("   ").unwrap_err(), ModelError::EmptyText);
    assert_eq!(
        ReviewName::new("a\nb").unwrap_err(),
        ModelError::ControlCharacter
    );
    assert_eq!(
        ReviewName::new("x".repeat(81)).unwrap_err(),
        ModelError::TooLong
    );
}

#[test]
fn a_tick_that_changed_again_does_not_count_as_checked() {
    let items = [
        item(ItemState::Checked, Freshness::Current),
        item(ItemState::Checked, Freshness::ChangedContent),
        item(ItemState::Later, Freshness::Current),
        item(ItemState::Open, Freshness::Gone),
        item(ItemState::Open, Freshness::Current),
    ];
    let done = progress(&items);
    assert_eq!(
        (done.total, done.checked, done.later, done.changed_again),
        (5, 1, 1, 2)
    );
}

#[test]
fn only_a_current_item_has_not_changed_again() {
    assert!(!Freshness::Current.is_changed_again());
    for freshness in [
        Freshness::ChangedContent,
        Freshness::ChangedSignature,
        Freshness::ChangedBoth,
        Freshness::Gone,
    ] {
        assert!(freshness.is_changed_again());
    }
}
