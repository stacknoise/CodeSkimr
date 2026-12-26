//! The read models: usage counts, quick search, type summary and the layer graph.

#[cfg(test)]
mod common;

use codeskimr_application::ports::{CodeIndex, ProjectRepository, ReferencePlaces, ReferenceSites};
use codeskimr_domain::{
    Confidence, MetricKind, ProjectId, Reference, ReferenceKind, RelativePath, SnapshotId,
    SymbolId, SymbolKind, SymbolName,
};
use common::{metric, project, reference, scanned, scanned_project, symbol};

const SNAPSHOT: SnapshotId = SnapshotId::new(10);

#[cfg(test)]
fn names(hits: &[codeskimr_storage::SearchHit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.name.as_str()).collect()
}

#[cfg(test)]
fn searchable() -> codeskimr_storage::ProjectDb {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Order", None),
        symbol(22, 11, SymbolKind::Class, "App.OrderService", None),
        symbol(23, 11, SymbolKind::Method, "App.Reorder", Some(22)),
        symbol(24, 11, SymbolKind::Method, "App.Other_x", None),
        symbol(25, 11, SymbolKind::Parameter, "App.order", None),
    ];
    scanned(&[], symbols, vec![], vec![])
}

#[test]
fn search_ranks_exact_then_prefix_then_substring_then_fuzzy() {
    let hits = searchable().search(SNAPSHOT, "order", 10).unwrap();
    assert_eq!(names(&hits), ["Order", "OrderService", "Reorder"]);
}

#[test]
fn search_with_a_double_colon_path_finds_rust_symbols() {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Function, "cli::run", None),
        symbol(22, 11, SymbolKind::Function, "server::run", None),
        symbol(23, 11, SymbolKind::Method, "a::b.c", None),
    ];
    let store = scanned(&[], symbols, vec![], vec![]);
    let qualified = |query: &str| {
        store
            .search(SNAPSHOT, query, 10)
            .unwrap()
            .iter()
            .map(|hit| hit.qualified_name.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(qualified("cli::run"), ["cli::run"]);
    assert_eq!(qualified("server::"), ["server::run"]);
    assert_eq!(qualified("run").len(), 2);
    assert_eq!(qualified("a::b.c"), ["a::b.c"]);
}

#[test]
fn a_hit_names_its_enclosing_symbol() {
    let hits = searchable().search(SNAPSHOT, "reorder", 10).unwrap();
    assert_eq!(hits[0].parent, Some(SymbolId::new(22)));
    let hits = searchable().search(SNAPSHOT, "orderservice", 10).unwrap();
    assert_eq!(hits[0].parent, None);
}

#[test]
fn search_matches_characters_in_order_and_ignores_case() {
    let hits = searchable().search(SNAPSHOT, "OSV", 10).unwrap();
    assert_eq!(names(&hits), ["OrderService"]);
}

#[test]
fn search_treats_like_wildcards_as_text_and_skips_parameters() {
    let store = searchable();
    assert_eq!(
        names(&store.search(SNAPSHOT, "_x", 10).unwrap()),
        ["Other_x"]
    );
    assert_eq!(store.search(SNAPSHOT, "%", 10).unwrap(), Vec::new());
    assert_eq!(store.search(SNAPSHOT, "", 10).unwrap(), Vec::new());
}

#[test]
fn search_respects_the_limit_and_returns_where_the_symbol_lives() {
    let hits = searchable().search(SNAPSHOT, "order", 1).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path.as_str(), "src/order.cs");
    assert_eq!(hits[0].kind, SymbolKind::Class);
    assert_eq!(hits[0].qualified_name.as_str(), "App.Order");
}

#[test]
fn equal_names_are_told_apart_by_symbol_id_when_the_limit_cuts_them_off() {
    let symbols = (21..=25)
        .rev()
        .map(|id| symbol(id, 11, SymbolKind::Method, &format!("App.C{id}.get"), None))
        .collect();
    let store = scanned(&[], symbols, vec![], vec![]);
    let hits = store.search(SNAPSHOT, "get", 3).unwrap();
    let ids: Vec<u64> = hits.iter().map(|hit| hit.symbol.get()).collect();
    assert_eq!(ids, [21, 22, 23]);
}

