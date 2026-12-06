//! Names and places the indexers write in their own way: functions that start behind their name,
//! getters and setters, overloads with one symbol, local functions (ADR 0033).

use codeskimr_domain::{ReferenceKind, SourceFile, Symbol, SymbolId, SymbolKind};

use crate::common::{
    definition, document, file, index, level_one, scip, symbol, usage, varint_field,
};
use crate::mapping::{run, run_text, target};

fn one_file() -> Vec<SourceFile> {
    vec![file(1, "src/a.ts")]
}

fn inside(mut symbol: Symbol, parent: u64) -> Symbol {
    symbol.parent = Some(SymbolId::new(parent));
    symbol
}

/// `const isObj = (v) => ...` on line 2: the function starts at column 15, behind the name.
fn arrow_world() -> Vec<Symbol> {
    vec![
        symbol(1, 1, SymbolKind::Function, "isObj", ((2, 15), (3, 20))),
        symbol(2, 1, SymbolKind::Function, "use", ((6, 0), (9, 1))),
    ]
}

#[test]
fn a_function_that_starts_behind_its_name_is_found_by_its_line() {
    let name = scip("src/a.ts/isObj.");
    let bytes = index(
        "",
        &[document(
            "src/a.ts",
            &[definition(&[2, 7, 12], &name), usage(&[7, 4, 9], &name)],
        )],
    );
    let outcome = run(&bytes, &one_file(), &arrow_world(), &[]);
    assert_eq!(target(&outcome), [(2, 1, ReferenceKind::Call)]);
}

/// `export const isObj =\n  (v) => (w) => ...`: the formatter moved the function to the line after the name.
#[test]
fn a_function_on_the_next_line_after_the_equals_sign_is_found() {
    let name = scip("src/a.ts/isObj.");
    let symbols = vec![
        symbol(1, 1, SymbolKind::Function, "isObj", ((3, 2), (4, 20))),
        symbol(2, 1, SymbolKind::Function, "use", ((6, 0), (9, 1))),
    ];
    let bytes = index(
        "",
        &[document(
            "src/a.ts",
            &[definition(&[2, 13, 18], &name), usage(&[7, 4, 9], &name)],
        )],
    );
    let outcome = run(&bytes, &one_file(), &symbols, &[]);
    assert_eq!(target(&outcome), [(2, 1, ReferenceKind::Call)]);
}

/// Imports an index whose only definition of `isObj` is at `range`; it must be refused, because
/// nothing maps and so the definition has not been guessed.
fn refused(symbols: &[Symbol], range: [u32; 3]) -> bool {
    let name = scip("src/a.ts/isObj.");
    let bytes = index(
        "",
        &[document(
            "src/a.ts",
            &[definition(&range, &name), usage(&[7, 4, 9], &name)],
        )],
    );
    crate::mapping::run_with(&bytes, (&one_file(), symbols, &[]), 0.5).is_err()
}

#[test]
fn two_symbols_of_that_name_behind_the_definition_are_not_told_apart() {
    let mut symbols = arrow_world();
    symbols.push(symbol(
        3,
        1,
        SymbolKind::Function,
        "isObj",
        ((2, 40), (2, 60)),
    ));
    assert!(refused(&symbols, [2, 7, 12]));
}

#[test]
fn a_function_two_lines_away_is_not_taken_for_the_definition() {
    assert!(refused(&arrow_world(), [0, 7, 12]));
}

#[test]
fn getter_and_setter_are_the_property_of_the_project() {
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Grid", ((0, 0), (12, 1))),
        inside(
            symbol(2, 1, SymbolKind::Property, "size", ((2, 2), (4, 3))),
            1,
        ),
        inside(symbol(3, 1, SymbolKind::Method, "use", ((6, 2), (9, 3))), 1),
    ];
    let getter = scip("src/a.ts/Grid#`<get>size`().");
    let setter = scip("src/a.ts/Grid#`<set>size`().");
    let bytes = index(
        "",
        &[document(
            "src/a.ts",
            &[
                definition(&[2, 14, 18], &getter),
                definition(&[3, 14, 18], &setter),
                usage(&[7, 9, 13], &getter),
                usage(&[8, 9, 13], &setter),
            ],
        )],
    );
    let outcome = run(&bytes, &one_file(), &symbols, &[]);
    assert_eq!(
        target(&outcome),
        [(3, 2, ReferenceKind::Read), (3, 2, ReferenceKind::Read)]
    );
}

