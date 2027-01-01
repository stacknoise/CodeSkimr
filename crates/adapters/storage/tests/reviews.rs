//! Reviews of a change: making, ticking, uniqueness, deleting and that snapshots do not matter
//! (ADR 0291).

#[cfg(test)]
mod common;

use codeskimr_application::ports::{
    ItemChange, NewReview, RetentionStore, ReviewCounts, ReviewObjections, ReviewStore,
    ScopeChange, SnapshotStore, WorkStore,
};
use codeskimr_domain::{
    AnnotationTarget, Author, ContentHash, Freshness, ItemState, ItemTarget, Loc, Objection,
    ObjectionKind, ObjectionReason, ProjectId, QualifiedName, RelativePath, ReviewId, ReviewName,
    ReviewScope, ReviewWork, ScanMode, Seen, SnapshotId, SymbolBaseline, SymbolKind, Timestamp,
    WorkKind, WorkName,
};
use codeskimr_storage::ProjectDb;
use common::{code_of, data, file as scanned_file, header, symbol, three_snapshots};

const NOW: i64 = 1_800_000_000;

#[cfg(test)]
fn project() -> ProjectId {
    ProjectId::new(1)
}

#[cfg(test)]
fn fresh() -> ProjectDb {
    three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]))
}

#[cfg(test)]
fn method(name: &str, parameters: &[&str]) -> ItemTarget {
    ItemTarget::Symbol(AnnotationTarget {
        kind: SymbolKind::Method,
        name: QualifiedName::new(name).unwrap(),
        parameters: parameters.iter().map(|text| (*text).to_owned()).collect(),
    })
}

#[cfg(test)]
fn file(path: &str) -> ItemTarget {
    ItemTarget::File(RelativePath::new(path).unwrap())
}

#[cfg(test)]
fn new_review(name: &str, items: Vec<ItemTarget>) -> NewReview {
    NewReview {
        project: project(),
        name: ReviewName::new(name).unwrap(),
        scope: ReviewScope {
            base: SnapshotId::new(10),
            targets: vec![SnapshotId::new(20)],
            base_label: Some("v2.3.0".to_owned()),
            target_label: None,
        },
        author: Author::new("anna").unwrap(),
        work: None,
        items,
        now: Timestamp(NOW),
    }
}

#[cfg(test)]
fn baseline(content: &str) -> SymbolBaseline {
    SymbolBaseline {
        content_hash: ContentHash::new(content).unwrap(),
        signature_hash: ContentHash::new("sig").unwrap(),
        loc: Loc(12),
        cc: 3,
    }
}

#[cfg(test)]
fn tick(target: ItemTarget, seen: Option<Seen>) -> ItemChange {
    ItemChange {
        target,
        state: ItemState::Checked,
        freshness: Freshness::Current,
        seen,
        env: None,
        author: None,
        note: None,
        now: Timestamp(NOW + 60),
    }
}

#[test]
fn a_review_keeps_its_scope_and_starts_with_open_items_in_order() {
    let store = fresh();
    let items = vec![
        method("Shop.Price.Round", &["decimal"]),
        file("ci/build.yml"),
    ];
    let made = store
        .create_review(&new_review("Checkout rework", items.clone()))
        .unwrap();
    assert_eq!(made.review.name.as_str(), "Checkout rework");
    assert_eq!(made.review.scope.targets, vec![SnapshotId::new(20)]);
    assert_eq!(made.review.scope.base_label.as_deref(), Some("v2.3.0"));
    let targets: Vec<_> = made.items.iter().map(|item| item.target.clone()).collect();
    assert_eq!(targets, items);
    assert!(
        made.items
            .iter()
            .all(|item| item.state == ItemState::Open && item.seen.is_none())
    );
    assert_eq!(store.reviews(project()).unwrap().len(), 1);
}

#[test]
fn the_items_of_every_review_are_counted_without_reading_them() {
    let store = fresh();
    let one = method("Shop.Price.Round", &["decimal"]);
    let two = file("ci/build.yml");
    let first = store
        .create_review(&new_review("First", vec![one.clone(), two.clone()]))
        .unwrap();
    let second = store.create_review(&new_review("Second", vec![])).unwrap();
    store
        .change_item(project(), first.review.id, &tick(one, None))
        .unwrap();
    let counts = store.review_counts(project()).unwrap();
    let count = |review, total, checked| ReviewCounts {
        review,
        total,
        checked,
    };
    assert_eq!(
        counts,
        vec![count(second.review.id, 0, 0), count(first.review.id, 2, 1)]
    );
}

