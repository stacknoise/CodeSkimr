//! Tests of the members that stand in for another member without saying so (ADR 0223).

use codeskimr_domain::{
    LanguageId, Measures, ModelError, QualifiedName, RelativePath, SymbolFacts, SymbolId,
    SymbolKind, SymbolName, UsageTally, mark_standing_in,
};

/// A symbol of `language` with the given parent.
fn symbol(
    (id, parent): (u64, Option<u64>),
    kind: SymbolKind,
    name: &str,
    language: &str,
) -> Result<SymbolFacts, ModelError> {
    Ok(SymbolFacts {
        id: SymbolId::new(id),
        name: SymbolName::new(name)?,
        qualified_name: QualifiedName::new(name)?,
        kind,
        parent: parent.map(SymbolId::new),
        visibility: None,
        path: RelativePath::new("src/a")?,
        language: LanguageId::new(language)?,
        test: false,
        overrides: false,
        entry: false,
        usage: UsageTally::default(),
        test_usage: UsageTally::default(),
        measures: Measures::default(),
    })
}

fn standing(facts: &[SymbolFacts]) -> Vec<u64> {
    facts
        .iter()
        .filter(|fact| fact.overrides)
        .map(|fact| fact.id.get())
        .collect()
}

#[test]
fn a_member_with_the_name_of_a_base_member_stands_in_for_it() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Class, "Base", "typescript")?,
        symbol((2, Some(1)), SymbolKind::Method, "play", "typescript")?,
        symbol((3, None), SymbolKind::Class, "Wheel", "typescript")?,
        symbol((4, Some(3)), SymbolKind::Method, "play", "typescript")?,
        symbol((5, Some(3)), SymbolKind::Method, "spin", "typescript")?,
        symbol((6, None), SymbolKind::Class, "Wheel2", "typescript")?,
        symbol((7, Some(6)), SymbolKind::Method, "play", "typescript")?,
    ];
    mark_standing_in(&mut facts, &[(SymbolId::new(3), SymbolId::new(1))]);
    assert_eq!(standing(&facts), [4]);
    Ok(())
}

#[test]
fn a_member_of_a_far_base_counts_and_a_cycle_ends() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Class, "A", "python")?,
        symbol((2, Some(1)), SymbolKind::Method, "run", "python")?,
        symbol((3, None), SymbolKind::Class, "B", "python")?,
        symbol((4, None), SymbolKind::Class, "C", "python")?,
        symbol((5, Some(4)), SymbolKind::Method, "run", "python")?,
    ];
    let edges = [(4, 3), (3, 1), (1, 4)].map(|(a, b)| (SymbolId::new(a), SymbolId::new(b)));
    mark_standing_in(&mut facts, &edges);
    assert_eq!(standing(&facts), [2, 5]);
    Ok(())
}

#[test]
fn a_member_of_another_language_or_kind_does_not() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Class, "Base", "python")?,
        symbol((2, Some(1)), SymbolKind::Method, "run", "python")?,
        symbol((3, None), SymbolKind::Class, "Sub", "javascript")?,
        symbol((4, Some(3)), SymbolKind::Method, "run", "javascript")?,
        symbol((5, Some(3)), SymbolKind::Field, "run2", "javascript")?,
    ];
    mark_standing_in(&mut facts, &[(SymbolId::new(3), SymbolId::new(1))]);
    assert_eq!(standing(&facts), Vec::<u64>::new());
    Ok(())
}

#[test]
fn a_class_that_holds_every_method_of_an_interface_implements_it() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Interface, "Store", "python")?,
        symbol((2, Some(1)), SymbolKind::Method, "put", "python")?,
        symbol((3, Some(1)), SymbolKind::Method, "get", "python")?,
        symbol((4, None), SymbolKind::Class, "Memory", "python")?,
        symbol((5, Some(4)), SymbolKind::Method, "put", "python")?,
        symbol((6, Some(4)), SymbolKind::Method, "get", "python")?,
        symbol((7, Some(4)), SymbolKind::Method, "extra", "python")?,
        symbol((8, None), SymbolKind::Class, "Partial", "python")?,
        symbol((9, Some(8)), SymbolKind::Method, "put", "python")?,
    ];
    mark_standing_in(&mut facts, &[]);
    assert_eq!(standing(&facts), [5, 6]);
    Ok(())
}

#[test]
fn an_interface_that_too_many_classes_match_tells_none_of_them() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Interface, "Runnable", "python")?,
        symbol((2, Some(1)), SymbolKind::Method, "run", "python")?,
    ];
    for index in 0..65_u64 {
        let class = 10 + index * 2;
        facts.push(symbol((class, None), SymbolKind::Class, "Job", "python")?);
        facts.push(symbol(
            (class + 1, Some(class)),
            SymbolKind::Method,
            "run",
            "python",
        )?);
    }
    mark_standing_in(&mut facts, &[]);
    assert_eq!(standing(&facts), Vec::<u64>::new());
    Ok(())
}

#[test]
fn an_interface_without_methods_matches_nothing() -> Result<(), ModelError> {
    let mut facts = vec![
        symbol((1, None), SymbolKind::Interface, "Marker", "python")?,
        symbol((2, None), SymbolKind::Class, "Any", "python")?,
        symbol((3, Some(2)), SymbolKind::Method, "run", "python")?,
    ];
    mark_standing_in(&mut facts, &[]);
    assert_eq!(standing(&facts), Vec::<u64>::new());
    Ok(())
}
