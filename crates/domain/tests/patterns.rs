//! The detection of design patterns in type facts (ADR 0152): one case per shape, the hint that
//! makes a place certain, and the cases that must not match.

use codeskimr_domain::{
    MemberFacts, PATTERN_RULES, PatternCertainty, PatternRole, PatternRule, PatternsFound,
    PlaceColumn, PlaceSort, SymbolId, SymbolKind, TypeFacts, Visibility, find_patterns,
    find_patterns_sorted,
};

fn kind_type(id: u64, name: &str, kind: SymbolKind) -> TypeFacts {
    TypeFacts {
        id: SymbolId::new(id),
        name: name.to_string(),
        qualified_name: format!("demo.{name}"),
        kind,
        path: format!("src/{name}.x"),
        is_static: false,
        bases: Vec::new(),
        held: Vec::new(),
        kept: Vec::new(),
        declared: Vec::new(),
        holds_itself: false,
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
        returns: Vec::new(),
    }
}

/// The shared behaviour of a family: every base and every variant has a method `act`, and what a
/// type holds it also keeps (the ADR 0227 rules ask for both).
fn behave(types: &[TypeFacts]) -> Vec<TypeFacts> {
    let bases: Vec<SymbolId> = types.iter().flat_map(|t| t.bases.clone()).collect();
    types
        .iter()
        .cloned()
        .map(|mut found| {
            let plays = !found.bases.is_empty() || bases.contains(&found.id);
            if plays && !found.members.iter().any(|m| m.name == "act") {
                found
                    .members
                    .push(member(900 + found.id.get(), "act", SymbolKind::Method));
            }
            found.kept = found.held.clone();
            found
        })
        .collect()
}

/// The same rules as if every one were measured: the places with a name hint become certain.
fn measured_found_of(types: &[TypeFacts]) -> PatternsFound {
    let rules: Vec<_> = PATTERN_RULES
        .iter()
        .map(|rule| PatternRule {
            measured: true,
            ..*rule
        })
        .collect();
    find_patterns(&rules, &behave(types))
}

fn found_of(types: &[TypeFacts]) -> PatternsFound {
    find_patterns(&PATTERN_RULES, &behave(types))
}

fn roles(found: &PatternsFound, pattern: &str) -> Vec<(String, PatternRole, PatternCertainty)> {
    found
        .places
        .iter()
        .filter(|place| place.pattern == pattern)
        .map(|place| (place.qualified_name.clone(), place.role, place.certainty))
        .collect()
}