#[test]
fn a_tick_keeps_the_hashes_and_overloads_are_told_apart() {
    let store = fresh();
    let one = method("Shop.Price.Round", &["decimal"]);
    let two = method("Shop.Price.Round", &["decimal", "int"]);
    let made = store
        .create_review(&new_review("Overloads", vec![one.clone(), two.clone()]))
        .unwrap();
    let id = made.review.id;
    store
        .change_item(
            project(),
            id,
            &tick(one.clone(), Some(Seen::Symbol(baseline("h1")))),
        )
        .unwrap();
    let read = store.review(project(), id).unwrap();
    assert_eq!(read.items[0].state, ItemState::Checked);
    assert_eq!(read.items[0].seen, Some(Seen::Symbol(baseline("h1"))));
    assert_eq!(read.items[0].checked_at, Some(Timestamp(NOW + 60)));
    assert_eq!(read.items[1].state, ItemState::Open);
    assert_eq!(read.review.updated, Timestamp(NOW + 60));
}

#[test]
fn a_file_keeps_its_hash_and_a_tick_can_be_taken_back() {
    let store = fresh();
    let target = file("ci/build.yml");
    let id = store
        .create_review(&new_review("Files", vec![target.clone()]))
        .unwrap()
        .review
        .id;
    let seen = Seen::File(ContentHash::new("file-hash").unwrap());
    store
        .change_item(project(), id, &tick(target.clone(), Some(seen.clone())))
        .unwrap();
    assert_eq!(
        store.review(project(), id).unwrap().items[0].seen,
        Some(seen)
    );
    let mut back = tick(target, None);
    back.state = ItemState::Open;
    store.change_item(project(), id, &back).unwrap();
    let item = &store.review(project(), id).unwrap().items[0];
    assert_eq!(
        (item.state, item.seen.clone(), item.checked_at),
        (ItemState::Open, None, None)
    );
}

#[test]
fn a_name_is_unique_within_a_project_and_a_second_project_may_reuse_it() {
    let store = fresh();
    store.create_review(&new_review("Same", vec![])).unwrap();
    let err = store
        .create_review(&new_review("Same", vec![]))
        .unwrap_err();
    assert_eq!(code_of(&err), "RVW-301");
    assert_eq!(store.reviews(project()).unwrap().len(), 1);

    let mut other = new_review("Same", vec![]);
    other.project = ProjectId::new(2);
    other.scope.base = SnapshotId::new(5);
    other.scope.targets = vec![SnapshotId::new(30)];
    store.create_review(&other).unwrap();
    assert_eq!(store.reviews(ProjectId::new(2)).unwrap().len(), 1);
    assert_eq!(store.reviews(project()).unwrap().len(), 1);
}

#[test]
fn a_scope_needs_a_target_that_is_newer_than_the_base() {
    let store = fresh();
    let mut none = new_review("No target", vec![]);
    none.scope.targets = vec![];
    let mut older = new_review("Older target", vec![]);
    older.scope.targets = vec![SnapshotId::new(10)];
    for bad in [none, older] {
        let err = store.create_review(&bad).unwrap_err();
        assert_eq!(code_of(&err), "RVW-101");
    }
    assert_eq!(store.reviews(project()).unwrap(), Vec::new());
}

#[cfg(test)]
fn wider(items: Vec<ItemTarget>) -> ScopeChange {
    ScopeChange {
        scope: ReviewScope {
            base: SnapshotId::new(10),
            targets: vec![SnapshotId::new(20), SnapshotId::new(30)],
            base_label: None,
            target_label: Some("v3".to_owned()),
        },
        items,
        now: Timestamp(NOW + 120),
    }
}

#[test]
fn a_new_scope_adds_open_items_and_keeps_every_tick_and_every_item() {
    let store = fresh();
    let kept = method("Shop.Price.Round", &["decimal"]);
    let dropped = method("Shop.Price.Old", &[]);
    let made = store
        .create_review(&new_review("Scope", vec![kept.clone(), dropped.clone()]))
        .unwrap();
    let id = made.review.id;
    store
        .change_item(project(), id, &tick(dropped.clone(), None))
        .unwrap();
    let added = method("Shop.Price.New", &[]);
    let read = store
        .change_scope(project(), id, &wider(vec![kept.clone(), added.clone()]))
        .unwrap();
    assert_eq!(read.review.scope.targets.len(), 2);
    assert_eq!(read.review.scope.base_label, None);
    assert_eq!(read.review.scope.target_label.as_deref(), Some("v3"));
    assert_eq!(read.review.updated, Timestamp(NOW + 120));
    let items: Vec<_> = read
        .items
        .iter()
        .map(|item| (item.target.clone(), item.state))
        .collect();
    assert_eq!(
        items,
        vec![
            (kept, ItemState::Open),
            (dropped, ItemState::Checked),
            (added, ItemState::Open)
        ]
    );
}

