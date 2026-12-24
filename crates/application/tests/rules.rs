//! The architecture rules (ADR 0104 to 0107): evaluation against stored references and the held
//! state.

use codeskimr_application::config::{Config, ConfigLayer, LayerSource, Rules};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ReferencePlace, ReferencePlaces};
use codeskimr_application::rules::{Baseline, RuleKind, evaluate, evaluate_covered, report};
use codeskimr_domain::Position;
use codeskimr_domain::{
    Layer, LayerName, NamespaceEdge, NamespaceGraph, NamespaceNode, QualifiedName, RelativePath,
    SnapshotId, Span,
};

const SNAPSHOT: SnapshotId = SnapshotId::new(1);

/// The certain references, the namespaces and the references the resolver was not sure about.
struct Fake(Vec<ReferencePlace>, NamespaceGraph, Vec<ReferencePlace>);

/// A fake store with the references and no namespaces.
fn fake(places: Vec<ReferencePlace>) -> Fake {
    Fake(places, NamespaceGraph::default(), Vec::new())
}

impl ReferencePlaces for Fake {
    fn for_each_uncertain_reference(
        &self,
        _snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.2.iter().cloned().for_each(visit);
        Ok(())
    }

    fn namespaces(&self, _snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Ok(self.1.clone())
    }

    fn for_each_reference(
        &self,
        _snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.0.iter().cloned().for_each(visit);
        Ok(())
    }
}

fn place(path: &str, line: u32, from: &str, to: &str) -> ReferencePlace {
    let at = Position { line, column: 4 };
    ReferencePlace {
        path: RelativePath::new(path).unwrap_or_else(|e| unreachable!("{e:?}")),
        span: Span::new(at, at).unwrap_or_else(|e| unreachable!("{e:?}")),
        from: QualifiedName::new(from).unwrap_or_else(|e| unreachable!("{e:?}")),
        to: QualifiedName::new(to).unwrap_or_else(|e| unreachable!("{e:?}")),
    }
}

fn rules(text: &str) -> Rules {
    let layer =
        ConfigLayer::parse(LayerSource::Project, text).unwrap_or_else(|e| unreachable!("{e:?}"));
    Config::resolve(&[layer])
        .unwrap_or_else(|e| unreachable!("{e:?}"))
        .rules
}

const PROJECT: &str = "[[rules.forbid]]\nfrom = \"Shop.Reports\"\nto = \"Shop.Checkout\"\n\n[[rules.public_api]]\nmodule = \"Shop.Data\"\ninternal = [\"Shop.Data.Internal\"]\n";

fn references() -> Fake {
    fake(vec![
        place(
            "Reports/A.cs",
            3,
            "Shop.Reports.A.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place(
            "Reports/A.cs",
            9,
            "Shop.Reports.A.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place(
            "Reports/A.cs",
            12,
            "Shop.Reports.A.Run",
            "Shop.Data.OrderRepository.Get",
        ),
        place(
            "Api/C.cs",
            5,
            "Shop.Api.C.Get",
            "Shop.Data.Internal.Cache.Read",
        ),
        place(
            "Data/R.cs",
            7,
            "Shop.Data.OrderRepository.Get",
            "Shop.Data.Internal.Cache.Read",
        ),
        place(
            "Reports/B.cs",
            1,
            "Shop.ReportsX.B.Run",
            "Shop.Checkout.Cart.Total",
        ),
    ])
}

#[test]
fn a_forbidden_use_is_one_violation_with_every_place() {
    let outcomes = evaluate(&rules(PROJECT), &[], &references(), SNAPSHOT).unwrap();
    let forbid = &outcomes[0];
    assert_eq!(forbid.id, "forbid:Shop.Reports>Shop.Checkout");
    assert_eq!(forbid.kind, RuleKind::Forbid);
    let [violation] = forbid.violations.as_slice() else {
        panic!("one violation, found {}", forbid.violations.len());
    };
    assert_eq!(violation.from.as_str(), "Shop.Reports.A.Run");
    let lines: Vec<u32> = violation
        .places
        .iter()
        .map(|p| p.span.start().line)
        .collect();
    assert_eq!(lines, [3, 9]);
}

