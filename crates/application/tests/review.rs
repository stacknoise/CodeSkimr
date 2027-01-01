//! The rules of a review (ADR 0291) over fake ports: what a tick keeps, when an item counts as
//! changed again, and what the progress says.

use std::sync::Mutex;

#[cfg(test)]
#[path = "common/alerts.rs"]
mod fakes;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    FileHashes, ItemChange, NewReview, ReviewDetail, ReviewObjections, ReviewStore, ScopeChange,
    SymbolState,
};
use codeskimr_application::review::objection::{
    Objecting, object, set_state_clearing, views, withdraw,
};
use codeskimr_application::review::{ReviewReads, Tick, set_state, view};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    AnnotationTarget, Author, ContentHash, Freshness, ItemState, ItemTarget, Objection,
    ObjectionKind, ObjectionReason, ProjectId, QualifiedName, RelativePath, Review, ReviewId,
    ReviewItem, ReviewName, ReviewScope, SnapshotId, SymbolKind, Timestamp,
};
use fakes::{MemoryStates, PROJECT, ShowingDigest, hash, symbol};

const REVIEW: ReviewId = ReviewId::new(1);
const NEWEST: SnapshotId = SnapshotId::new(20);

/// One review in memory, and the hashes of some files.
struct Fixture {
    detail: Mutex<ReviewDetail>,
    files: Mutex<Vec<(String, ContentHash)>>,
    objections: Mutex<Vec<(ItemTarget, Objection)>>,
}

#[cfg(test)]
fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl ReviewStore for Fixture {
    fn create_review(&self, _: &NewReview) -> Result<ReviewDetail, CodedError> {
        Ok(locked(&self.detail).clone())
    }

    fn reviews(&self, _: ProjectId) -> Result<Vec<Review>, CodedError> {
        Ok(vec![locked(&self.detail).review.clone()])
    }

    fn review(&self, _: ProjectId, id: ReviewId) -> Result<ReviewDetail, CodedError> {
        if id == REVIEW {
            Ok(locked(&self.detail).clone())
        } else {
            Err(CodedError::new(ErrorCode::ReviewNotFound))
        }
    }

    fn change_item(
        &self,
        _: ProjectId,
        _: ReviewId,
        change: &ItemChange,
    ) -> Result<(), CodedError> {
        let mut detail = locked(&self.detail);
        let item = detail
            .items
            .iter_mut()
            .find(|item| item.target == change.target)
            .ok_or_else(|| CodedError::new(ErrorCode::ReviewItemNotFound))?;
        item.state = change.state;
        item.freshness = change.freshness;
        item.seen.clone_from(&change.seen);
        item.note.clone_from(&change.note);
        if change.state == ItemState::Checked {
            locked(&self.objections).retain(|(other, _)| other != &change.target);
        }
        Ok(())
    }

    fn change_scope(
        &self,
        _: ProjectId,
        _: ReviewId,
        _: &ScopeChange,
    ) -> Result<ReviewDetail, CodedError> {
        Ok(locked(&self.detail).clone())
    }

    fn delete_review(&self, _: ProjectId, _: ReviewId) -> Result<(), CodedError> {
        Ok(())
    }
}

impl ReviewObjections for Fixture {
    fn object(
        &self,
        _: ProjectId,
        _: ReviewId,
        target: &ItemTarget,
        objection: &Objection,
    ) -> Result<(), CodedError> {
        for item in &mut locked(&self.detail).items {
            if &item.target == target && item.state == ItemState::Checked {
                item.state = ItemState::Open;
                item.seen = None;
            }
        }
        let mut all = locked(&self.objections);
        all.retain(|(other, _)| other != target);
        all.push((target.clone(), objection.clone()));
        Ok(())
    }

    fn withdraw(
        &self,
        _: ProjectId,
        _: ReviewId,
        target: &ItemTarget,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        locked(&self.objections).retain(|(other, _)| other != target);
        Ok(())
    }

    fn objections(
        &self,
        _: ProjectId,
        _: ReviewId,
    ) -> Result<Vec<(ItemTarget, Objection)>, CodedError> {
        Ok(locked(&self.objections).clone())
    }
}

impl FileHashes for Fixture {
    fn file_hashes(
        &self,
        _: SnapshotId,
        paths: &[RelativePath],
    ) -> Result<Vec<Option<ContentHash>>, CodedError> {
        let files = locked(&self.files);
        Ok(paths
            .iter()
            .map(|path| {
                files
                    .iter()
                    .find(|(name, _)| name == path.as_str())
                    .map(|(_, found)| found.clone())
            })
            .collect())
    }
}

#[cfg(test)]
fn target(name: &str) -> ItemTarget {
    ItemTarget::Symbol(AnnotationTarget {
        kind: SymbolKind::Method,
        name: QualifiedName::new(name).unwrap(),
        parameters: Vec::new(),
    })
}

