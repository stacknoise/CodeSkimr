//! The overloads of an extension method that the indexer writes every use on the first one of
//! (ADR 0312, issue #2475).

use codeskimr_domain::{CallForm, ReferenceKind, SourceFile, Symbol, SymbolKind};
use codeskimr_scip::ImportOutcome;

use crate::common::{definition, document, file, index, scip, symbol, usage};
use crate::mapping::{run, target};

/// `Guard` with two overloads of the method `Zero` in `src/a.cs`, one other method `Stop`, and
/// `Use` in `src/b.cs`; the form of `Zero` is given.
fn world(form: CallForm) -> (Vec<SourceFile>, Vec<Symbol>) {
    let files = vec![file(1, "src/a.cs"), file(2, "src/b.cs")];
    let mut symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Guard", ((0, 0), (20, 1))),
        symbol(2, 1, SymbolKind::Method, "Zero", ((2, 4), (5, 5))),
        symbol(3, 1, SymbolKind::Method, "Zero", ((7, 4), (10, 5))),
        symbol(4, 1, SymbolKind::Method, "Stop", ((12, 4), (15, 5))),
        symbol(5, 2, SymbolKind::Method, "Use", ((0, 0), (9, 1))),
    ];
    for symbol in symbols.iter_mut().filter(|s| s.name.as_str() == "Zero") {
        symbol.form = form;
    }
    (files, symbols)
}

/// The index: all definitions, and the uses given as (line, symbol text).
fn bytes(uses: &[(u32, &str)]) -> Vec<u8> {
    let first = scip("ns/Guard#Zero().");
    let second = scip("ns/Guard#Zero(+1).");
    let stop = scip("ns/Guard#Stop().");
    let mut b_side = vec![usage(&[8, 2, 6], &stop)];
    b_side.extend(uses.iter().map(|(line, text)| usage(&[*line, 2, 6], text)));
    index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 8, 12], &first),
                    definition(&[7, 8, 12], &second),
                    definition(&[12, 8, 12], &stop),
                ],
            ),
            document("src/b.cs", &b_side),
        ],
    )
}

/// Two uses of the first overload, imported with the given form of `Zero`.
fn import_two_uses_of_the_first(form: CallForm) -> ImportOutcome {
    let (files, symbols) = world(form);
    let first = scip("ns/Guard#Zero().");
    run(&bytes(&[(1, &first), (2, &first)]), &files, &symbols, &[])
}

#[test]
fn uses_of_extension_overloads_that_all_name_the_first_are_left_to_level_one() {
    let outcome = import_two_uses_of_the_first(CallForm::Extension);
    assert_eq!(target(&outcome), [(5, 4, ReferenceKind::Call)]);
    assert_eq!(outcome.stats.ignored, 2);
}

#[test]
fn the_same_overloads_of_a_member_method_stay_as_the_index_wrote_them() {
    let outcome = import_two_uses_of_the_first(CallForm::Member);
    assert_eq!(
        target(&outcome),
        [
            (5, 4, ReferenceKind::Call),
            (5, 2, ReferenceKind::Call),
            (5, 2, ReferenceKind::Call),
        ]
    );
}

#[test]
fn an_index_that_names_another_overload_too_is_trusted() {
    let (files, symbols) = world(CallForm::Extension);
    let (first, second) = (scip("ns/Guard#Zero()."), scip("ns/Guard#Zero(+1)."));
    let outcome = run(&bytes(&[(1, &first), (2, &second)]), &files, &symbols, &[]);
    assert_eq!(
        target(&outcome),
        [
            (5, 4, ReferenceKind::Call),
            (5, 2, ReferenceKind::Call),
            (5, 3, ReferenceKind::Call),
        ]
    );
    assert_eq!(outcome.stats.ignored, 0);
}

#[test]
fn a_group_with_a_member_method_in_it_is_trusted() {
    let (files, mut symbols) = world(CallForm::Extension);
    if let Some(second) = symbols.get_mut(2) {
        second.form = CallForm::Member;
    }
    let first = scip("ns/Guard#Zero().");
    let outcome = run(&bytes(&[(1, &first)]), &files, &symbols, &[]);
    assert_eq!(outcome.stats.ignored, 0);
}

#[test]
fn a_single_extension_method_is_trusted() {
    let (files, mut symbols) = world(CallForm::Extension);
    symbols.remove(2);
    let first = scip("ns/Guard#Zero().");
    let bytes = index(
        "",
        &[
            document("src/a.cs", &[definition(&[2, 8, 12], &first)]),
            document("src/b.cs", &[usage(&[1, 2, 6], &first)]),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(target(&outcome), [(5, 2, ReferenceKind::Call)]);
}