#[test]
fn a_new_scope_needs_a_target_and_a_review_that_exists() {
    let store = fresh();
    let id = store
        .create_review(&new_review("Scope", vec![]))
        .unwrap()
        .review
        .id;
    let mut bad = wider(vec![]);
    bad.scope.targets = vec![SnapshotId::new(10)];
    let err = store.change_scope(project(), id, &bad).unwrap_err();
    assert_eq!(code_of(&err), "RVW-101");
    let err = store
        .change_scope(project(), ReviewId::new(99), &wider(vec![]))
        .unwrap_err();
    assert_eq!(code_of(&err), "RVW-201");
    // The scope of the review is as it was after the refused change.
    let read = store.review(project(), id).unwrap();
    assert_eq!(read.review.scope.targets, vec![SnapshotId::new(20)]);
}

#[test]
fn an_item_listed_twice_is_one_item() {
    let store = fresh();
    let twice = vec![
        file("a.txt"),
        file("a.txt"),
        method("Shop.Price.Round", &[]),
    ];
    let made = store.create_review(&new_review("Twice", twice)).unwrap();
    assert_eq!(made.items.len(), 2);
}

#[test]
fn deleting_snapshots_leaves_a_review_alone() {
    let store = fresh();
    let id = store
        .create_review(&new_review("Kept", vec![file("a.txt")]))
        .unwrap()
        .review
        .id;
    store
        .change_item(project(), id, &tick(file("a.txt"), None))
        .unwrap();
    store.delete_snapshots(project(), &[10, 20]).unwrap();
    let read = store.review(project(), id).unwrap();
    assert_eq!(read.items[0].state, ItemState::Checked);
    assert_eq!(read.review.scope.base, SnapshotId::new(10));
}

#[test]
fn an_unknown_review_or_item_has_its_own_code() {
    let store = fresh();
    let id = store
        .create_review(&new_review("One", vec![file("a.txt")]))
        .unwrap()
        .review
        .id;
    let missing = store.review(project(), ReviewId::new(999)).unwrap_err();
    assert_eq!(code_of(&missing), "RVW-201");
    let err = store
        .change_item(project(), id, &tick(file("b.txt"), None))
        .unwrap_err();
    assert_eq!(code_of(&err), "RVW-202");
    let err = store
        .change_item(project(), ReviewId::new(999), &tick(file("a.txt"), None))
        .unwrap_err();
    assert_eq!(code_of(&err), "RVW-201");
}

#[test]
fn deleting_a_review_deletes_its_items_and_frees_its_name() {
    let store = fresh();
    let id = store
        .create_review(&new_review("Gone", vec![file("a.txt")]))
        .unwrap()
        .review
        .id;
    store.delete_review(project(), id).unwrap();
    assert_eq!(store.reviews(project()).unwrap(), Vec::new());
    let err = store.delete_review(project(), id).unwrap_err();
    assert_eq!(code_of(&err), "RVW-201");
    assert!(store.create_review(&new_review("Gone", vec![])).is_ok());
}

#[test]
fn the_hash_of_a_file_is_read_from_a_snapshot_and_a_missing_file_has_none() {
    use codeskimr_application::ports::FileHashes;
    let store = fresh();
    let paths = [
        RelativePath::new("a.cs").unwrap(),
        RelativePath::new("missing.cs").unwrap(),
    ];
    assert_eq!(
        store.file_hashes(SnapshotId::new(10), &paths).unwrap(),
        vec![Some(ContentHash::new("h1").unwrap()), None]
    );
}

const OLD_NAME: &str = "crates::domain::access::Permission";
const NEW_NAME: &str = "shop_domain::access::Permission";
const MODULE_NAME: &str = "crates::domain::src::access";
const PACKAGES: &str = "v1;packages=crates/domain=shop_domain";

/// A scan of project 1 whose naming rules list the package of the folder `crates/domain`.
#[cfg(test)]
fn scan_after_the_switch(store: &ProjectDb) {
    let mut scan = data(header(40, ScanMode::Full));
    scan.files = vec![scanned_file(40, 41, "crates/domain/src/access.rs", "h")];
    scan.symbols = vec![
        symbol(400, 41, SymbolKind::Method, NEW_NAME, None),
        symbol(401, 41, SymbolKind::Module, MODULE_NAME, None),
    ];
    scan.naming_rules = PACKAGES.to_owned();
    store.persist(scan).unwrap();
}