/// Python: `parse` is declared three times (two overload heads and the implementation) and has
/// one SCIP symbol, defined at the first.
fn overload_world() -> Vec<Symbol> {
    vec![
        symbol(1, 1, SymbolKind::Function, "parse", ((4, 0), (4, 33))),
        symbol(2, 1, SymbolKind::Function, "parse", ((8, 0), (8, 33))),
        symbol(3, 1, SymbolKind::Function, "parse", ((11, 0), (14, 16))),
        symbol(4, 1, SymbolKind::Function, "use", ((17, 0), (18, 19))),
    ]
}

fn overload_bytes(symbol_text: &str, extra: &[Vec<u8>]) -> Vec<u8> {
    let mut all = vec![
        definition(&[4, 4, 9], symbol_text),
        usage(&[8, 4, 9], symbol_text),
        usage(&[11, 4, 9], symbol_text),
        usage(&[18, 11, 16], symbol_text),
    ];
    all.extend_from_slice(extra);
    index("", &[document("src/a.py", &all)])
}

#[test]
fn the_heads_of_overloads_are_declarations_and_the_uses_go_to_every_overload() {
    let files = vec![file(1, "src/a.py")];
    let bytes = overload_bytes(&scip("pkg.m/parse()."), &[]);
    let outcome = run(&bytes, &files, &overload_world(), &[]);
    assert_eq!(
        target(&outcome),
        [
            (4, 1, ReferenceKind::Call),
            (4, 2, ReferenceKind::Call),
            (4, 3, ReferenceKind::Call)
        ]
    );
}

#[test]
fn a_call_inside_the_function_is_a_use_and_not_a_head() {
    let files = vec![file(1, "src/a.py")];
    let text = scip("pkg.m/parse().");
    let bytes = overload_bytes(&text, &[usage(&[12, 15, 20], &text)]);
    let outcome = run(&bytes, &files, &overload_world(), &[]);
    // The recursive call in line 12 comes from the implementation, to all three.
    assert_eq!(
        target(&outcome)
            .iter()
            .filter(|(from, _, _)| *from == 3)
            .count(),
        3
    );
}

#[test]
fn a_function_of_the_same_name_in_another_parent_is_not_an_overload() {
    let files = vec![file(1, "src/a.py")];
    let mut symbols = overload_world();
    symbols[1] = inside(symbols[1].clone(), 4);
    let bytes = overload_bytes(&scip("pkg.m/parse()."), &[]);
    let outcome = run(&bytes, &files, &symbols, &[]);
    // The occurrence in line 8 stays what it is, a use of the first function.
    assert!(target(&outcome).contains(&(2, 1, ReferenceKind::Call)));
    assert!(!target(&outcome).iter().any(|(_, to, _)| *to == 2));
}

/// A local function: `has = (id) => ...` on line 3 of the method `m`, named `name`.
fn local_world(name: &str, column: u32) -> Vec<Symbol> {
    vec![
        symbol(1, 1, SymbolKind::Function, "m", ((1, 0), (8, 1))),
        inside(
            symbol(2, 1, SymbolKind::Function, name, ((3, column), (3, 40))),
            1,
        ),
    ]
}

/// Position encoding of the documents in `local_bytes`: UTF-8 bytes or UTF-16 units.
const BYTES: u64 = 1;
const UNITS: u64 = 2;

/// The lines of `src/a.ts` as the import reads them: `line3` is the line of the definition.
fn text<'a>(definition_line: &'a str, use_line: &'a str) -> Vec<&'a str> {
    let mut rows = vec![""; 9];
    rows[3] = definition_line;
    rows[5] = use_line;
    rows
}

/// The references to the local function (symbol 2) when `defs` are defined and the local
/// symbol 4 is used on line 5 at `at`.
fn local_uses(
    (name, encoding, column): (&str, u64, u32),
    layout: (&str, &str),
    defs: &[Vec<u8>],
    at: [u32; 3],
) -> usize {
    let mut all = defs.to_vec();
    all.push(usage(&at, "local 4"));
    let mut doc = document("src/a.ts", &all);
    doc.extend(varint_field(6, encoding));
    let bytes = index("", &[doc]);
    let rows = text(layout.0, layout.1);
    let symbols = local_world(name, column);
    let outcome = run_text(&bytes, (&one_file(), &symbols, &[]), &rows);
    outcome.map_or(0, |o| {
        o.references.iter().filter(|r| r.to.get() == 2).count()
    })
}