#[test]
fn the_report_can_be_cut_to_the_violations_in_some_files() {
    let mut cut = report(&rules(PROJECT), &[], None, &references(), SNAPSHOT).unwrap();
    assert_eq!(cut.new_violations(), 2);
    cut.retain_files(&std::collections::BTreeSet::from(["Api/C.cs".to_owned()]));
    assert_eq!(cut.new_violations(), 1);
    assert_eq!(cut.outcomes[0].violations.len(), 0);
    cut.retain_files(&std::collections::BTreeSet::new());
    assert_eq!(cut.new_violations(), 0);
}

const ABAP_RULE: &str = "[[rules.forbid]]\nfrom = \"zreports\"\nto = \"zorders.zdata\"\n";

#[test]
fn a_rule_names_abap_packages_and_finds_the_objects_below_them() {
    let places = fake(vec![
        place(
            "src/zreports/zcl_a.clas.abap",
            4,
            "zreports.zsub::zcl_a=>run",
            "zorders.zdata::zcl_cart=>total",
        ),
        place(
            "src/zreports/zcl_b.clas.abap",
            6,
            "zreports::zcl_b=>run",
            "zorders::zcl_cart=>total",
        ),
        place(
            "src/zreportsx/zcl_c.clas.abap",
            2,
            "zreportsx::zcl_c=>run",
            "zorders.zdata::zcl_cart=>total",
        ),
    ]);
    let outcomes = evaluate(&rules(ABAP_RULE), &[], &places, SNAPSHOT).unwrap();
    let found: Vec<_> = outcomes[0]
        .violations
        .iter()
        .map(|v| v.from.as_str())
        .collect();
    assert_eq!(found, ["zreports.zsub::zcl_a=>run"]);
}

#[test]
fn the_inside_of_a_module_is_closed_to_others_but_open_to_the_module_itself() {
    let outcomes = evaluate(&rules(PROJECT), &[], &references(), SNAPSHOT).unwrap();
    let api = &outcomes[1];
    assert_eq!(api.id, "public_api:Shop.Data");
    let found: Vec<_> = api.violations.iter().map(|v| v.from.as_str()).collect();
    assert_eq!(found, ["Shop.Api.C.Get"]);
}

#[test]
fn a_rule_without_violation_is_in_the_answer_with_an_empty_list() {
    let outcomes = evaluate(&rules(PROJECT), &[], &fake(Vec::new()), SNAPSHOT).unwrap();
    assert_eq!(outcomes.len(), 2);
    assert_eq!(
        outcomes.iter().map(|o| o.violations.len()).sum::<usize>(),
        0
    );
}

#[test]
fn holding_the_state_makes_the_violations_old_and_new_ones_stay_new() {
    let held = evaluate(&rules(PROJECT), &[], &references(), SNAPSHOT).unwrap();
    let baseline = Baseline::holding("2026-11-26", &held);
    assert_eq!(baseline.entries.len(), 2);
    let text = baseline.to_text().unwrap();
    let baseline = Baseline::parse(&text).unwrap();

    let mut more = references().0;
    more.push(place(
        "Reports/A.cs",
        40,
        "Shop.Reports.A.Other",
        "Shop.Checkout.Cart.Pay",
    ));
    let judged = baseline.judge(evaluate(&rules(PROJECT), &[], &fake(more), SNAPSHOT).unwrap());
    let forbid = &judged.outcomes[0];
    assert_eq!(forbid.violations.len(), 2);
    assert_eq!(forbid.new_violations(), 1);
    assert_eq!(judged.resolved.len(), 0);
}

#[test]
fn a_held_violation_that_is_gone_is_listed_as_resolved() {
    let held = evaluate(&rules(PROJECT), &[], &references(), SNAPSHOT).unwrap();
    let baseline = Baseline::holding("2026-11-26", &held);
    let judged =
        baseline.judge(evaluate(&rules(PROJECT), &[], &fake(Vec::new()), SNAPSHOT).unwrap());
    assert_eq!(judged.resolved.len(), 2);
}

#[test]
fn a_broken_held_state_is_refused() {
    assert!(Baseline::parse("held_on = [").is_err());
    assert!(Baseline::parse("held_on = \"x\"\nunknown = 1\n").is_err());
}