fn has(found: &PatternsFound, pattern: &str) -> bool {
    found.places.iter().any(|place| place.pattern == pattern)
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
        measured_found_of(&[base, wrapper])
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
    let found = measured_found_of(&[base, milk]);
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
    let found = measured_found_of(&[creator, pdf, html]);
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

#[test]
fn an_adapter_is_a_hinted_variant_that_keeps_a_foreign_type() {
    let log = kind_type(1, "Logger", SymbolKind::Interface);
    let legacy = kind_type(2, "LegacyPrinter", SymbolKind::Class);
    let mut adapter = kind_type(3, "PrinterAdapter", SymbolKind::Class);
    adapter.bases = vec![SymbolId::new(1)];
    adapter.held = vec![SymbolId::new(2)];
    let found = found_of(&[log, legacy, adapter.clone()]);
    let places = roles(&found, "adapter");
    assert!(
        places
            .iter()
            .any(|(name, role, sure)| name == "demo.PrinterAdapter"
                && *role == PatternRole::Wrapper
                && *sure == PatternCertainty::Probable)
    );
    adapter.held = vec![SymbolId::new(1)];
    let plain = found_of(&[kind_type(1, "Logger", SymbolKind::Interface), adapter]);
    assert_eq!(roles(&plain, "adapter"), Vec::new());
}

#[test]
fn a_facade_is_a_hinted_type_that_keeps_several_other_types() {
    let mut facade = kind_type(1, "OrderFacade", SymbolKind::Class);
    facade.held = vec![SymbolId::new(2), SymbolId::new(3)];
    let found = found_of(&[
        facade.clone(),
        kind_type(2, "Stock", SymbolKind::Class),
        kind_type(3, "Billing", SymbolKind::Class),
    ]);
    assert_eq!(roles(&found, "facade").len(), 1);
    facade.held = vec![SymbolId::new(2)];
    assert_eq!(roles(&found_of(&[facade]), "facade"), Vec::new());
}

#[test]
fn a_builder_needs_its_name_and_a_build_member() {
    let mut builder = kind_type(1, "RequestBuilder", SymbolKind::Class);
    builder.members = vec![member(10, "build", SymbolKind::Method)];
    assert_eq!(
        roles(&found_of(std::slice::from_ref(&builder)), "builder").len(),
        1
    );
    builder.members = vec![member(10, "reset", SymbolKind::Method)];
    assert_eq!(roles(&found_of(&[builder]), "builder"), Vec::new());
}

#[test]
fn a_rule_with_a_required_hint_ignores_a_family_without_the_name() {
    let mut types = observer_types("Sink");
    types[0].name = "Shape".to_string();
    types[3].members = vec![member(10, "execute", SymbolKind::Method)];
    assert_eq!(roles(&found_of(&types), "command"), Vec::new());
    types[0].name = "SaveCommand".to_string();
    assert!(has(&found_of(&types), "command"));
}

/// A base with one overriding member, a variant and a wrapper that holds the base.
fn named_family(base_name: &str, wrapper_name: &str, member_name: &str) -> Vec<TypeFacts> {
    let mut base = kind_type(1, base_name, SymbolKind::Interface);
    base.members = vec![member(10, member_name, SymbolKind::Method)];
    let mut variant = kind_type(2, "Plain", SymbolKind::Class);
    variant.bases = vec![SymbolId::new(1)];
    let mut over = member(20, member_name, SymbolKind::Method);
    over.overrides = vec![SymbolId::new(10)];
    variant.members = vec![over];
    let mut wrapper = kind_type(3, wrapper_name, SymbolKind::Class);
    wrapper.bases = vec![SymbolId::new(1)];
    wrapper.held = vec![SymbolId::new(1)];
    vec![base, variant, wrapper]
}

#[test]
fn a_proxy_holds_a_foreign_type_and_a_proxy_over_its_own_interface_is_a_decorator() {
    let mut types = vec![
        kind_type(1, "Image", SymbolKind::Interface),
        kind_type(2, "DiskImage", SymbolKind::Class),
        kind_type(3, "ImageProxy", SymbolKind::Class),
    ];
    types[2].bases = vec![SymbolId::new(1)];
    types[2].held = vec![SymbolId::new(2)];
    assert!(has(&found_of(&types), "proxy"));
    types[2].held = vec![SymbolId::new(1)];
    assert_eq!(roles(&found_of(&types), "proxy"), Vec::new());
    assert!(has(&found_of(&types), "decorator"));
}

/// A base with two variants and a holder with the member `press` that keeps the base.
fn state_types(base_name: &str) -> Vec<TypeFacts> {
    let mut types = observer_types(base_name);
    if let Some(holder) = types.last_mut() {
        holder.members = vec![member(10, "press", SymbolKind::Method)];
    }
    types
}

#[test]
fn the_patterns_with_a_required_hint_find_nothing_without_the_name() {
    let state = state_types("Mode");
    assert_eq!(roles(&found_of(&state), "state"), Vec::new());
    let iterator = named_family("Walker", "Other", "next");
    assert_eq!(roles(&found_of(&iterator), "iterator"), Vec::new());
    let composite = named_family("Widget", "Panel", "draw");
    assert_eq!(roles(&found_of(&composite), "composite"), Vec::new());
    let template = named_family("Job", "Other", "body");
    assert_eq!(roles(&found_of(&template), "template-method"), Vec::new());
}

#[test]
fn a_state_family_that_an_observed_holder_keeps_is_no_observer() {
    let types = observer_types("OrderState");
    assert_eq!(roles(&found_of(&types), "observer"), Vec::new());
    assert!(has(&found_of(&observer_types("OrderObserver")), "observer"));
}

#[test]
fn the_same_structures_with_the_name_are_found() {
    assert!(has(&found_of(&state_types("OpenState")), "state"));
    let iterator = named_family("ListIterator", "Other", "next");
    assert!(has(&found_of(&iterator), "iterator"));
    let composite = named_family("Widget", "PanelGroup", "draw");
    assert!(has(&found_of(&composite), "composite"));
    let template = named_family("SalesReport", "Other", "body");
    assert!(has(&found_of(&template), "template-method"));
}

#[test]
fn a_composite_with_its_name_is_probable_and_experimental_until_it_is_measured() {
    let found = found_of(&named_family("Widget", "PanelGroup", "draw"));
    assert!(has(&found, "composite"));
    assert!(
        found
            .places
            .iter()
            .filter(|place| place.pattern == "composite")
            .all(|place| place.certainty == PatternCertainty::Probable && place.experimental)
    );
}

/// A base that keeps a list of its own type and two variants of it, as Java writes a composite.
fn container_types(base_name: &str, variants: usize) -> Vec<TypeFacts> {
    let mut base = kind_type(1, base_name, SymbolKind::Class);
    base.holds_itself = true;
    let mut types = vec![base];
    for index in 0..variants {
        let mut variant = kind_type(2 + index as u64, &format!("Part{index}"), SymbolKind::Class);
        variant.bases = vec![SymbolId::new(1)];
        types.push(variant);
    }
    types
}

#[test]
fn a_base_that_keeps_a_list_of_itself_is_a_composite_with_its_name_and_variants() {
    let found = found_of(&container_types("LetterComposite", 2));
    let places = roles(&found, "composite");
    assert_eq!(places.len(), 3);
    assert!(
        places
            .iter()
            .any(|(name, role, _)| name == "demo.LetterComposite" && *role == PatternRole::Base)
    );
    // Without the name, without variants or without keeping itself it is no composite.
    assert!(!has(&found_of(&container_types("Letter", 2)), "composite"));
    assert!(!has(
        &found_of(&container_types("LetterComposite", 0)),
        "composite"
    ));
    let mut plain = container_types("LetterComposite", 2);
    plain[0].holds_itself = false;
    assert!(!has(&found_of(&plain), "composite"));
}

/// A family of two variants of `base_kind` over a base that has a method `act`; `replace` says
/// whether the variants replace it; a `Holder` keeps the base in its constructor.
fn family_of(base_kind: SymbolKind, base_name: &str, replace: bool) -> Vec<TypeFacts> {
    let mut base = kind_type(1, base_name, base_kind);
    base.members = vec![member(10, "act", SymbolKind::Method)];
    let variant = |id: u64, name: &str| {
        let mut found = kind_type(id, name, SymbolKind::Class);
        found.bases = vec![SymbolId::new(1)];
        if replace {
            found.members = vec![member(id * 10, "act", SymbolKind::Method)];
        }
        found
    };
    let mut holder = kind_type(4, "Checkout", SymbolKind::Class);
    holder.held = vec![SymbolId::new(1)];
    holder.kept = vec![SymbolId::new(1)];
    vec![base, variant(2, "Flat"), variant(3, "Sale"), holder]
}

fn strategy_places(types: &[TypeFacts]) -> usize {
    roles(&find_patterns(&PATTERN_RULES, types), "strategy").len()
}

#[test]
fn a_family_that_replaces_no_method_is_no_strategy() {
    // An exception or a data model: a shared base, nothing that is replaced.
    assert_eq!(
        strategy_places(&family_of(SymbolKind::Interface, "Rule", false)),
        0
    );
    assert_eq!(
        strategy_places(&family_of(SymbolKind::Interface, "Rule", true)),
        4
    );
}

#[test]
fn a_plain_class_with_variants_is_a_strategy_only_with_the_name() {
    assert_eq!(
        strategy_places(&family_of(SymbolKind::Class, "Rule", true)),
        0
    );
    assert_eq!(
        strategy_places(&family_of(SymbolKind::Class, "RuleStrategy", true)),
        4
    );
}

#[test]
fn a_holder_that_only_returns_the_base_is_no_strategy_holder() {
    let mut types = family_of(SymbolKind::Interface, "Rule", true);
    types[3].kept = Vec::new();
    assert_eq!(strategy_places(&types), 0);
}

#[test]
fn a_decorator_keeps_the_base_in_a_field_not_in_a_method_parameter() {
    let mut types = family_of(SymbolKind::Interface, "Rule", true);
    types[1].held = vec![SymbolId::new(1)];
    let found = find_patterns(&PATTERN_RULES, &types);
    assert_eq!(roles(&found, "decorator"), Vec::new());
    types[1].kept = vec![SymbolId::new(1)];
    let found = find_patterns(&PATTERN_RULES, &types);
    assert_ne!(roles(&found, "decorator"), Vec::new());
}

#[test]
fn a_factory_is_a_hinted_member_that_returns_a_base_with_variants() {
    let mut types = family_of(SymbolKind::Interface, "Rule", true);
    let mut maker = kind_type(5, "RuleFactory", SymbolKind::Class);
    let mut create = member(50, "create", SymbolKind::Method);
    create.returns = vec![SymbolId::new(1)];
    maker.members = vec![create];
    types.push(maker);
    let found = find_patterns(&PATTERN_RULES, &types);
    let places = roles(&found, "factory-method");
    assert!(
        places
            .iter()
            .any(|(name, role, _)| name == "demo.RuleFactory" && *role == PatternRole::Creator)
    );
    assert_eq!(places.len(), 4);
    types[4].members[0].returns = Vec::new();
    assert_eq!(
        roles(&find_patterns(&PATTERN_RULES, &types), "factory-method"),
        Vec::new()
    );
}

#[test]
fn a_repository_is_found_by_its_name_only() {
    let named = find_patterns(
        &PATTERN_RULES,
        &behave(&family_of(SymbolKind::Interface, "OrderRepository", true)),
    );
    assert_eq!(roles(&named, "repository").len(), 4);
    let plain = find_patterns(
        &PATTERN_RULES,
        &behave(&family_of(SymbolKind::Interface, "Rule", true)),
    );
    assert_eq!(roles(&plain, "repository"), Vec::new());
}

fn places_of(types: &[TypeFacts], pattern: &str) -> usize {
    roles(&find_patterns(&PATTERN_RULES, types), pattern).len()
}

#[test]
fn a_command_needs_its_name_but_no_holder() {
    let family = family_of(SymbolKind::Interface, "OrderCommand", true);
    let without_holder = &family[..3];
    // The base and the two variants; nothing keeps the command as a member.
    assert_eq!(places_of(without_holder, "command"), 3);
    // With a holder that keeps it (no hinted member): the holder is listed too.
    assert_eq!(places_of(&family, "command"), 4);
    // Without the name the structure alone claims nothing.
    let unnamed = family_of(SymbolKind::Interface, "Rule", true);
    assert_eq!(places_of(&unnamed[..3], "command"), 0);
    // A name without replaced behaviour is no command either.
    let inert = family_of(SymbolKind::Interface, "OrderCommand", false);
    assert_eq!(places_of(&inert[..3], "command"), 0);
}

#[test]
fn a_state_is_found_when_its_holder_has_no_member_with_a_telling_name() {
    // `Checkout` keeps the state and has no member such as `press` or `transition`.
    let family = family_of(SymbolKind::Interface, "OrderState", true);
    assert_eq!(places_of(&family, "state"), 4);
    let unnamed = family_of(SymbolKind::Interface, "Rule", true);
    assert_eq!(places_of(&unnamed, "state"), 0);
}

#[test]
fn an_adapter_over_a_foreign_type_needs_no_interface_of_the_project() {
    let legacy = kind_type(1, "LegacyMailer", SymbolKind::Class);
    let mut adapter = kind_type(2, "MailAdapter", SymbolKind::Class);
    adapter.held = vec![SymbolId::new(1)];
    let found = found_of(&[legacy.clone(), adapter.clone()]);
    assert_eq!(
        roles(&found, "adapter"),
        vec![(
            "demo.MailAdapter".to_string(),
            PatternRole::Wrapper,
            PatternCertainty::Probable
        )]
    );
    // It must keep something, and its name must say adapter.
    adapter.held = Vec::new();
    assert_eq!(
        roles(&found_of(&[legacy.clone(), adapter]), "adapter"),
        Vec::new()
    );
    let mut renamed = kind_type(2, "MailSender", SymbolKind::Class);
    renamed.held = vec![SymbolId::new(1)];
    assert_eq!(roles(&found_of(&[legacy, renamed]), "adapter"), Vec::new());
}

fn sorted_names(sort: Option<&PlaceSort>) -> Vec<String> {
    let mut types = observer_types("Sink");
    for holder in types.iter_mut().skip(3) {
        holder.members = vec![member(10, "run", SymbolKind::Method)];
    }
    find_patterns_sorted(&PATTERN_RULES, &behave(&types), sort)
        .places
        .into_iter()
        .filter(|place| place.pattern == "strategy")
        .map(|place| place.path)
        .collect()
}

#[test]
fn the_places_are_sorted_by_the_column_before_the_cut() {
    let ascending = PlaceSort {
        column: PlaceColumn::Path,
        descending: false,
        patterns: Vec::new(),
    };
    let descending = PlaceSort {
        descending: true,
        ..ascending.clone()
    };
    let up = sorted_names(Some(&ascending));
    let mut down = sorted_names(Some(&descending));
    down.reverse();
    let mut expected = up.clone();
    expected.sort_by_key(|path| path.to_lowercase());
    assert_eq!(
        (up.len(), up == expected, down == expected),
        (4, true, true)
    );
}

/// A base without a method and two variants, nothing keeps the base (ADR 0227, amendment 2026-12-16).
fn bare_family(base_name: &str, base_kind: SymbolKind) -> Vec<TypeFacts> {
    let mut variants: Vec<TypeFacts> = ["Draft", "Paid"]
        .iter()
        .zip(2_u64..)
        .map(|(name, id)| {
            let mut found = kind_type(id, name, SymbolKind::Class);
            found.bases = vec![SymbolId::new(1)];
            found
        })
        .collect();
    variants.insert(0, kind_type(1, base_name, base_kind));
    variants
}

#[test]
fn a_named_strategy_needs_no_holder() {
    let mut base = kind_type(1, "RoutingStrategy", SymbolKind::Trait);
    base.members = vec![member(10, "order", SymbolKind::Method)];
    let variant = |id: u64, name: &str| {
        let mut found = kind_type(id, name, SymbolKind::Struct);
        found.bases = vec![SymbolId::new(1)];
        found.members = vec![member(id * 10, "order", SymbolKind::Method)];
        found
    };
    let types = vec![base, variant(2, "ByZone"), variant(3, "CheapestFirst")];
    assert_eq!(strategy_places(&types), 3);
    let mut unnamed = types;
    unnamed[0].name = "Router".to_string();
    assert_eq!(strategy_places(&unnamed), 0);
}

#[test]
fn a_named_sealed_hierarchy_without_methods_is_a_state() {
    let named = bare_family("OrderStatus", SymbolKind::Class);
    assert_eq!(places_of(&named, "state"), 3);
    let unnamed = bare_family("Shape", SymbolKind::Class);
    assert_eq!(places_of(&unnamed, "state"), 0);
}

#[test]
fn an_accessor_next_to_the_field_that_keeps_the_instance_is_a_singleton() {
    let mut config = kind_type(1, "Config", SymbolKind::Class);
    let mut accessor = member(11, "instance", SymbolKind::Method);
    accessor.is_static = true;
    config.members = vec![member(10, "_instance", SymbolKind::Field), accessor.clone()];
    assert_eq!(places_of(std::slice::from_ref(&config), "singleton"), 1);
    config.members = vec![accessor];
    assert_eq!(places_of(&[config], "singleton"), 0);
}

#[test]
fn a_static_type_is_a_singleton_only_with_the_name() {
    let mut registry = kind_type(1, "ProductRegistry", SymbolKind::Class);
    registry.is_static = true;
    assert_eq!(places_of(std::slice::from_ref(&registry), "singleton"), 1);
    registry.name = "ShopDefaults".to_string();
    assert_eq!(places_of(&[registry], "singleton"), 0);
}