#[test]
fn a_local_function_is_found_by_the_name_in_front_of_it() {
    let defs = [definition(&[3, 8, 11], "local 4")];
    let found = local_uses(
        ("has", BYTES, 14),
        ("        has = (id) => id;", "          has(1)"),
        &defs,
        [5, 10, 13],
    );
    assert_eq!(found, 1);
}

#[test]
fn a_local_name_that_reads_differently_is_not_the_function_even_at_the_same_length() {
    // `{ const key = 1; function has() {} }` on one line: `key` is the last name in front of the
    // function `has`, and has as many characters. Only the text tells them apart.
    let line = "{ const key = 1; function has() {} }";
    let defs = [definition(&[3, 8, 11], "local 4")];
    let layout = (line, "          key + 1");
    let found = local_uses(("has", BYTES, 14), layout, &defs, [5, 10, 13]);
    assert_eq!(found, 0);
}

#[test]
fn non_ascii_names_are_compared_in_bytes_and_by_their_text() {
    // UTF-16 units: `größe` is five units at column 8, seven bytes; the function starts at the
    // parenthesis, byte 18.
    let line3 = "        größe = (id) => id;";
    let line5 = "          größe(1)";
    let defs = [definition(&[3, 8, 13], "local 4")];
    let same = local_uses(("größe", UNITS, 18), (line3, line5), &defs, [5, 10, 15]);
    assert_eq!(same, 1);
    // `gräße` has as many characters, and is another name.
    let other = local_uses(("gräße", UNITS, 18), (line3, line5), &defs, [5, 10, 15]);
    assert_eq!(other, 0);
}

#[test]
fn without_the_text_a_local_symbol_stays_unnamed() {
    let name = "has";
    let defs = [definition(&[3, 8, 11], "local 4")];
    let mut all = defs.to_vec();
    all.push(usage(&[5, 10, 13], "local 4"));
    all.push(definition(&[1, 4, 5], &scip("src/a.ts/m().")));
    all.push(usage(&[7, 1, 2], &scip("src/a.ts/m().")));
    let bytes = index("", &[document("src/a.ts", &all)]);
    let outcome = run(&bytes, &one_file(), &local_world(name, 14), &[]);
    assert!(!target(&outcome).iter().any(|(_, to, _)| *to == 2));
}

#[test]
fn a_name_further_away_or_with_another_definition_in_between_is_not_the_function() {
    let name = ("has", BYTES, 14);
    let layout = ("        has = (id) => id;", "          has(1)");
    // On another line.
    let elsewhere = [definition(&[2, 8, 11], "local 4")];
    assert_eq!(local_uses(name, layout, &elsewhere, [5, 10, 13]), 0);
    // Another one-character definition directly in front of the function.
    let between = [
        definition(&[3, 8, 11], "local 4"),
        definition(&[3, 11, 12], "local 5"),
    ];
    assert_eq!(local_uses(name, layout, &between, [5, 10, 13]), 0);
}

#[test]
fn a_use_at_the_position_of_a_head_of_another_symbol_is_kept() {
    // `use` is used at the very place where `parse` has its second head (line 8, column 4).
    let files = vec![file(1, "src/a.py")];
    let parse = scip("pkg.m/parse().");
    let other = scip("pkg.m/use().");
    let bytes = overload_bytes(
        &parse,
        &[definition(&[17, 4, 7], &other), usage(&[8, 4, 9], &other)],
    );
    let outcome = run(&bytes, &files, &overload_world(), &[]);
    assert!(target(&outcome).contains(&(2, 4, ReferenceKind::Call)));
    assert!(target(&outcome).contains(&(4, 2, ReferenceKind::Call)));
}

#[test]
fn many_local_functions_on_one_line_are_matched_in_time_and_exactly() {
    const COUNT: u32 = 30_000;
    const USED: u32 = 10;
    let width = |n: u32| n * 8;
    let mut symbols = vec![symbol(
        u64::from(COUNT) + 1,
        1,
        SymbolKind::Function,
        "m",
        ((0, 0), (9, 1)),
    )];
    let mut occurrences = Vec::new();
    for i in 0..COUNT {
        let at = width(i);
        symbols.push(symbol(
            u64::from(i) + 1,
            1,
            SymbolKind::Function,
            "a",
            ((3, at + 2), (3, at + 7)),
        ));
        occurrences.push(definition(&[3, at, at + 1], &format!("local {i}")));
    }
    for i in 0..USED {
        occurrences.push(usage(&[5, 2 * i, 2 * i + 1], &format!("local {i}")));
    }
    let mut doc = document("src/a.ts", &occurrences);
    doc.extend(varint_field(6, BYTES));
    let bytes = index("", &[doc]);
    let definitions = "a=()=>1;".repeat(COUNT as usize);
    let uses = "a;".repeat(USED as usize);
    let rows = text(&definitions, &uses);
    let started = std::time::Instant::now();
    let outcome = run_text(&bytes, (&one_file(), &symbols, &[]), &rows).expect("imports");
    assert!(started.elapsed().as_secs() < 20);
    let mut targets: Vec<u64> = outcome.references.iter().map(|r| r.to.get()).collect();
    targets.sort_unstable();
    assert_eq!(targets, (1..=u64::from(USED)).collect::<Vec<_>>());
}