#[test]
fn the_items_of_a_review_follow_their_symbol_to_the_name_after_its_package() {
    let store = fresh();
    let symbol = method(OLD_NAME, &["int"]);
    let module = ItemTarget::Symbol(AnnotationTarget {
        kind: SymbolKind::Module,
        name: QualifiedName::new(MODULE_NAME).unwrap(),
        parameters: Vec::new(),
    });
    let items = vec![
        symbol.clone(),
        module.clone(),
        file("crates/domain/src/access.rs"),
    ];
    let made = store.create_review(&new_review("Names", items)).unwrap();
    let id = made.review.id;
    store
        .change_item(
            project(),
            id,
            &tick(symbol, Some(Seen::Symbol(baseline("c1")))),
        )
        .unwrap();
    scan_after_the_switch(&store);
    let read = store.review(project(), id).unwrap();
    let names: Vec<_> = read
        .items
        .iter()
        .map(|item| match &item.target {
            ItemTarget::Symbol(target) => target.name.to_string(),
            ItemTarget::File(path) => path.to_string(),
        })
        .collect();
    assert_eq!(
        names,
        [NEW_NAME, MODULE_NAME, "crates/domain/src/access.rs"],
        "the module and the file keep their name"
    );
    assert_eq!(read.items[0].state, ItemState::Checked, "the tick stays");
    assert_eq!(read.items[0].seen, Some(Seen::Symbol(baseline("c1"))));
}

#[test]
fn a_review_item_whose_new_name_is_taken_keeps_its_old_name() {
    let store = fresh();
    let items = vec![method(OLD_NAME, &["int"]), method(NEW_NAME, &["int"])];
    let made = store.create_review(&new_review("Clash", items)).unwrap();
    scan_after_the_switch(&store);
    let read = store.review(project(), made.review.id).unwrap();
    assert_eq!(read.items.len(), 2);
    let kept: Vec<_> = read
        .items
        .iter()
        .filter_map(|item| match &item.target {
            ItemTarget::Symbol(target) => Some(target.name.to_string()),
            ItemTarget::File(_) => None,
        })
        .collect();
    assert_eq!(kept, [OLD_NAME, NEW_NAME]);
}

#[cfg(test)]
fn cart_review() -> (
    ProjectDb,
    ItemTarget,
    codeskimr_application::ports::ReviewDetail,
) {
    let store = fresh();
    let target = method("Shop.Cart.Pay", &[]);
    let made = store
        .create_review(&new_review("Cart", vec![target.clone()]))
        .unwrap();
    (store, target, made)
}

#[cfg(test)]
fn followed(store: &ProjectDb) -> codeskimr_domain::Work {
    store
        .follow_work(
            project(),
            WorkKind::Branch,
            &WorkName::new("claude/cart").unwrap(),
            Timestamp(NOW),
        )
        .unwrap()
}

#[cfg(test)]
fn objection(reason: &str, content: &str) -> Objection {
    Objection {
        kind: ObjectionKind::MissingTest,
        reason: ObjectionReason::new(reason).unwrap(),
        seen: Some(Seen::Symbol(baseline(content))),
        author: None,
        created: Timestamp(NOW + 120),
    }
}

#[test]
fn a_review_keeps_the_work_it_follows_and_survives_the_work_row_going() {
    let store = fresh();
    let work = followed(&store);
    let mut new = new_review("Cart work", vec![file("a.txt")]);
    new.work = Some(ReviewWork {
        work: work.id,
        follows: true,
    });
    let made = store.create_review(&new).unwrap();
    assert_eq!(made.review.work, new.work);
    let plain = store
        .create_review(&new_review("Plain", vec![file("a.txt")]))
        .unwrap();
    assert_eq!(plain.review.work, None);
    assert_eq!(store.reviews(project()).unwrap()[1].work, new.work);
}

#[test]
fn an_objection_is_set_replaced_read_and_withdrawn_with_its_item() {
    let store = fresh();
    let target = method("Shop.Cart.Pay", &[]);
    let other = file("ci/build.yml");
    let made = store
        .create_review(&new_review("Cart", vec![target.clone(), other.clone()]))
        .unwrap();
    let id = made.review.id;
    store
        .object(project(), id, &target, &objection("no test", "h1"))
        .unwrap();
    store
        .object(project(), id, &target, &objection("still no test", "h2"))
        .unwrap();
    let found = store.objections(project(), id).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, target);
    assert_eq!(found[0].1, objection("still no test", "h2"));
    store
        .withdraw(project(), id, &target, Timestamp(NOW + 200))
        .unwrap();
    assert_eq!(store.objections(project(), id).unwrap().len(), 0);
}