fn from_a_test(reference: Reference) -> Reference {
    Reference {
        kind: ReferenceKind::Test,
        ..reference
    }
}

fn probable(reference: Reference) -> Reference {
    Reference {
        confidence: Confidence::Probable,
        ..reference
    }
}

#[test]
fn usage_counts_count_references_per_target() {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Method, "App.A.Run", None),
        symbol(22, 11, SymbolKind::Method, "App.A.Stop", None),
    ];
    let references = vec![
        reference(31, 11, 21, 22),
        reference(32, 11, 21, 22),
        reference(33, 11, 22, 22),
        // References of kind `test` are not counted as usages (issue #430) ...
        from_a_test(reference(34, 11, 21, 22)),
    ];
    let store = scanned(&[], symbols, references, vec![]);
    assert_eq!(store.usage_count(SNAPSHOT, SymbolId::new(22)).unwrap(), 3);
    assert_eq!(store.usage_count(SNAPSHOT, SymbolId::new(21)).unwrap(), 0);
    // ... but the total of the snapshot is a count of what is stored.
    let latest = store.latest_snapshot(ProjectId::new(1)).unwrap().unwrap();
    assert_eq!(latest.stats.references, 4);
}

#[test]
fn type_summary_has_members_and_metrics_for_types_only() {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.A", None),
        symbol(22, 11, SymbolKind::Method, "App.A.Run", Some(21)),
        symbol(23, 11, SymbolKind::Method, "App.A.Stop", Some(21)),
    ];
    let metrics = vec![
        metric(21, MetricKind::Loc, 40.0),
        metric(21, MetricKind::MaintainabilityIndex, 61.5),
        metric(22, MetricKind::CyclomaticComplexity, 4.0),
        metric(23, MetricKind::CyclomaticComplexity, 9.0),
    ];
    let store = scanned(&[], symbols, vec![], metrics);
    let summary = store
        .type_summary(SNAPSHOT, SymbolId::new(21))
        .unwrap()
        .unwrap();
    assert_eq!(summary.members, 2);
    assert_eq!(summary.loc, Some(40.0));
    assert_eq!(summary.max_complexity, Some(9.0));
    assert_eq!(summary.maintainability, Some(61.5));
    assert!(
        store
            .type_summary(SNAPSHOT, SymbolId::new(22))
            .unwrap()
            .is_none()
    );
}

