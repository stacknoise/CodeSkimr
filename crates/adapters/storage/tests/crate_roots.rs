//! The root modules of the packages of a workspace and the imports that point to them (ADR 0136).

#[cfg(test)]
mod common;

use codeskimr_application::ports::{CrateRoot, SnapshotStore};
use codeskimr_domain::{ReferenceKind, ScanMode, SnapshotId, SymbolId, SymbolKind};
use common::{data, file, header, reference, registered_store, symbol};

/// Two files: `ui/src/lib.rs` with a function that imports twice and `core/src/lib.rs` with the
/// root module of the package `demo_core`. One import points to that module, one to the function.
#[cfg(test)]
fn scan() -> codeskimr_application::ports::SnapshotData {
    let mut scan = data(header(10, ScanMode::Full));
    scan.files = vec![
        file(10, 11, "ui/src/lib.rs", "hu"),
        file(10, 12, "core/src/lib.rs", "hc"),
    ];
    scan.symbols = vec![
        symbol(21, 11, SymbolKind::Function, "ui.src.lib.show", None),
        symbol(22, 12, SymbolKind::Module, "core.src.lib", None),
        symbol(23, 12, SymbolKind::Function, "core.src.lib.make", Some(22)),
    ];
    let mut to_root = reference(31, 11, 21, 22);
    to_root.kind = ReferenceKind::Import;
    let mut second = reference(32, 11, 21, 22);
    second.kind = ReferenceKind::Import;
    let mut to_item = reference(33, 11, 21, 23);
    to_item.kind = ReferenceKind::Import;
    scan.references = vec![to_root, second, to_item, reference(34, 11, 21, 23)];
    scan
}

#[test]
fn imports_that_point_to_a_root_module_are_counted_per_package() {
    let store = registered_store();
    let stored = store.persist(scan()).unwrap();
    let roots = [CrateRoot {
        name: "demo_core".to_owned(),
        module: SymbolId::new(22),
    }];
    store.save_crate_roots(stored.id, &roots).unwrap();
    let uses = store.crate_uses(stored.id).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].name, "demo_core");
    assert_eq!(uses[0].module, "core.src.lib");
    assert_eq!(uses[0].places, 2);
}

#[test]
fn saving_the_roots_again_replaces_them_and_a_snapshot_without_roots_has_no_uses() {
    let store = registered_store();
    let stored = store.persist(scan()).unwrap();
    assert_eq!(store.crate_uses(stored.id).unwrap().len(), 0);
    let root = |name: &str| CrateRoot {
        name: name.to_owned(),
        module: SymbolId::new(22),
    };
    store.save_crate_roots(stored.id, &[root("first")]).unwrap();
    store
        .save_crate_roots(stored.id, &[root("second")])
        .unwrap();
    let names: Vec<String> = store
        .crate_uses(stored.id)
        .unwrap()
        .into_iter()
        .map(|used| used.name)
        .collect();
    assert_eq!(names, ["second"]);
    assert_eq!(store.crate_uses(SnapshotId::new(999)).unwrap().len(), 0);
}