#[cfg(test)]
fn file(path: &str) -> ItemTarget {
    ItemTarget::File(RelativePath::new(path).unwrap())
}

#[cfg(test)]
fn fixture(targets: &[ItemTarget]) -> Fixture {
    let items = targets
        .iter()
        .map(|target| ReviewItem {
            target: target.clone(),
            state: ItemState::Open,
            freshness: Freshness::Current,
            seen: None,
            env: None,
            checked_at: None,
            author: None,
            note: None,
        })
        .collect();
    let review = Review {
        id: REVIEW,
        project: PROJECT,
        name: ReviewName::new("Checkout rework").unwrap(),
        scope: ReviewScope {
            base: SnapshotId::new(10),
            targets: vec![NEWEST],
            base_label: None,
            target_label: None,
        },
        author: Author::new("anna").unwrap(),
        work: None,
        created: Timestamp(1),
        updated: Timestamp(1),
    };
    Fixture {
        detail: Mutex::new(ReviewDetail { review, items }),
        files: Mutex::new(vec![("ci/build.yml".to_owned(), hash("build-1"))]),
        objections: Mutex::new(Vec::new()),
    }
}

#[cfg(test)]
fn tick(target: ItemTarget, state: ItemState) -> Tick {
    Tick {
        project: PROJECT,
        review: REVIEW,
        target,
        state,
        note: None,
        env: None,
        author: None,
        now: Timestamp(5),
    }
}

#[cfg(test)]
fn reads<'a>(fixture: &'a Fixture, states: &'a MemoryStates) -> ReviewReads<'a> {
    ReviewReads {
        states,
        digest: &ShowingDigest,
        files: fixture,
    }
}

#[cfg(test)]
fn changed_to(states: &MemoryStates, mutate: impl FnOnce(&mut SymbolState)) {
    let mut symbols = locked(&states.symbols);
    mutate(&mut symbols[0]);
}

#[cfg(test)]
fn both_ticked(fixture: &Fixture, states: &MemoryStates, items: &[ItemTarget]) {
    for item in items {
        let tick = tick(item.clone(), ItemState::Checked);
        set_state(reads(fixture, states), fixture, NEWEST, tick).unwrap();
    }
}

#[test]
fn a_tick_holds_until_the_content_or_the_signature_changes() {
    let items = [target("Shop.Cart.add"), target("Shop.Cart.remove")];
    let fixture = fixture(&items);
    let states = MemoryStates::default();
    states.set(vec![
        symbol(SymbolKind::Method, "Shop.Cart.add", "body-1"),
        symbol(SymbolKind::Method, "Shop.Cart.remove", "body-2"),
    ]);
    both_ticked(&fixture, &states, &items);
    let at = |fixture: &Fixture| {
        view(reads(fixture, &states), fixture, (PROJECT, REVIEW), NEWEST).unwrap()
    };
    assert_eq!(at(&fixture).progress.checked, 2);

    changed_to(&states, |state| state.content_hash = Some(hash("body-3")));
    let shown = at(&fixture);
    assert_eq!(shown.detail.items[0].freshness, Freshness::ChangedContent);
    assert_eq!(
        (shown.progress.checked, shown.progress.changed_again),
        (1, 1)
    );

    changed_to(&states, |state| {
        state.signature = Some("add(int)".to_owned());
    });
    assert_eq!(
        at(&fixture).detail.items[0].freshness,
        Freshness::ChangedBoth
    );

    changed_to(&states, |state| state.content_hash = Some(hash("body-1")));
    assert_eq!(
        at(&fixture).detail.items[0].freshness,
        Freshness::ChangedSignature
    );
}

#[test]
fn a_symbol_that_is_gone_is_shown_as_gone_and_never_as_checked() {
    let fixture = fixture(&[target("Shop.Cart.add")]);
    let states = MemoryStates::default();
    states.set(vec![symbol(SymbolKind::Method, "Shop.Cart.add", "body-1")]);
    let ticked = set_state(
        reads(&fixture, &states),
        &fixture,
        NEWEST,
        tick(target("Shop.Cart.add"), ItemState::Checked),
    )
    .unwrap();
    assert_eq!(ticked.state, ItemState::Checked);

    states.set(Vec::new());
    let shown = view(
        reads(&fixture, &states),
        &fixture,
        (PROJECT, REVIEW),
        NEWEST,
    )
    .unwrap();
    assert_eq!(shown.detail.items[0].freshness, Freshness::Gone);
    assert_eq!(
        (shown.progress.checked, shown.progress.changed_again),
        (0, 1)
    );

    let again = set_state(
        reads(&fixture, &states),
        &fixture,
        NEWEST,
        tick(target("Shop.Cart.add"), ItemState::Checked),
    )
    .unwrap();
    assert_eq!(again.freshness, Freshness::Gone);
}