/// Three layers: Api, Core and Data, each with the namespace of its name below `App`.
#[cfg(test)]
fn demo_layers() -> [(&'static str, &'static [&'static str]); 3] {
    [
        ("Api", &["App.Api"][..]),
        ("Core", &["App.Core"]),
        ("Data", &["App.Data"]),
    ]
}

#[cfg(test)]
fn layered() -> codeskimr_storage::ProjectDb {
    let layers = demo_layers();
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(22, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(23, 11, SymbolKind::Class, "App.Data.Repo", None),
        symbol(24, 11, SymbolKind::Class, "App.Core.Helper", None),
        symbol(25, 11, SymbolKind::Class, "App.ApiExtras.Other", None),
    ];
    let references = vec![
        reference(31, 11, 21, 22),
        reference(32, 11, 21, 22),
        reference(33, 11, 22, 23),
        reference(34, 11, 23, 22),
        reference(35, 11, 22, 24),
        reference(36, 11, 25, 22),
        // A reference of kind `test` is no edge of the graph (issue #430).
        from_a_test(reference(37, 11, 22, 21)),
        // A reference that only probably points there is no edge either (issue #464).
        probable(reference(38, 11, 21, 23)),
    ];
    scanned(&layers, symbols, references, vec![])
}

#[test]
fn layer_graph_aggregates_references_between_layers() {
    let edges = layered().layer_edges(SNAPSHOT).unwrap();
    let shown: Vec<_> = edges
        .iter()
        .map(|edge| {
            (
                edge.from.as_str(),
                edge.to.as_str(),
                edge.count,
                edge.in_cycle,
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Api", "Core", 2, false),
            ("Core", "Data", 1, true),
            ("Data", "Core", 1, true)
        ],
        "same-layer, outside-layer, test and probable references are no edges"
    );
}

#[test]
fn project_without_layers_has_no_layer_graph() {
    let store = searchable();
    assert_eq!(store.layer_edges(SNAPSHOT).unwrap(), Vec::new());
}

#[test]
fn an_edge_against_the_allowed_directions_violates_the_layering() {
    use codeskimr_domain::LayerName;
    let name = |text: &str| LayerName::new(text).unwrap();
    let mut project = project(
        1,
        "/work/app",
        &[("Api", &["App.Api"]), ("Core", &["App.Core"])],
    );
    project.layers[0].may_use = Some(Vec::new());
    project.layers[1].may_use = Some(vec![name("Api")]);
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(22, 11, SymbolKind::Class, "App.Core.Service", None),
    ];
    let references = vec![reference(31, 11, 21, 22), reference(32, 11, 22, 21)];
    let store = scanned_project(&project, symbols, references, vec![]);
    let edges = store.layer_edges(SNAPSHOT).unwrap();
    let shown: Vec<_> = edges
        .iter()
        .map(|edge| (edge.from.as_str(), edge.to.as_str(), edge.violates_layering))
        .collect();
    assert_eq!(shown, [("Api", "Core", true), ("Core", "Api", false)]);
    let layers = store.project(ProjectId::new(1)).unwrap().layers;
    assert_eq!(
        layers[0].may_use,
        Some(Vec::new()),
        "an empty list stays a limit"
    );
    assert_eq!(layers[1].may_use, Some(vec![name("Api")]));
}

#[test]
fn a_layer_that_lists_the_root_gets_the_symbols_outside_every_namespace() {
    let project = project(
        1,
        "/work/app",
        &[("Loose", &["(root)"]), ("Core", &["App.Core"])],
    );
    let symbols = vec![
        symbol(20, 11, SymbolKind::Namespace, "App.Core", None),
        symbol(21, 11, SymbolKind::Class, "Loose", None),
        symbol(22, 11, SymbolKind::Class, "App.Core.Service", None),
    ];
    let references = vec![reference(31, 11, 21, 22), reference(32, 11, 21, 22)];
    let store = scanned_project(&project, symbols, references, vec![]);
    let edges = store.layer_edges(SNAPSHOT).unwrap();
    assert_eq!(edges.len(), 1);
    let edge = &edges[0];
    assert_eq!((edge.from.as_str(), edge.to.as_str()), ("Loose", "Core"));
    assert_eq!(edge.count, 2);
}

#[test]
fn a_layer_without_a_limit_never_violates() {
    let edges = layered().layer_edges(SNAPSHOT).unwrap();
    assert!(edges.iter().all(|edge| !edge.violates_layering));
}

#[test]
fn namespace_edges_leave_out_probable_and_test_references() {
    let symbols = vec![
        symbol(41, 11, SymbolKind::Namespace, "App.Api", None),
        symbol(42, 11, SymbolKind::Namespace, "App.Core", None),
        symbol(43, 11, SymbolKind::Namespace, "App.Data", None),
        symbol(44, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(45, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(46, 11, SymbolKind::Class, "App.Data.Repo", None),
    ];
    let references = vec![
        reference(51, 11, 44, 45),
        probable(reference(52, 11, 44, 46)),
        from_a_test(reference(53, 11, 45, 44)),
    ];
    let graph = scanned(&[], symbols, references, vec![])
        .namespace_graph(SNAPSHOT)
        .unwrap();
    let named = |index: usize| graph.namespaces[index].name.as_str().to_owned();
    let edges: Vec<_> = graph
        .edges
        .iter()
        .map(|edge| (named(edge.from), named(edge.to), edge.count))
        .collect();
    assert_eq!(edges, [("App.Api".to_owned(), "App.Core".to_owned(), 1)]);
}

#[test]
fn a_namespace_names_the_files_that_hold_its_symbols() {
    let symbols = vec![
        symbol(41, 11, SymbolKind::Namespace, "App.Api", None),
        symbol(44, 11, SymbolKind::Class, "App.Api.Controller", None),
    ];
    let store = scanned(&[], symbols, vec![], vec![]);
    let found = store
        .namespace_files(SNAPSHOT, &["App.Api".to_owned()])
        .unwrap();
    let listed: Vec<(&str, Vec<&str>)> = found
        .iter()
        .map(|one| {
            let paths = one.paths.iter().map(String::as_str).collect();
            (one.name.as_str(), paths)
        })
        .collect();
    assert_eq!(listed, [("App.Api", vec!["src/order.cs"])]);
}

#[test]
fn the_certain_references_of_a_file_come_with_both_names() {
    let file = RelativePath::new("src/order.cs").unwrap();
    let other = RelativePath::new("src/none.cs").unwrap();
    let sites = layered()
        .references_from(SNAPSHOT, &[file.clone(), other])
        .unwrap();
    let shown: Vec<_> = sites
        .iter()
        .map(|site| (site.path.as_str(), site.from.as_str(), site.to.as_str()))
        .collect();
    assert_eq!(shown.len(), 6, "test and probable references are left out");
    assert!(shown.contains(&("src/order.cs", "App.Api.Controller", "App.Core.Service")));
    assert!(shown.iter().all(|(path, _, _)| *path == file.as_str()));
}

#[test]
fn every_certain_reference_of_the_snapshot_comes_with_its_own_place() {
    let mut found = Vec::new();
    layered()
        .for_each_reference(SNAPSHOT, &mut |place| found.push(place))
        .unwrap();
    assert!(found.iter().all(|place| !place.path.as_str().is_empty()));
    let shown: Vec<_> = found
        .iter()
        .map(|place| (place.from.as_str(), place.to.as_str()))
        .collect();
    assert!(shown.contains(&("App.Api.Controller", "App.Core.Service")));
    let in_file: Vec<_> = found
        .iter()
        .filter(|place| place.path.as_str() == "src/order.cs")
        .collect();
    assert_eq!(
        in_file.len(),
        6,
        "test and probable references are left out"
    );
}

#[test]
fn the_candidates_of_one_place_come_next_to_each_other() {
    // Two referring symbols at the same range, two candidates each, ids interleaved: the rules
    // judge the candidates of one place together and rely on this order (ADR 0148).
    let symbols = vec![
        symbol(41, 11, SymbolKind::Namespace, "App.Api", None),
        symbol(44, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(47, 11, SymbolKind::Class, "App.Api.Other", None),
        symbol(45, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(46, 11, SymbolKind::Class, "App.Data.Repo", None),
    ];
    let references = vec![
        probable(reference(61, 11, 44, 45)),
        probable(reference(62, 11, 47, 45)),
        probable(reference(63, 11, 44, 46)),
        probable(reference(64, 11, 47, 46)),
    ];
    let mut found = Vec::new();
    scanned(&[], symbols, references, vec![])
        .for_each_uncertain_reference(SNAPSHOT, &mut |place| found.push(place))
        .unwrap();
    let froms: Vec<&str> = found.iter().map(|place| place.from.as_str()).collect();
    assert_eq!(
        froms,
        [
            "App.Api.Controller",
            "App.Api.Controller",
            "App.Api.Other",
            "App.Api.Other"
        ]
    );
}

#[test]
fn the_ambiguous_rows_are_the_probable_references_that_level_two_did_not_check() {
    let symbols = vec![
        symbol(44, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(41, 11, SymbolKind::Namespace, "App.Api", None),
        symbol(45, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(46, 11, SymbolKind::Class, "App.Data.Repo", None),
    ];
    let mut checked = probable(reference(63, 11, 44, 46));
    checked.verified = true;
    let references = vec![
        probable(reference(62, 11, 44, 46)),
        probable(reference(61, 11, 44, 45)),
        // Checked by level 2: no longer in doubt.
        checked,
        // Certain: not in doubt.
        reference(64, 11, 44, 45),
    ];
    let mut found = Vec::new();
    scanned(&[], symbols, references, vec![])
        .for_each_ambiguous_reference(SNAPSHOT, &mut |place| found.push(place))
        .unwrap();
    let targets: Vec<&str> = found.iter().map(|place| place.to.as_str()).collect();
    assert_eq!(targets, ["App.Core.Service", "App.Data.Repo"]);
}

#[test]
fn probable_references_between_layers_are_counted_per_place_and_apart_from_the_certain_ones() {
    let layers = demo_layers();
    let symbols = vec![
        symbol(27, 11, SymbolKind::Class, "App.Free.Util", None),
        symbol(24, 11, SymbolKind::Class, "App.Api.Own", None),
        symbol(21, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(22, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(26, 11, SymbolKind::Class, "App.Core.Other", None),
        symbol(23, 11, SymbolKind::Class, "App.Data.Repo", None),
    ];
    let at = |mut found: Reference, line: u32| {
        found.span = common::span(line);
        found
    };
    let references = vec![
        // One place with two candidates in the same layer: one dependency, not two.
        at(probable(reference(31, 11, 21, 22)), 3),
        at(probable(reference(32, 11, 21, 26)), 3),
        // A place with a candidate in the layer of the caller may be no dependency at all.
        at(probable(reference(33, 11, 21, 23)), 5),
        at(probable(reference(34, 11, 21, 24)), 5),
        // A certain reference is no probable one.
        at(reference(35, 11, 21, 23), 7),
        // A place with a candidate that no layer owns may be no dependency either.
        at(probable(reference(37, 11, 21, 22)), 11),
        at(probable(reference(38, 11, 21, 27)), 11),
        // A second place into the same layer.
        at(probable(reference(36, 11, 21, 22)), 9),
    ];
    let store = scanned(&layers, symbols, references, vec![]);
    let layers = common::project(1, "/work/app", &layers).layers;
    let found = store.probable_layer_edges(SNAPSHOT, &layers).unwrap();
    let shown: Vec<_> = found
        .iter()
        .map(|edge| (edge.from.as_str(), edge.to.as_str(), edge.places))
        .collect();
    assert_eq!(shown, [("Api", "Core", 2)]);
}

/// The dependencies of a namespace graph as pairs of names.
fn named_edges(graph: &codeskimr_domain::NamespaceGraph) -> Vec<(String, String)> {
    graph
        .edges
        .iter()
        .map(|edge| (graph.name_at(edge.from), graph.name_at(edge.to)))
        .collect()
}

#[test]
fn possible_namespace_graph_adds_the_places_that_lead_into_one_other_module() {
    let layers = demo_layers();
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Api.Controller", None),
        symbol(22, 11, SymbolKind::Class, "App.Core.Service", None),
        symbol(26, 11, SymbolKind::Class, "App.Core.Other", None),
        symbol(23, 11, SymbolKind::Class, "App.Data.Repo", None),
        symbol(24, 11, SymbolKind::Class, "App.Api.Own", None),
        symbol(41, 11, SymbolKind::Namespace, "App.Api", None),
        symbol(42, 11, SymbolKind::Namespace, "App.Core", None),
        symbol(43, 11, SymbolKind::Namespace, "App.Data", None),
    ];
    let at = |mut found: Reference, line: u32| {
        found.span = common::span(line);
        found
    };
    let references = vec![
        // Two candidates in one other module: a dependency whichever is meant.
        at(probable(reference(31, 11, 21, 22)), 3),
        at(probable(reference(32, 11, 21, 26)), 3),
        // A candidate in the module of the caller: it may be no dependency at all.
        at(probable(reference(33, 11, 22, 23)), 5),
        at(probable(reference(34, 11, 22, 22)), 5),
        // A certain one stays in both graphs.
        at(reference(35, 11, 23, 21), 7),
    ];
    let store = scanned(&layers, symbols, references, vec![]);
    let certain = named_edges(&store.namespace_graph(SNAPSHOT).unwrap());
    assert_eq!(certain, [("App.Data".to_owned(), "App.Api".to_owned())]);
    let mut possible = named_edges(&store.possible_namespace_graph(SNAPSHOT).unwrap());
    possible.sort();
    assert_eq!(
        possible,
        [
            ("App.Api".to_owned(), "App.Core".to_owned()),
            ("App.Data".to_owned(), "App.Api".to_owned())
        ]
    );
}

#[test]
fn file_links_count_certain_and_probable_references_but_no_test_or_same_file_ones() {
    use codeskimr_application::ports::SnapshotStore;
    let store = common::store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut scan = common::data(common::header(10, codeskimr_domain::ScanMode::Full));
    scan.files = vec![
        common::file(10, 11, "src/cost.rs", "h"),
        common::file(10, 12, "src/planner.rs", "h"),
        common::file(10, 13, "src/other.rs", "h"),
        common::file(10, 14, "src/test.rs", "h"),
    ];
    scan.symbols = vec![
        symbol(21, 11, SymbolKind::Function, "cost.price", None),
        symbol(22, 12, SymbolKind::Function, "planner.plan", None),
        symbol(23, 13, SymbolKind::Function, "other.run", None),
        symbol(24, 14, SymbolKind::Function, "test.check", None),
        symbol(25, 11, SymbolKind::Function, "cost.again", None),
    ];
    scan.references = vec![
        // The call from the planner to the price is only probable, and still a link.
        probable(reference(31, 12, 22, 21)),
        reference(32, 13, 23, 22),
        from_a_test(reference(33, 14, 24, 21)),
        reference(34, 11, 21, 25),
    ];
    store.persist(scan).unwrap();
    let links: Vec<_> = store
        .file_links(SNAPSHOT)
        .unwrap()
        .iter()
        .map(|edge| (edge.from.as_str().to_owned(), edge.to.as_str().to_owned()))
        .collect();
    assert_eq!(
        links,
        [
            ("src/other.rs".to_owned(), "src/planner.rs".to_owned()),
            ("src/planner.rs".to_owned(), "src/cost.rs".to_owned()),
        ]
    );
}

/// Two Rust packages: the module of a file keeps the path of the file in its name, what is inside
/// it is named after the package, and the first module uses a function of the second.
#[cfg(test)]
fn by_package(naming_rules: &str) -> codeskimr_storage::ProjectDb {
    let layers: [(&str, &[&str]); 2] = [("Api", &["shop_api"]), ("Core", &["shop_core"])];
    let named = |id, kind, qualified: &str, parent| {
        let mut found = symbol(id, 11, kind, qualified, parent);
        found.name = SymbolName::new(qualified.rsplit("::").next().unwrap()).unwrap();
        found
    };
    let symbols = vec![
        named(21, SymbolKind::Module, "crates::api::src::web", None),
        named(22, SymbolKind::Function, "shop_api::web::handle", Some(21)),
        named(23, SymbolKind::Module, "crates::core::src::order", None),
        named(
            24,
            SymbolKind::Function,
            "shop_core::order::place",
            Some(23),
        ),
    ];
    let references = vec![reference(31, 11, 21, 24)];
    common::scanned_with_rules(
        &project(1, "/work/app", &layers),
        naming_rules,
        symbols,
        references,
        vec![],
    )
}

#[test]
fn a_module_named_by_its_file_belongs_to_the_layer_of_its_package() {
    let edges = by_package("v1;packages=crates/api=shop_api")
        .layer_edges(SNAPSHOT)
        .unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].from.as_str(), "Api");
    assert_eq!(edges[0].to.as_str(), "Core");
    assert_eq!(edges[0].count, 1);
}

#[test]
fn without_package_names_a_module_keeps_its_own_name_for_the_layers() {
    let edges = by_package("v1").layer_edges(SNAPSHOT).unwrap();
    assert_eq!(edges.len(), 0);
}

#[test]
fn the_places_of_a_reference_name_the_module_after_its_package() {
    let places = |rules: &str| {
        let mut found = Vec::new();
        by_package(rules)
            .for_each_reference(SNAPSHOT, &mut |place| {
                found.push((place.from.to_string(), place.to.to_string()));
            })
            .unwrap();
        found
    };
    assert_eq!(
        places("v1;packages=crates/api=shop_api"),
        [(
            "shop_api::web".to_owned(),
            "shop_core::order::place".to_owned()
        )]
    );
    assert_eq!(
        places("v1"),
        [(
            "crates::api::src::web".to_owned(),
            "shop_core::order::place".to_owned()
        )]
    );
}

/// The ids of the symbols of the layered fixture (1 to 30), as candidates.
#[cfg(test)]
fn every_symbol() -> Vec<codeskimr_domain::SymbolId> {
    (1..=30).map(codeskimr_domain::SymbolId::new).collect()
}

#[cfg(test)]
fn pair(from: &str, to: &str) -> (codeskimr_domain::LayerName, codeskimr_domain::LayerName) {
    let name = |text: &str| codeskimr_domain::LayerName::new(text).unwrap();
    (name(from), name(to))
}

#[test]
fn the_symbols_that_carry_a_pair_of_layers_are_those_with_a_certain_reference_across_it() {
    let store = layered();
    let ids = |pairs: &[(&str, &str)]| {
        let pairs: Vec<_> = pairs.iter().map(|(from, to)| pair(from, to)).collect();
        let mut found: Vec<u64> = store
            .layer_breakers(SNAPSHOT, &pairs, &every_symbol())
            .unwrap()
            .iter()
            .map(|id| id.get())
            .collect();
        found.sort_unstable();
        found
    };
    assert_eq!(
        ids(&[("Api", "Core")]),
        [21],
        "the controller, not the test or probable ones"
    );
    assert_eq!(ids(&[("Core", "Data")]), [22]);
    assert_eq!(ids(&[("Core", "Data"), ("Data", "Core")]), [22, 23]);
    assert_eq!(ids(&[("Data", "Api")]), Vec::<u64>::new());
    assert_eq!(
        ids(&[("Gone", "Core")]),
        Vec::<u64>::new(),
        "a layer the project lost"
    );
    assert_eq!(ids(&[]), Vec::<u64>::new());
}

#[test]
fn only_the_candidates_are_asked_about_their_references() {
    let store = layered();
    let pairs = [pair("Core", "Data"), pair("Data", "Core")];
    let ask = |candidates: &[u64]| {
        let candidates: Vec<_> = candidates
            .iter()
            .map(|id| codeskimr_domain::SymbolId::new(*id))
            .collect();
        let mut found: Vec<u64> = store
            .layer_breakers(SNAPSHOT, &pairs, &candidates)
            .unwrap()
            .iter()
            .map(|id| id.get())
            .collect();
        found.sort_unstable();
        found
    };
    assert_eq!(ask(&[22]), [22]);
    assert_eq!(ask(&[23, 1]), [23]);
    assert_eq!(ask(&[1, 2]), Vec::<u64>::new());
    assert_eq!(ask(&[]), Vec::<u64>::new());
}

#[test]
fn the_symbols_of_many_names_come_from_one_lookup_and_the_lowest_id_of_a_name_wins() {
    let symbols = vec![
        symbol(52, 11, SymbolKind::Method, "App.Core.Twin", None),
        symbol(51, 11, SymbolKind::Class, "App.Core.Twin", None),
        symbol(53, 11, SymbolKind::Class, "App.Data.Repo", None),
    ];
    let names = ["App.Core.Twin", "App.Data.Repo", "App.Unknown"]
        .map(|name| codeskimr_domain::QualifiedName::new(name).unwrap());
    let found = scanned(&[], symbols, vec![], vec![])
        .symbols_by_name(SNAPSHOT, &names)
        .unwrap();
    assert_eq!(found.len(), 2);
    let (id, kind) = found["App.Core.Twin"];
    assert_eq!((id.get(), kind), (51, SymbolKind::Class));
    assert_eq!(found["App.Data.Repo"].0.get(), 53);
}