/// `new Svc()` on line 5 (column 11 to 14) of a class `Svc` with one constructor, in a method `go`.
fn constructor_world() -> Vec<Symbol> {
    vec![
        inside(symbol(1, 1, SymbolKind::Class, "Svc", ((0, 0), (3, 1))), 0),
        inside(
            symbol(2, 1, SymbolKind::Constructor, "Svc", ((1, 2), (1, 20))),
            1,
        ),
        symbol(3, 1, SymbolKind::Method, "go", ((4, 0), (7, 1))),
    ]
}

fn constructor_index(range: [u32; 3]) -> Vec<u8> {
    let (class, init) = (scip("Svc#"), scip("Svc#`<init>`()."));
    index(
        "",
        &[document(
            "src/a.ts",
            &[
                definition(&[0, 6, 9], &class),
                definition(&[1, 2, 5], &init),
                usage(&range, &init),
            ],
        )],
    )
}

#[test]
fn a_constructor_call_is_a_use_of_its_type_where_level_one_reads_the_type() {
    let old = [level_one(9, (3, 1), 1, (5, 11), ReferenceKind::TypeUse)];
    let bytes = constructor_index([5, 11, 14]);
    let outcome = run(&bytes, &one_file(), &constructor_world(), &old);
    let mut found = target(&outcome);
    found.sort_unstable_by_key(|(_, to, _)| *to);
    assert_eq!(
        found,
        [
            (3, 1, ReferenceKind::TypeUse),
            (3, 2, ReferenceKind::TypeUse)
        ]
    );
}

#[test]
fn a_constructor_call_on_a_keyword_is_no_use_of_the_type() {
    // `this(...)`: level 1 has no reference to the type at that place.
    let bytes = constructor_index([5, 4, 8]);
    let outcome = run(&bytes, &one_file(), &constructor_world(), &[]);
    assert_eq!(target(&outcome), [(3, 2, ReferenceKind::Call)]);
}

#[test]
fn a_method_with_a_symbol_of_its_own_is_no_overload_head() {
    // C#: `IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();` on one line: the explicit
    // implementation has its own symbol and calls the method of the same name.
    let (public, explicit) = (
        scip("Data#GetEnumerator()."),
        scip("Data#`I.GetEnumerator`()."),
    );
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Data", ((0, 0), (6, 1))),
        inside(
            symbol(2, 1, SymbolKind::Method, "GetEnumerator", ((1, 4), (3, 5))),
            1,
        ),
        inside(
            symbol(3, 1, SymbolKind::Method, "GetEnumerator", ((4, 4), (4, 70))),
            1,
        ),
    ];
    let bytes = index(
        "",
        &[document(
            "src/a.ts",
            &[
                definition(&[1, 20, 33], &public),
                definition(&[4, 30, 43], &explicit),
                usage(&[4, 50, 63], &public),
            ],
        )],
    );
    let outcome = run(&bytes, &one_file(), &symbols, &[]);
    assert_eq!(target(&outcome), [(3, 2, ReferenceKind::Call)]);
}

#[test]
fn many_constructor_calls_on_one_line_are_looked_up_without_scanning_the_line() {
    // 15000 `new Svc()` on one line, each with a level 1 reference to the type: every lookup goes
    // by start, so the line is not scanned once per call.
    const CALLS: u32 = 15_000;
    let (class, init) = (scip("Svc#"), scip("Svc#`<init>`()."));
    let mut occurrences = vec![
        definition(&[0, 6, 9], &class),
        definition(&[1, 2, 5], &init),
    ];
    let mut old = Vec::new();
    for i in 0..CALLS {
        occurrences.push(usage(&[5, 2 * i, 2 * i + 1], &init));
        old.push(level_one(
            u64::from(i) + 10,
            (3, 1),
            1,
            (5, 2 * i),
            ReferenceKind::TypeUse,
        ));
    }
    let bytes = index("", &[document("src/a.ts", &occurrences)]);
    let started = std::time::Instant::now();
    let outcome = run(&bytes, &one_file(), &constructor_world(), &old);
    assert!(started.elapsed().as_secs() < 20);
    let found = target(&outcome);
    let calls = found.iter().filter(|(_, to, _)| *to == 2).count();
    let types = found.iter().filter(|(_, to, _)| *to == 1).count();
    assert_eq!((calls, types), (CALLS as usize, CALLS as usize));
}