#[test]
fn a_file_is_checked_by_its_hash_and_open_items_forget_what_they_saw() {
    let fixture = fixture(&[file("ci/build.yml")]);
    let states = MemoryStates::default();
    let ticked = set_state(
        reads(&fixture, &states),
        &fixture,
        NEWEST,
        tick(file("ci/build.yml"), ItemState::Checked),
    )
    .unwrap();
    assert!(ticked.seen.is_some());

    locked(&fixture.files)[0].1 = hash("build-2");
    let shown = view(
        reads(&fixture, &states),
        &fixture,
        (PROJECT, REVIEW),
        NEWEST,
    )
    .unwrap();
    assert_eq!(shown.detail.items[0].freshness, Freshness::ChangedContent);

    let later = set_state(
        reads(&fixture, &states),
        &fixture,
        NEWEST,
        tick(file("ci/build.yml"), ItemState::Later),
    )
    .unwrap();
    assert_eq!((later.seen, later.freshness), (None, Freshness::Current));
}

#[test]
fn an_unknown_item_has_its_own_code() {
    let fixture = fixture(&[target("Shop.Cart.add")]);
    let states = MemoryStates::default();
    let error = set_state(
        reads(&fixture, &states),
        &fixture,
        NEWEST,
        tick(target("Shop.Cart.unknown"), ItemState::Checked),
    )
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ReviewItemNotFound);
}

#[cfg(test)]
fn ports_of<'a>(
    fixture: &'a Fixture,
    states: &'a MemoryStates,
) -> (
    ReviewReads<'a>,
    &'a dyn ReviewStore,
    &'a dyn ReviewObjections,
) {
    (reads(fixture, states), fixture, fixture)
}

#[cfg(test)]
fn cart_add() -> (ItemTarget, Fixture, MemoryStates) {
    let item = target("Shop.Cart.add");
    let fixture = fixture(std::slice::from_ref(&item));
    let states = MemoryStates::default();
    states.set(vec![symbol(SymbolKind::Method, "Shop.Cart.add", "body-1")]);
    (item, fixture, states)
}

#[cfg(test)]
fn objecting(target: ItemTarget) -> Objecting {
    Objecting {
        project: PROJECT,
        review: REVIEW,
        target,
        kind: ObjectionKind::MissingTest,
        reason: ObjectionReason::new("no test").unwrap(),
        author: None,
        now: Timestamp(6),
    }
}

#[test]
fn an_objection_opens_a_checked_item_and_a_tick_takes_it_away() {
    let (item, fixture, states) = cart_add();
    both_ticked(&fixture, &states, std::slice::from_ref(&item));
    let ports = ports_of(&fixture, &states);

    object(ports, NEWEST, objecting(item.clone())).unwrap();
    let shown = view(
        reads(&fixture, &states),
        &fixture,
        (PROJECT, REVIEW),
        NEWEST,
    )
    .unwrap();
    assert_eq!(shown.detail.items[0].state, ItemState::Open);
    assert_eq!(shown.progress.checked, 0);
    assert_eq!(locked(&fixture.objections).len(), 1);

    set_state_clearing(ports, NEWEST, tick(item.clone(), ItemState::Later)).unwrap();
    assert_eq!(
        locked(&fixture.objections).len(),
        1,
        "putting it off keeps the objection"
    );
    set_state_clearing(ports, NEWEST, tick(item, ItemState::Checked)).unwrap();
    assert_eq!(
        locked(&fixture.objections).len(),
        0,
        "checking takes it away"
    );
}

#[test]
fn an_objected_symbol_shows_as_improved_only_after_it_changed() {
    let (item, fixture, states) = cart_add();
    let ports = ports_of(&fixture, &states);
    object(ports, NEWEST, objecting(item)).unwrap();
    let improved = |states: &MemoryStates| {
        views(reads(&fixture, states), &fixture, (PROJECT, REVIEW), NEWEST).unwrap()[0].improved
    };
    assert!(!improved(&states));
    changed_to(&states, |state| state.content_hash = Some(hash("body-2")));
    assert!(improved(&states));
    states.set(Vec::new());
    assert!(!improved(&states), "a symbol that is gone is not improved");
}

#[test]
fn taking_away_an_objection_of_an_unknown_item_has_its_own_code() {
    let (item, fixture, states) = cart_add();
    let ports = ports_of(&fixture, &states);
    object(ports, NEWEST, objecting(item.clone())).unwrap();
    let unknown = target("Shop.Cart.gone");
    let error = withdraw(
        (&fixture, &fixture),
        (PROJECT, REVIEW),
        &unknown,
        Timestamp(7),
    )
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ReviewItemNotFound);
    assert_eq!(
        locked(&fixture.objections).len(),
        1,
        "nothing was taken away"
    );
    withdraw((&fixture, &fixture), (PROJECT, REVIEW), &item, Timestamp(8)).unwrap();
    assert_eq!(locked(&fixture.objections).len(), 0);
}