#[test]
fn objecting_to_a_checked_item_opens_it_and_checking_takes_the_objection_away() {
    let (store, target, made) = cart_review();
    let id = made.review.id;
    let mut checked = tick(target.clone(), Some(Seen::Symbol(baseline("h1"))));
    checked.note = Some(codeskimr_domain::ReviewNote::new("looks fine").unwrap());
    store.change_item(project(), id, &checked).unwrap();
    store
        .object(project(), id, &target, &objection("no test", "h1"))
        .unwrap();
    let item = store.review(project(), id).unwrap().items.remove(0);
    assert_eq!(
        item.state,
        ItemState::Open,
        "one call opens the checked item"
    );
    assert!(item.seen.is_none() && item.checked_at.is_none());
    assert_eq!(item.note, checked.note, "the note stays");
    assert_eq!(store.objections(project(), id).unwrap().len(), 1);
    store.change_item(project(), id, &checked).unwrap();
    assert_eq!(
        store.objections(project(), id).unwrap().len(),
        0,
        "checking takes the objection away in the same call"
    );
    store
        .object(project(), id, &target, &objection("again", "h1"))
        .unwrap();
    let mut later = checked.clone();
    later.state = ItemState::Later;
    store.change_item(project(), id, &later).unwrap();
    assert_eq!(
        store.objections(project(), id).unwrap().len(),
        1,
        "later keeps it"
    );
}

#[test]
fn an_objection_to_an_unknown_item_or_review_is_refused_and_goes_with_the_review() {
    let (store, target, made) = cart_review();
    let id = made.review.id;
    let unknown = store.object(project(), id, &file("nope"), &objection("x", "h"));
    assert!(unknown.is_err());
    let missing = store.objections(project(), ReviewId::new(99));
    assert!(missing.is_err());
    store
        .object(project(), id, &target, &objection("x", "h"))
        .unwrap();
    store.delete_review(project(), id).unwrap();
    assert!(store.objections(project(), id).is_err());
}

#[test]
fn the_environment_hash_of_a_tick_is_kept_and_a_work_has_one_following_review() {
    let (store, target, made) = cart_review();
    let mut change = tick(target.clone(), Some(Seen::Symbol(baseline("h1"))));
    change.env = Some(ContentHash::new("callees").unwrap());
    store
        .change_item(project(), made.review.id, &change)
        .unwrap();
    let item = &store.review(project(), made.review.id).unwrap().items[0];
    assert_eq!(item.env, change.env);

    let work = followed(&store);
    let following = ReviewWork {
        work: work.id,
        follows: true,
    };
    let mut first = new_review("First", vec![target.clone()]);
    first.work = Some(following);
    store.create_review(&first).unwrap();
    let mut second = new_review("Second", vec![target]);
    second.work = Some(following);
    assert!(store.create_review(&second).is_err());
    second.work = Some(ReviewWork {
        follows: false,
        ..following
    });
    assert!(store.create_review(&second).is_ok());
}

#[test]
fn a_review_of_a_work_may_have_a_base_with_the_higher_number_but_no_target_equal_to_it() {
    let store = fresh();
    let work = followed(&store);
    // The fork point of a work is scanned after its first tip, so its snapshot has the higher number.
    let mut new = new_review("Cart work", vec![file("a.txt")]);
    new.scope.base = SnapshotId::new(30);
    new.scope.targets = vec![SnapshotId::new(20)];
    new.work = Some(ReviewWork {
        work: work.id,
        follows: true,
    });
    let made = store.create_review(&new).unwrap();
    let mut widened = wider(vec![]);
    widened.scope.base = SnapshotId::new(30);
    widened.scope.targets = vec![SnapshotId::new(20), SnapshotId::new(25)];
    store
        .change_scope(project(), made.review.id, &widened)
        .unwrap();
    widened.scope.targets = vec![SnapshotId::new(30)];
    let err = store
        .change_scope(project(), made.review.id, &widened)
        .unwrap_err();
    assert_eq!(code_of(&err), "RVW-101");
    // A review of snapshots stays strict: the same scope is refused without a work.
    let mut plain = new_review("Plain", vec![file("a.txt")]);
    plain.scope.base = SnapshotId::new(30);
    plain.scope.targets = vec![SnapshotId::new(20)];
    assert_eq!(
        code_of(&store.create_review(&plain).unwrap_err()),
        "RVW-101"
    );
}
