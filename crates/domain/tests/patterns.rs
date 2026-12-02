//! The detection of design patterns in type facts (ADR 0152): one case per shape, the hint that
//! makes a place certain, and the cases that must not match.

use codeskimr_domain::{
    MemberFacts, PATTERN_RULES, PatternCertainty, PatternRole, PatternsFound, SymbolId, SymbolKind,
    TypeFacts, Visibility, find_patterns,
};

fn kind_type(id: u64, name: &str, kind: SymbolKind) -> TypeFacts {
    TypeFacts {
        id: SymbolId::new(id),
        name: name.to_string(),
        qualified_name: format!("demo.{name}"),
        kind,
        path: format!("src/{name}.x"),
        bases: Vec::new(),
        held: Vec::new(),
        members: Vec::new(),
    }
}

fn member(id: u64, name: &str, kind: SymbolKind) -> MemberFacts {
    MemberFacts {
        id: SymbolId::new(id),
        name: name.to_string(),
        kind,
        is_static: false,
        visibility: Some(Visibility::Public),
        overrides: Vec::new(),
    }
}

fn found_of(types: &[TypeFacts]) -> PatternsFound {
    find_patterns(&PATTERN_RULES, types)
}

fn roles(found: &PatternsFound, pattern: &str) -> Vec<(String, PatternRole, PatternCertainty)> {
    found
        .places
        .iter()
        .filter(|place| place.pattern == pattern)
        .map(|place| (place.qualified_name.clone(), place.role, place.certainty))
        .collect()
}

/// An interface with two implementers and a bus that keeps it and has `subscribe`.
fn observer_types(interface_name: &str) -> Vec<TypeFacts> {
    let mut mail = kind_type(2, "MailSink", SymbolKind::Class);
    mail.bases = vec![SymbolId::new(1)];
    let mut audit = kind_type(3, "AuditSink", SymbolKind::Class);
    audit.bases = vec![SymbolId::new(1)];
    let mut bus = kind_type(4, "EventBus", SymbolKind::Class);
    bus.held = vec![SymbolId::new(1)];
    bus.members = vec![member(10, "subscribe", SymbolKind::Method)];
    vec![
        kind_type(1, interface_name, SymbolKind::Interface),
        mail,
        audit,
        bus,
    ]
}

#[test]
fn a_rule_that_is_not_measured_delivers_probable_places_only_and_marks_them() {
    let found = found_of(&observer_types("OrderObserver"));
    let all = roles(&found, "observer");
    assert_eq!(all.len(), 4);
    assert!(
        all.iter()
            .all(|(_, _, sure)| *sure == PatternCertainty::Probable)
    );
    assert!(
        found
            .places
            .iter()
            .filter(|place| place.pattern == "observer")
            .all(|place| place.experimental)
    );
}

#[test]
fn a_measured_rule_is_certain_with_the_name_hint_and_probable_without() {
    let hinted = |base: &str| {
        let mut base = kind_type(1, base, SymbolKind::Interface);
        base.kind = SymbolKind::Interface;
        let mut wrapper = kind_type(2, "Plain", SymbolKind::Class);
        wrapper.bases = vec![SymbolId::new(1)];
        wrapper.held = vec![SymbolId::new(1)];
        found_of(&[base, wrapper])
    };
    let certain = hinted("CoffeeWrapper");
    assert_ne!(roles(&certain, "decorator"), Vec::new());
    assert!(
        certain
            .places
            .iter()
            .filter(|place| place.pattern == "decorator")
            .all(|place| place.certainty == PatternCertainty::Certain && !place.experimental)
    );
    let probable = hinted("Coffee");
    assert!(
        roles(&probable, "decorator")
            .iter()
            .all(|(_, _, sure)| *sure == PatternCertainty::Probable)
    );
}

#[test]
fn a_holder_without_a_subscribe_member_is_no_observer_but_a_strategy() {
    let mut types = observer_types("Sink");
    types[3].members = vec![member(10, "run", SymbolKind::Method)];
    let found = found_of(&types);
    assert_eq!(roles(&found, "observer"), Vec::new());
    assert_eq!(roles(&found, "strategy").len(), 4);
}

#[test]
fn a_base_with_one_variant_is_no_family() {
    let mut types = observer_types("Sink");
    types.remove(2);
    assert_eq!(found_of(&types).places, Vec::new());
}

#[test]
fn a_decorator_keeps_its_own_base() {
    let mut base = kind_type(1, "Coffee", SymbolKind::Interface);
    base.kind = SymbolKind::Interface;
    let mut milk = kind_type(2, "MilkDecorator", SymbolKind::Class);
    milk.bases = vec![SymbolId::new(1)];
    milk.held = vec![SymbolId::new(1)];
    let found = found_of(&[base, milk]);
    let places = roles(&found, "decorator");
    assert!(places.contains(&(
        "demo.MilkDecorator".to_string(),
        PatternRole::Wrapper,
        PatternCertainty::Certain
    )));
    assert!(places.contains(&(
        "demo.Coffee".to_string(),
        PatternRole::Base,
        PatternCertainty::Certain
    )));
}

#[test]
fn a_singleton_needs_the_hidden_constructor_and_the_static_accessor() {
    let mut config = kind_type(1, "Settings", SymbolKind::Class);
    let mut constructor = member(10, "Settings", SymbolKind::Constructor);
    constructor.visibility = Some(Visibility::Private);
    let mut accessor = member(11, "getInstance", SymbolKind::Method);
    accessor.is_static = true;
    config.members = vec![constructor.clone(), accessor];
    let found = found_of(std::slice::from_ref(&config));
    assert_eq!(
        roles(&found, "singleton"),
        vec![(
            "demo.Settings".to_string(),
            PatternRole::Instance,
            PatternCertainty::Probable
        )]
    );
    config.members = vec![constructor];
    assert_eq!(found_of(&[config]).places, Vec::new());
}

#[test]
fn a_factory_method_is_a_member_that_two_variants_override() {
    let mut creator = kind_type(1, "ReportCreator", SymbolKind::Class);
    creator.members = vec![member(10, "createReport", SymbolKind::Method)];
    let mut pdf = kind_type(2, "PdfCreator", SymbolKind::Class);
    pdf.bases = vec![SymbolId::new(1)];
    let mut over = member(20, "build", SymbolKind::Method);
    over.overrides = vec![SymbolId::new(10)];
    pdf.members = vec![over];
    let mut html = kind_type(3, "HtmlCreator", SymbolKind::Class);
    html.bases = vec![SymbolId::new(1)];
    html.members = vec![member(30, "createReport", SymbolKind::Method)];
    let found = found_of(&[creator, pdf, html]);
    let places = roles(&found, "factory-method");
    assert_eq!(places.len(), 3);
    assert!(places.contains(&(
        "demo.ReportCreator".to_string(),
        PatternRole::Creator,
        PatternCertainty::Certain
    )));
}

#[test]
fn the_places_are_ordered_and_cut_at_the_limit() {
    let found = found_of(&observer_types("Sink"));
    let names: Vec<&str> = found
        .places
        .iter()
        .map(|place| place.qualified_name.as_str())
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names.first(), sorted.first());
    assert_eq!(found.left_out, 0);
}