fn layer(name: &str, namespace: &str, may_use: Option<&[&str]>) -> Layer {
    Layer {
        name: LayerName::new(name).unwrap_or_else(|e| unreachable!("{e:?}")),
        namespaces: vec![QualifiedName::new(namespace).unwrap_or_else(|e| unreachable!("{e:?}"))],
        may_use: may_use.map(|names| {
            names
                .iter()
                .map(|n| LayerName::new(*n).unwrap_or_else(|e| unreachable!("{e:?}")))
                .collect()
        }),
        level: None,
    }
}

#[test]
fn the_layer_rule_comes_first_and_a_reference_against_the_direction_is_a_violation() {
    let layers = [
        layer("Api", "Shop.Api", Some(&["Data"])),
        layer("Data", "Shop.Data", Some(&[])),
    ];
    let outcomes = evaluate(&rules(PROJECT), &layers, &references(), SNAPSHOT).unwrap();
    assert_eq!(outcomes.len(), 3, "layers, forbid, public_api");
    let layered = &outcomes[0];
    assert_eq!(layered.id, "layers");
    assert_eq!(layered.kind, RuleKind::Layers);
    assert!(
        layered.violations.is_empty(),
        "Api may use Data; Data uses itself"
    );
    let reversed = [
        layer("Api", "Shop.Api", Some(&[])),
        layer("Data", "Shop.Data", None),
    ];
    let outcomes = evaluate(&rules(PROJECT), &reversed, &references(), SNAPSHOT).unwrap();
    let found: Vec<_> = outcomes[0]
        .violations
        .iter()
        .map(|v| v.to.as_str())
        .collect();
    assert_eq!(found, ["Shop.Data.Internal.Cache.Read"]);
}

#[test]
fn layers_without_a_limit_are_no_rule() {
    let layers = [
        layer("Api", "Shop.Api", None),
        layer("Data", "Shop.Data", None),
    ];
    let outcomes = evaluate(&rules(PROJECT), &layers, &references(), SNAPSHOT).unwrap();
    assert_eq!(outcomes.len(), 2);
}

fn namespaces(names: &[&str], edges: &[(usize, usize, u32)]) -> NamespaceGraph {
    NamespaceGraph {
        namespaces: names
            .iter()
            .map(|name| {
                NamespaceNode::counted(
                    QualifiedName::new(*name).unwrap_or_else(|e| unreachable!("{e:?}")),
                    1,
                    1,
                )
            })
            .collect(),
        edges: edges
            .iter()
            .map(|&(from, to, count)| NamespaceEdge { from, to, count })
            .collect(),
    }
}

const CYCLES: &str = "[rules]\ncycles = \"deny\"\n";

/// Shop.Api -> Shop.Data (2 references) and Shop.Data -> Shop.Api (1), plus Shop.Cart on its own.
fn ring_store() -> Fake {
    Fake(
        vec![
            place("Api/A.cs", 3, "Shop.Api.A.Get", "Shop.Data.R.Load"),
            place("Api/A.cs", 8, "Shop.Api.A.Get", "Shop.Data.R.Save"),
            place("Data/R.cs", 5, "Shop.Data.R.Load", "Shop.Api.A.Get"),
            place("Cart/C.cs", 1, "Shop.Cart.C.Run", "Shop.Api.A.Get"),
        ],
        namespaces(
            &["Shop.Api", "Shop.Cart", "Shop.Data"],
            &[(0, 2, 2), (1, 0, 1), (2, 0, 1)],
        ),
        Vec::new(),
    )
}

#[test]
fn a_ring_of_modules_is_one_violation_with_the_places_of_its_weakest_edge() {
    let outcomes = evaluate(&rules(CYCLES), &[], &ring_store(), SNAPSHOT).unwrap();
    let [cycles] = outcomes.as_slice() else {
        panic!("one rule, found {}", outcomes.len());
    };
    assert_eq!(cycles.id, "cycles");
    assert_eq!(cycles.kind, RuleKind::Cycles);
    let [violation] = cycles.violations.as_slice() else {
        panic!("one ring, found {}", cycles.violations.len());
    };
    let ring = violation.ring.as_ref().unwrap();
    let names = |list: &[QualifiedName]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(names(&ring.modules), ["Shop.Api", "Shop.Data"]);
    assert_eq!(names(&ring.chain), ["Shop.Data", "Shop.Api", "Shop.Data"]);
    assert_eq!((ring.weakest_count, ring.resolution_edges), (1, 1));
    assert_eq!(violation.from.as_str(), "Shop.Data");
    assert_eq!(violation.to.as_str(), "Shop.Api");
    let lines: Vec<u32> = violation
        .places
        .iter()
        .map(|p| p.span.start().line)
        .collect();
    assert_eq!(lines, [5]);
}