#[test]
fn a_constructor_without_a_type_gives_no_type_use() {
    let mut symbols = constructor_world();
    symbols[1].parent = None;
    let old = [level_one(9, (3, 1), 1, (5, 11), ReferenceKind::TypeUse)];
    let outcome = run(&constructor_index([5, 11, 14]), &one_file(), &symbols, &old);
    assert_eq!(target(&outcome), [(3, 2, ReferenceKind::TypeUse)]);
}

/// A method of an anonymous class (issue #366): `Double parseAsDouble() {` on line 3, inside the
/// symbol 1, which is the span of the method itself. The indexer writes it as `local 4`.
fn member_world() -> Vec<Symbol> {
    vec![
        symbol(1, 1, SymbolKind::Method, "parseAsDouble", ((3, 4), (5, 5))),
        symbol(2, 1, SymbolKind::Function, "use", ((6, 0), (9, 1))),
    ]
}

/// The number of references to the method when the document defines `defs` and uses `local 4`
/// on line 7; `rows` are the lines of the file.
fn member_uses(defs: &[Vec<u8>], rows: &[&str]) -> usize {
    uses_of_members(&member_world(), defs, rows, 1)
}

/// The references to the symbol `target` when the world is `symbols`.
fn uses_of_members(symbols: &[Symbol], defs: &[Vec<u8>], rows: &[&str], target: u64) -> usize {
    let mut all = defs.to_vec();
    all.push(usage(&[7, 10, 23], "local 4"));
    let mut doc = document("src/a.ts", &all);
    doc.extend(varint_field(6, BYTES));
    let bytes = index("", &[doc]);
    let outcome = run_text(&bytes, (&one_file(), symbols, &[]), rows);
    outcome.map_or(0, |o| {
        o.references.iter().filter(|r| r.to.get() == target).count()
    })
}

fn member_rows(declaration: &str) -> Vec<&str> {
    let mut rows = vec![""; 9];
    rows[3] = declaration;
    rows[7] = "          parseAsDouble()";
    rows
}

#[test]
fn a_member_of_an_anonymous_class_is_found_by_its_name_inside_its_span() {
    let defs = [definition(&[3, 11, 24], "local 4")];
    let rows = member_rows("    Double parseAsDouble() {");
    assert_eq!(member_uses(&defs, &rows), 1);
}

#[test]
fn a_local_of_another_name_is_not_the_member() {
    let defs = [definition(&[3, 11, 24], "local 4")];
    let rows = member_rows("    Double parseAsDoubly() {");
    assert_eq!(member_uses(&defs, &rows), 0);
}

#[test]
fn a_member_that_a_global_symbol_already_names_is_not_taken_by_a_local() {
    // The index defines the method itself (`m().`) at its name; a local of the same name in its
    // body (a parameter, a lambda variable) must not become a second target.
    let defs = [
        definition(&[3, 11, 24], &scip("src/a.ts/parseAsDouble().")),
        definition(&[4, 8, 21], "local 4"),
    ];
    let mut rows = member_rows("    Double parseAsDouble() {");
    rows[4] = "        parseAsDouble = 1;";
    assert_eq!(member_uses(&defs, &rows), 0);
}

#[test]
fn a_definition_that_two_members_claim_maps_to_none() {
    // Two methods of the same name whose spans both contain the definition (nested spans).
    let defs = [definition(&[3, 11, 24], "local 4")];
    let rows = member_rows("    Double parseAsDouble() {");
    let mut symbols = member_world();
    symbols.push(symbol(
        3,
        1,
        SymbolKind::Method,
        "parseAsDouble",
        ((2, 0), (5, 9)),
    ));
    assert_eq!(uses_of_members(&symbols, &defs, &rows, 1), 0);
    assert_eq!(uses_of_members(&symbols, &defs, &rows, 3), 0);
}