#[test]
fn the_cycle_rule_is_silent_when_it_is_off_and_kept_without_a_ring() {
    assert_eq!(
        evaluate(&rules(""), &[], &ring_store(), SNAPSHOT)
            .unwrap()
            .len(),
        0
    );
    let acyclic = Fake(
        Vec::new(),
        namespaces(&["A", "B"], &[(0, 1, 3)]),
        Vec::new(),
    );
    let outcomes = evaluate(&rules(CYCLES), &[], &acyclic, SNAPSHOT).unwrap();
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].violations.len(), 0);
}

#[test]
fn a_ring_is_held_by_its_sorted_modules_and_a_bigger_ring_is_new() {
    let held = evaluate(&rules(CYCLES), &[], &ring_store(), SNAPSHOT).unwrap();
    let baseline = Baseline::holding("2026-11-26", &held);
    assert_eq!(baseline.entries.len(), 1);
    assert_eq!(baseline.entries[0].from, "Shop.Api,Shop.Data");
    let baseline = Baseline::parse(&baseline.to_text().unwrap()).unwrap();
    let same = baseline.judge(evaluate(&rules(CYCLES), &[], &ring_store(), SNAPSHOT).unwrap());
    assert_eq!(same.outcomes[0].new_violations(), 0);

    let mut bigger = ring_store();
    bigger.1 = namespaces(
        &["Shop.Api", "Shop.Cart", "Shop.Data"],
        &[(0, 2, 2), (1, 0, 1), (2, 0, 1), (0, 1, 1)],
    );
    let grown = baseline.judge(evaluate(&rules(CYCLES), &[], &bigger, SNAPSHOT).unwrap());
    assert_eq!(grown.outcomes[0].new_violations(), 1);
    assert_eq!(grown.resolved.len(), 1);
}

#[test]
fn the_identity_of_a_ring_is_sorted_by_name_whatever_the_order_of_the_graph() {
    let store = Fake(
        Vec::new(),
        namespaces(
            &["Shop.Data", "Shop.Cart", "Shop.Api"],
            &[(0, 2, 2), (2, 0, 1)],
        ),
        Vec::new(),
    );
    let held = evaluate(&rules(CYCLES), &[], &store, SNAPSHOT).unwrap();
    let baseline = Baseline::holding("2026-11-26", &held);
    assert_eq!(baseline.entries[0].from, "Shop.Api,Shop.Data");
}

#[test]
fn a_ring_of_three_modules_has_a_chain_that_closes_after_every_module() {
    let store = Fake(
        Vec::new(),
        namespaces(&["A", "B", "C"], &[(0, 1, 3), (1, 2, 2), (2, 0, 1)]),
        Vec::new(),
    );
    let outcomes = evaluate(&rules(CYCLES), &[], &store, SNAPSHOT).unwrap();
    let ring = outcomes[0].violations[0].ring.as_ref().unwrap();
    let chain: Vec<&str> = ring.chain.iter().map(QualifiedName::as_str).collect();
    assert_eq!(chain, ["C", "A", "B", "C"]);
}

/// Counts how often the references are walked, and says which naming rules the scan used.
struct Counting(Fake, std::sync::atomic::AtomicUsize, Option<&'static str>);

impl ReferencePlaces for Counting {
    fn for_each_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.0.for_each_reference(snapshot, visit)
    }

    fn for_each_uncertain_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.0.for_each_uncertain_reference(snapshot, visit)
    }

    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.0.namespaces(snapshot)
    }

    fn naming_rules(&self, _snapshot: SnapshotId) -> Result<Option<String>, CodedError> {
        Ok(self.2.map(str::to_owned))
    }
}

#[test]
fn the_references_are_walked_once_for_the_cycle_rule_and_the_others_together() {
    let both = format!("{CYCLES}{PROJECT}");
    let store = Counting(ring_store(), std::sync::atomic::AtomicUsize::new(0), None);
    let outcomes = evaluate(&rules(&both), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(store.1.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(outcomes.len(), 3);
    assert_eq!(outcomes[0].violations[0].places.len(), 1);
}

#[test]
fn the_references_are_not_walked_when_there_is_no_rule_to_judge() {
    let store = Counting(ring_store(), std::sync::atomic::AtomicUsize::new(0), None);
    let outcomes = evaluate(&rules(""), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(store.1.load(std::sync::atomic::Ordering::Relaxed), 0);
    assert_eq!(outcomes, Vec::new());
}

#[test]
fn the_layers_come_before_the_cycles_and_the_rules_of_the_project_file() {
    let layers = [
        layer("Api", "Shop.Api", Some(&["Data"])),
        layer("Data", "Shop.Data", None),
    ];
    let text = format!("{CYCLES}\n{PROJECT}");
    let outcomes = evaluate(&rules(&text), &layers, &ring_store(), SNAPSHOT).unwrap();
    let ids: Vec<&str> = outcomes.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "layers",
            "cycles",
            "forbid:Shop.Reports>Shop.Checkout",
            "public_api:Shop.Data"
        ]
    );
}

#[test]
fn uncertain_references_are_counted_and_the_ones_that_would_break_a_rule_are_listed_apart() {
    let mut store = references();
    store.2 = vec![
        place(
            "Reports/D.cs",
            2,
            "Shop.Reports.D.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place("Reports/D.cs", 8, "Shop.Reports.D.Run", "Shop.Other.Thing"),
    ];
    let covered = evaluate_covered(&rules(PROJECT), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(covered.coverage.checked, 6);
    assert_eq!(covered.coverage.uncertain, 2);
    assert_eq!(covered.coverage.possible, 1);
    // The certain result is what `evaluate` gives; the possible one never joins it.
    let certain = evaluate(&rules(PROJECT), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(covered.outcomes, certain);
    assert_eq!(covered.possible.len(), 1);
    assert_eq!(covered.possible[0].kind, RuleKind::Forbid);
    let found = &covered.possible[0].violations[0];
    assert_eq!(found.from.as_str(), "Shop.Reports.D.Run");
    assert_eq!(found.places.len(), 1);
}

#[test]
fn each_rule_counts_the_references_it_is_about_certain_and_uncertain() {
    let mut store = references();
    store.2 = vec![
        place(
            "Reports/D.cs",
            2,
            "Shop.Reports.D.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place("Data/X.cs", 8, "Shop.Data.X.Run", "Shop.Other.Thing"),
    ];
    let covered = evaluate_covered(
        &rules(&format!("{CYCLES}\n{PROJECT}")),
        &[],
        &store,
        SNAPSHOT,
    )
    .unwrap();
    let share = |id: &str| {
        let found = covered.by_rule.iter().find(|rule| rule.id == id);
        found.map(|rule| (rule.checked, rule.uncertain)).unwrap()
    };
    // The forbid rule is about what Shop.Reports refers to, the public API about what leaves
    // Shop.Data's neighbours, the cycle rule about everything.
    let forbid = share("forbid:Shop.Reports>Shop.Checkout");
    assert!(forbid.0 > 0);
    assert_eq!(forbid.1, 1);
    assert_eq!(share("public_api:Shop.Data").1, 1);
    let cycles = share("cycles");
    assert_eq!(
        cycles,
        (covered.coverage.checked, covered.coverage.uncertain)
    );
}

#[test]
fn without_uncertain_references_the_coverage_has_nothing_left_out() {
    let covered = evaluate_covered(&rules(PROJECT), &[], &references(), SNAPSHOT).unwrap();
    assert_eq!(covered.coverage.uncertain, 0);
    assert_eq!(covered.possible.len(), 0);
}

#[test]
fn a_name_with_an_allowed_candidate_is_narrowed_and_not_a_possible_violation() {
    let mut store = references();
    // One occurrence, two candidates: one breaks the rule, one does not (a name that also fits
    // a type of the own module).
    store.2 = vec![
        place(
            "Reports/E.cs",
            4,
            "Shop.Reports.E.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place(
            "Reports/E.cs",
            4,
            "Shop.Reports.E.Run",
            "Shop.Reports.Own.Total",
        ),
        // Another occurrence where every candidate breaks the rule.
        place(
            "Reports/E.cs",
            9,
            "Shop.Reports.E.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place(
            "Reports/E.cs",
            9,
            "Shop.Reports.E.Run",
            "Shop.Checkout.Order.Total",
        ),
    ];
    let covered = evaluate_covered(&rules(PROJECT), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(covered.coverage.uncertain, 4);
    assert_eq!(covered.coverage.narrowed, 1);
    assert_eq!(covered.coverage.possible, 2);
    let places: usize = covered.possible[0]
        .violations
        .iter()
        .map(|found| found.places.len())
        .sum();
    assert_eq!(places, 2);
}

#[test]
fn two_places_at_the_same_range_with_different_callers_are_judged_apart() {
    let mut store = references();
    store.2 = vec![
        place(
            "Reports/F.cs",
            4,
            "Shop.Reports.F.Run",
            "Shop.Checkout.Cart.Total",
        ),
        place(
            "Reports/F.cs",
            4,
            "Shop.Reports.F.Run",
            "Shop.Reports.Own.Total",
        ),
        place(
            "Reports/F.cs",
            4,
            "Shop.Reports.G.Run",
            "Shop.Checkout.Cart.Total",
        ),
    ];
    let covered = evaluate_covered(&rules(PROJECT), &[], &store, SNAPSHOT).unwrap();
    assert_eq!(covered.coverage.narrowed, 1);
    assert_eq!(covered.coverage.possible, 1);
    assert_eq!(
        covered.possible[0].violations[0].from.as_str(),
        "Shop.Reports.G.Run"
    );
}

/// The outcomes for a reference from a root symbol into `Shop.Data`, judged against `layers`.
fn root_outcomes(layers: &[Layer]) -> Vec<codeskimr_application::rules::Outcome> {
    let mut store = fake(vec![place("run.abap", 3, "Run", "Shop.Data.Cache.Read")]);
    store.1 = namespaces(&["(root)", "Shop.Data"], &[(0, 1, 1)]);
    evaluate(&rules(""), layers, &store, SNAPSHOT).unwrap_or_else(|e| unreachable!("{e:?}"))
}

#[test]
fn a_layer_that_lists_the_root_judges_the_symbols_outside_every_namespace() {
    let layers = [
        layer("Loose", "(root)", Some(&[])),
        layer("Data", "Shop.Data", None),
    ];
    let outcomes = root_outcomes(&layers);
    let found: Vec<_> = outcomes[0]
        .violations
        .iter()
        .map(|v| (v.from.as_str(), v.to.as_str()))
        .collect();
    assert_eq!(found, [("Run", "Shop.Data.Cache.Read")]);
}

#[test]
fn a_root_symbol_belongs_to_no_layer_when_no_layer_lists_the_root() {
    let layers = [
        layer("Api", "Shop.Api", Some(&[])),
        layer("Data", "Shop.Data", None),
    ];
    assert_eq!(root_outcomes(&layers)[0].violations.len(), 0);
}

#[test]
fn a_state_held_with_folder_names_still_holds_after_the_names_start_with_the_package() {
    const PACKAGES: &str = "v1;packages=crates/reports=shop_reports,crates/checkout=shop_checkout";
    let old = "[[rules.forbid]]\nfrom = \"crates::reports\"\nto = \"crates::checkout\"\n";
    let held = evaluate(
        &rules(old),
        &[],
        &fake(vec![place(
            "crates/reports/src/a.rs",
            3,
            "crates::reports::a::run",
            "crates::checkout::cart::total",
        )]),
        SNAPSHOT,
    )
    .unwrap();
    let baseline = Baseline::holding("2026-12-24", &held);
    let now = "[[rules.forbid]]\nfrom = \"shop_reports\"\nto = \"shop_checkout\"\n";
    let store = Counting(
        fake(vec![place(
            "crates/reports/src/a.rs",
            3,
            "shop_reports::a::run",
            "shop_checkout::cart::total",
        )]),
        std::sync::atomic::AtomicUsize::new(0),
        Some(PACKAGES),
    );
    let judged = report(&rules(now), &[], Some(&baseline), &store, SNAPSHOT).unwrap();
    assert_eq!(judged.outcomes[0].violations.len(), 1);
    assert_eq!(judged.outcomes[0].new_violations(), 0);
    assert_eq!(judged.resolved.len(), 0);
}
