//! Mapping of occurrences onto project symbols.

use codeskimr_domain::{
    Confidence, QualifiedName, Reference, ReferenceKind, SourceFile, Symbol, SymbolId, SymbolKind,
};
use codeskimr_scip::{
    Creation, ImportOutcome, ScipError, SnapshotView, convert_columns, decode_index,
    import_references, import_with_creation, import_with_sites,
};

use crate::common::{
    LIMIT, definition, document, file, index, level_one, run_index, scip, span, symbol, usage,
};

/// Decodes `bytes` and imports them into the snapshot, failing below the share `min_mapped`.
pub fn run_with(
    bytes: &[u8],
    snapshot: (&[SourceFile], &[Symbol], &[Reference]),
    min_mapped: f64,
) -> Result<ImportOutcome, ScipError> {
    let decoded = decode_index(bytes, LIMIT).expect("decodes");
    let (files, symbols, references) = snapshot;
    let view = SnapshotView {
        files,
        symbols,
        references,
    };
    import_references(&decoded, &view, min_mapped)
}

/// Like [`run_with`], with the columns converted and the local names read from `lines`, the
/// text of every file.
pub fn run_text(
    bytes: &[u8],
    snapshot: (&[SourceFile], &[Symbol], &[Reference]),
    lines: &[&str],
) -> Result<ImportOutcome, ScipError> {
    let mut decoded = decode_index(bytes, LIMIT).expect("decodes");
    let text: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    convert_columns(&mut decoded, &mut |_| Some(text.clone()));
    let (files, symbols, references) = snapshot;
    let view = SnapshotView {
        files,
        symbols,
        references,
    };
    import_references(&decoded, &view, 0.5)
}

/// Like [`run_with`] with the default share of one half, which must be reached.
pub fn run(
    bytes: &[u8],
    files: &[SourceFile],
    symbols: &[Symbol],
    references: &[Reference],
) -> ImportOutcome {
    run_with(bytes, (files, symbols, references), 0.5).expect("imports")
}

/// Two files: `Svc` with the methods `Run` and `Stop`, and `Caller` with the method `Go`.
pub fn service_world() -> (Vec<SourceFile>, Vec<Symbol>) {
    let files = vec![file(1, "src/a.cs"), file(2, "src/b.cs")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Svc", ((1, 0), (12, 1))),
        symbol(2, 1, SymbolKind::Method, "Run", ((2, 4), (5, 5))),
        symbol(3, 1, SymbolKind::Method, "Stop", ((7, 4), (10, 5))),
        symbol(4, 2, SymbolKind::Class, "Caller", ((0, 0), (9, 1))),
        symbol(5, 2, SymbolKind::Method, "Go", ((1, 4), (8, 5))),
    ];
    (files, symbols)
}

fn targets_of(outcome: &ImportOutcome) -> Vec<u64> {
    outcome.references.iter().map(|r| r.to.get()).collect()
}

pub fn target(outcome: &ImportOutcome) -> Vec<(u64, u64, ReferenceKind)> {
    outcome
        .references
        .iter()
        .map(|r| (r.from.get(), r.to.get(), r.kind))
        .collect()
}

#[test]
fn a_call_becomes_a_certain_verified_reference() {
    let (files, symbols) = service_world();
    let bytes = run_index(&[[3, 12, 15]]);
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(target(&outcome), [(5, 2, ReferenceKind::Call)]);
    let reference = outcome.references.first().expect("one reference");
    assert_eq!(reference.confidence, Confidence::Certain);
    assert!(reference.verified);
    assert_eq!(reference.file.get(), 2);
    assert_eq!(reference.span, span((3, 12), (3, 15)));
    assert_eq!(outcome.stats.mapped, 1);
    assert_eq!(outcome.stats.dropped(), 0);
}

#[test]
fn the_definition_occurrence_is_not_a_reference() {
    let (files, symbols) = service_world();
    let bytes = run_index(&[]);
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(outcome.references, []);
    assert_eq!(outcome.stats.mapped, 0);
}

#[test]
fn the_kind_of_level_one_at_the_same_place_is_kept() {
    let (files, symbols) = service_world();
    let bytes = run_index(&[[3, 12, 15]]);
    let old = [level_one(7, (5, 3), 2, (3, 12), ReferenceKind::Override)];
    let outcome = run(&bytes, &files, &symbols, &old);
    assert_eq!(target(&outcome), [(5, 2, ReferenceKind::Override)]);
}

#[test]
fn without_level_one_the_kind_follows_the_target() {
    let files = vec![file(1, "src/a.cs")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Svc", ((0, 0), (30, 1))),
        symbol(2, 1, SymbolKind::Method, "Run", ((2, 4), (5, 5))),
        symbol(3, 1, SymbolKind::Class, "Config", ((6, 4), (9, 5))),
        symbol(4, 1, SymbolKind::Property, "Name", ((10, 4), (11, 20))),
    ];
    let names = [
        (scip("ns/Svc#Run()."), [2, 8, 11]),
        (scip("ns/Svc#Config#"), [6, 10, 16]),
        (scip("ns/Svc#Name."), [10, 11, 15]),
    ];
    let defs: Vec<_> = names.iter().map(|(s, r)| definition(r, s)).collect();
    let uses: Vec<_> = names
        .iter()
        .zip([[20_u32, 1, 4], [21, 1, 4], [22, 1, 4]])
        .map(|((s, _), r)| usage(&r, s))
        .collect();
    let all: Vec<_> = defs.into_iter().chain(uses).collect();
    let outcome = run(
        &index("", &[document("src/a.cs", &all)]),
        &files,
        &symbols,
        &[],
    );
    assert_eq!(
        target(&outcome),
        [
            (1, 2, ReferenceKind::Call),
            (1, 3, ReferenceKind::TypeUse),
            (1, 4, ReferenceKind::Read),
        ]
    );
}

#[test]
fn overloads_map_by_position() {
    let files = vec![file(1, "src/a.cs"), file(2, "src/b.cs")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Guard", ((0, 0), (20, 1))),
        symbol(2, 1, SymbolKind::Method, "Zero", ((2, 4), (5, 5))),
        symbol(3, 1, SymbolKind::Method, "Zero", ((7, 4), (10, 5))),
        symbol(4, 2, SymbolKind::Method, "Use", ((0, 0), (9, 1))),
    ];
    let first = scip("ns/Guard#Zero().");
    let second = scip("ns/Guard#Zero(+1).");
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 8, 12], &first),
                    definition(&[7, 8, 12], &second),
                ],
            ),
            document(
                "src/b.cs",
                &[usage(&[1, 2, 6], &second), usage(&[2, 2, 6], &first)],
            ),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(
        target(&outcome),
        [(4, 3, ReferenceKind::Call), (4, 2, ReferenceKind::Call)]
    );
}

#[test]
fn nested_chains_constructors_and_qualified_names_map_by_the_last_descriptor() {
    let files = vec![file(1, "src/a.cs"), file(2, "src/b.cs")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "A", ((0, 0), (30, 1))),
        symbol(2, 1, SymbolKind::Class, "B", ((1, 4), (20, 5))),
        symbol(3, 1, SymbolKind::Method, "C", ((2, 8), (4, 9))),
        symbol(4, 1, SymbolKind::Constructor, "A", ((6, 4), (8, 5))),
        symbol(5, 1, SymbolKind::Method, "Dispose", ((22, 4), (24, 5))),
        symbol(6, 2, SymbolKind::Method, "Use", ((0, 0), (9, 1))),
    ];
    let chain = scip("ns/A#B#C().");
    let ctor = scip("ns/A#`.ctor`().");
    let dispose = scip("ns/A#`System.IDisposable.Dispose`().");
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 12, 13], &chain),
                    definition(&[6, 4, 5], &ctor),
                    definition(&[22, 8, 15], &dispose),
                ],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[1, 0, 1], &chain),
                    usage(&[2, 0, 1], &ctor),
                    usage(&[3, 0, 1], &dispose),
                ],
            ),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(targets_of(&outcome), [3, 4, 5]);
}

#[test]
fn a_php_property_with_a_dollar_maps_to_the_property_without_it() {
    let files = vec![file(1, "src/a.php"), file(2, "src/b.php")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Box", ((0, 0), (9, 1))),
        symbol(2, 1, SymbolKind::Property, "size", ((2, 4), (2, 20))),
        symbol(3, 2, SymbolKind::Method, "Use", ((0, 0), (9, 1))),
    ];
    let property = "scip-php composer pkg 1 Box#$size.";
    let bytes = index(
        "",
        &[
            document("src/a.php", &[definition(&[2, 16, 20], property)]),
            document("src/b.php", &[usage(&[3, 8, 12], property)]),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(targets_of(&outcome), [2]);
    assert_eq!(outcome.stats.dropped(), 0);
}

#[test]
fn a_partial_class_maps_to_the_symbol_of_each_file() {
    let files = vec![
        file(1, "src/a.cs"),
        file(2, "src/b.cs"),
        file(3, "src/c.cs"),
    ];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Foo", ((0, 0), (9, 1))),
        symbol(2, 2, SymbolKind::Class, "Foo", ((0, 0), (9, 1))),
        symbol(3, 3, SymbolKind::Method, "Use", ((0, 0), (9, 1))),
    ];
    let foo = scip("ns/Foo#");
    let bytes = index(
        "",
        &[
            document("src/a.cs", &[definition(&[0, 14, 17], &foo)]),
            document("src/b.cs", &[definition(&[0, 14, 17], &foo)]),
            document("src/c.cs", &[usage(&[4, 8, 11], &foo)]),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(targets_of(&outcome), [1, 2]);
    assert_eq!(outcome.stats.mapped, 1);
}

/// An index with a local symbol, a library symbol, a parameter and a project method used in
/// `src/b.cs`, one per line from 3 to 6 at column 12.
fn local_and_library_index() -> Vec<u8> {
    let library = "scip-dotnet nuget System.Runtime 8.0.0 System/Console#WriteLine().";
    index(
        "",
        &[
            document(
                "src/a.cs",
                &[definition(&[2, 16, 19], &scip("ns/Svc#Run()."))],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], "local 4"),
                    usage(&[4, 12, 15], library),
                    usage(&[5, 12, 15], &scip("ns/Svc#Run().(count)")),
                    usage(&[6, 12, 15], &scip("ns/Svc#Run().")),
                ],
            ),
        ],
    )
}

#[test]
fn local_and_library_symbols_are_not_references() {
    let (files, symbols) = service_world();
    let bytes = local_and_library_index();
    let outcome = run_with(&bytes, (&files, &symbols, &[]), 0.0).expect("imports");
    assert_eq!(targets_of(&outcome), [2]);
    assert_eq!(outcome.stats.ignored, 2);
    assert_eq!(outcome.stats.library, 1);
    assert_eq!(outcome.stats.unmapped, 0);
    assert_eq!(outcome.stats.mapped, 1);
}

#[test]
fn a_guess_of_level_one_goes_where_the_index_names_a_symbol_outside_the_project() {
    let (files, symbols) = service_world();
    let bytes = local_and_library_index();
    let guess = |id, line, column| level_one(id, (5, 2), 2, (line, column), ReferenceKind::Call);
    let old = [
        guess(7, 3, 12),
        guess(8, 4, 12),
        // A parameter is no other symbol of a property or method: the guess stays.
        guess(9, 5, 12),
        // The index answers with a project symbol here, so the guess is shadowed, not disowned.
        guess(10, 6, 12),
        // Starts before the occurrence: only overlaps it, so it stays.
        guess(11, 4, 10),
        // No occurrence at all.
        guess(12, 8, 12),
    ];
    let outcome = run_with(&bytes, (&files, &symbols, &old), 0.0).expect("imports");
    let ids: Vec<u64> = outcome.disowned.iter().map(|id| id.get()).collect();
    assert_eq!(ids, [7, 8]);
}

#[test]
fn a_guess_stays_where_the_index_names_a_symbol_of_a_project_that_it_did_not_take_in() {
    // `ns/Svc#Run().` is defined by no document of this index (another project of the folder, run
    // apart from this one), and the guess points at the project method of that name in `Svc`.
    let (files, mut symbols) = service_world();
    for member in &mut symbols[1..3] {
        member.parent = Some(SymbolId::new(1));
    }
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[definition(&[7, 8, 12], &scip("ns/Svc#Stop()."))],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], &scip("ns/Svc#Run().")),
                    usage(&[4, 12, 15], &scip("ns/Other#Run().")),
                    usage(&[6, 12, 16], &scip("ns/Svc#Stop().")),
                ],
            ),
        ],
    );
    let guess = |id, line| level_one(id, (5, 2), 2, (line, 12), ReferenceKind::Call);
    let old = [guess(7, 3), guess(8, 4)];
    let outcome = run_with(&bytes, (&files, &symbols, &old), 0.0).expect("imports");
    let ids: Vec<u64> = outcome.disowned.iter().map(|id| id.get()).collect();
    assert_eq!(ids, [8]);
}

/// An index with the definition of `Svc.Run` in `src/a.cs` and the `usages` in `src/b.cs`.
fn run_defined_and_used(usages: &[Vec<u8>]) -> Vec<u8> {
    index(
        "",
        &[
            document(
                "src/a.cs",
                &[definition(&[2, 16, 19], &scip("ns/Svc#Run()."))],
            ),
            document("src/b.cs", usages),
        ],
    )
}

/// An index of `src/b.cs` with a usage of the library symbol `descriptors` at line 3, column 12.
fn library_use_index(descriptors: &str) -> Vec<u8> {
    let library = format!("scip-dotnet nuget Lib 1.0.0 {descriptors}");
    // One use of a project symbol keeps the import above its minimum.
    run_defined_and_used(&[
        usage(&[3, 12, 15], &library),
        usage(&[6, 12, 15], &scip("ns/Svc#Run().")),
    ])
}

/// The ids of the guesses (one at line 3, column 12 pointing at `App.Run`) that the import drops
/// for a use of the library symbol `descriptors`.
fn disowned_for(descriptors: &str) -> Vec<u64> {
    let (files, symbols) = service_world();
    disowned_in(descriptors, (&files, &symbols))
}

/// The same over the project that the caller built, for a pack that names after namespaces.
fn disowned_in(descriptors: &str, world: (&[SourceFile], &[Symbol])) -> Vec<u64> {
    disowned_named(descriptors, world, false)
}

/// The same, where `names_after_file` says that the pack names symbols after the path of their file.
fn disowned_named(
    descriptors: &str,
    (files, symbols): (&[SourceFile], &[Symbol]),
    names_after_file: bool,
) -> Vec<u64> {
    let decoded = decode_index(&library_use_index(descriptors), LIMIT).expect("decodes");
    let view = SnapshotView {
        files,
        symbols,
        references: &[level_one(7, (5, 2), 2, (3, 12), ReferenceKind::Call)],
    };
    let creation = Creation {
        names_after_file,
        ..Creation::off()
    };
    let outcome = import_with_creation(&decoded, &view, 0.0, &creation).expect("imports");
    outcome.disowned.iter().map(|id| id.get()).collect()
}

#[test]
fn a_namespace_that_the_project_symbol_lacks_tells_a_library_from_a_project_symbol() {
    // `Run` of the project is in `App`; the library names `Run` in `process`, and in `crate/process`
    // (the root of a Rust crate says nothing, the module does): the guess is no stand-in for it.
    assert_eq!(disowned_for("process/Run()."), [7]);
    assert_eq!(disowned_for("crate/process/Run()."), [7]);
}

#[test]
fn a_namespace_that_the_project_symbol_holds_keeps_the_guess() {
    // The same name in the namespace `App` (any case) may be a project of the folder that this run
    // did not take in: the index cannot contradict the guess.
    assert_eq!(disowned_for("App/Run()."), Vec::<u64>::new());
    assert_eq!(disowned_for("app/Run()."), Vec::<u64>::new());
    assert_eq!(disowned_for("Lib/App/Run()."), Vec::<u64>::new());
}

#[test]
fn a_namespace_of_a_library_takes_a_guess_of_the_same_name_away() {
    // `import path from "node:path"`: the index names the namespace `path` of a library at a place
    // where level 1 guessed a project symbol `path`; a namespace of the project keeps the guess.
    assert_eq!(disowned_for("process/Run/"), [7]);
    assert_eq!(disowned_for("App/Run/"), Vec::<u64>::new());
}

/// The service world where the symbols of `src/a.cs` have the qualified names `holders`, as the
/// packs of some languages name them after the path of the file.
fn named_after(holders: &str) -> (Vec<SourceFile>, Vec<Symbol>) {
    let (files, mut symbols) = service_world();
    for symbol in &mut symbols {
        let name = symbol.name.as_str().to_owned();
        let holder = if name == "Svc" { "" } else { "Svc." };
        let qualified = format!("{holders}{holder}{name}");
        symbol.qualified_name = QualifiedName::new(qualified).expect("qualified name");
    }
    (files, symbols)
}

#[test]
fn a_folder_of_the_file_is_no_namespace_that_keeps_the_guess() {
    // The folder `src` is part of the name of the project symbol, but `src/Run().` of a library
    // is not it: the path of the file says nothing (issue #2222).
    let by_path = named_after("src.a.");
    assert_eq!(
        disowned_named("src/Run().", (&by_path.0, &by_path.1), true),
        [7]
    );
    // A namespace that the project declares itself keeps the guess, folder or not.
    let declared = named_after("src.");
    assert_eq!(
        disowned_named("src/Run().", (&declared.0, &declared.1), true),
        Vec::<u64>::new()
    );
}

#[test]
fn a_namespace_that_equals_the_path_of_the_file_stays_a_namespace_for_a_pack_of_namespaces() {
    // `src/a.cs` with `namespace Src` and `class A` gives the holders `src.a`, as a path would: a
    // pack that names after namespaces keeps them, so the library namespace `src` is the project's
    // own namespace and the guess stays (issue #2247).
    let by_namespace = named_after("src.a.");
    assert_eq!(
        disowned_named("src/Run().", (&by_namespace.0, &by_namespace.1), false),
        Vec::<u64>::new()
    );
}

#[test]
fn a_symbol_without_a_namespace_to_compare_keeps_the_guess() {
    assert_eq!(disowned_for("Run()."), Vec::<u64>::new());
    assert_eq!(disowned_for("crate/Run()."), Vec::<u64>::new());
}

#[test]
fn a_member_of_a_type_without_a_name_is_no_project_symbol_and_takes_the_guess_away() {
    // scip-typescript names the property of the type written in a parameter `(props)typeLiteral3:
    // onClose.`: no symbol of the project stands for it, and `App.Run` is not what it names.
    let (files, symbols) = service_world();
    let anonymous = "scip-typescript npm app 1.0.0 src/`b.ts`/Legend().(props)typeLiteral3:Run.";
    let ordinary = "scip-typescript npm app 1.0.0 src/`b.ts`/Legend().(Run)";
    let bytes = run_defined_and_used(&[
        usage(&[3, 12, 15], anonymous),
        usage(&[4, 12, 15], ordinary),
        usage(&[6, 12, 15], &scip("ns/Svc#Run().")),
    ]);
    let guess = |id, line| level_one(id, (5, 2), 2, (line, 12), ReferenceKind::Call);
    let old = [guess(7, 3), guess(8, 4)];
    let outcome = run_with(&bytes, (&files, &symbols, &old), 0.0).expect("imports");
    // The ordinary parameter is ignored and removes nothing (ADR 0182, rule 2).
    let ids: Vec<u64> = outcome.disowned.iter().map(|id| id.get()).collect();
    assert_eq!(ids, [7]);
}

#[test]
fn a_member_of_a_type_without_a_name_that_level_one_knows_keeps_its_mapping() {
    // The index defines the member where level 1 has the project method `Run`: the mapping wins,
    // the use is verified and the guess is shadowed, not removed as a guess about a stranger.
    let (files, symbols) = service_world();
    let named = "scip-typescript npm app 1.0.0 src/`a.ts`/Svc().(props)typeLiteral3:Run.";
    let bytes = index(
        "",
        &[
            document("src/a.cs", &[definition(&[2, 16, 19], named)]),
            document("src/b.cs", &[usage(&[3, 12, 15], named)]),
        ],
    );
    let old = [level_one(7, (5, 2), 2, (3, 12), ReferenceKind::Call)];
    let outcome = run_with(&bytes, (&files, &symbols, &old), 0.0).expect("imports");
    assert_eq!(targets_of(&outcome), [2]);
    assert_eq!(outcome.disowned.len(), 0);
}

#[test]
fn columns_are_stored_as_the_index_gives_them() {
    let (files, symbols) = service_world();
    // The index counts UTF-16 units; the line has two characters of two bytes before the
    // call, so level 1 (bytes) starts two columns later. Nothing is converted: the span is the
    // one of the index and the kind of level 1 is not found.
    let bytes = run_index(&[[3, 12, 15]]);
    let old = [level_one(7, (5, 3), 2, (3, 14), ReferenceKind::Override)];
    let outcome = run(&bytes, &files, &symbols, &old);
    assert_eq!(target(&outcome), [(5, 2, ReferenceKind::Call)]);
    let reference = outcome.references.first().expect("one reference");
    assert_eq!(reference.span, span((3, 12), (3, 15)));
}

#[test]
fn an_occurrence_outside_every_symbol_is_unmapped() {
    let (files, symbols) = service_world();
    let bytes = run_index(&[[3, 12, 15], [90, 0, 3]]);
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(targets_of(&outcome), [2]);
    assert_eq!(outcome.stats.mapped, 1);
    assert_eq!(outcome.stats.unmapped, 1);
}

#[test]
fn the_smallest_enclosing_symbol_is_the_origin() {
    let (files, symbols) = service_world();
    let stop = scip("ns/Svc#Stop().");
    let bytes = index(
        "",
        &[document(
            "src/a.cs",
            &[definition(&[7, 8, 12], &stop), usage(&[3, 10, 14], &stop)],
        )],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(target(&outcome), [(2, 3, ReferenceKind::Call)]);
}

#[test]
fn among_equal_spans_the_kind_that_fits_the_descriptor_wins() {
    let files = vec![file(1, "src/a.cs")];
    let symbols = vec![
        symbol(1, 1, SymbolKind::Class, "Box", ((0, 0), (30, 1))),
        symbol(2, 1, SymbolKind::Method, "Value", ((2, 4), (3, 20))),
        symbol(3, 1, SymbolKind::Property, "Value", ((2, 4), (3, 20))),
    ];
    let value = scip("ns/Box#Value.");
    let bytes = index(
        "",
        &[document(
            "src/a.cs",
            &[definition(&[2, 10, 15], &value), usage(&[20, 1, 6], &value)],
        )],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(target(&outcome), [(1, 3, ReferenceKind::Read)]);
}

#[test]
fn repeated_occurrences_give_one_reference_and_new_ids_follow_the_old() {
    let (files, symbols) = service_world();
    let bytes = run_index(&[[3, 12, 15], [3, 12, 15]]);
    let other = level_one(40, (1, 1), 1, (0, 0), ReferenceKind::Read);
    let outcome = run(&bytes, &files, &symbols, &[other]);
    assert_eq!(outcome.stats.mapped, 2);
    let ids: Vec<_> = outcome.references.iter().map(|r| r.id.get()).collect();
    assert_eq!(ids, [41]);
}

#[test]
fn the_name_in_an_import_statement_is_no_use_and_the_other_uses_stay() {
    let (files, symbols) = service_world();
    let decoded = decode_index(&run_index(&[[0, 12, 15], [3, 12, 15]]), LIMIT).expect("decodes");
    let view = SnapshotView {
        files: &files,
        symbols: &symbols,
        references: &[],
    };
    // Level 1 read the name of an import of file 2 at line 0, columns 10 to 20.
    let sites = [(codeskimr_domain::FileId::new(2), span((0, 10), (0, 20)))];
    let creation = Creation::off();
    let outcome = import_with_sites(&decoded, &view, (0.0, &creation), &sites).expect("imports");
    assert_eq!(target(&outcome), [(5, 2, ReferenceKind::Call)]);
    assert_eq!(outcome.references[0].span, span((3, 12), (3, 15)));
    assert_eq!(outcome.stats.mapped, 1);
    // The range holds every part of a dotted path, not only its start.
    let parts =
        decode_index(&run_index(&[[0, 12, 15], [0, 16, 19], [3, 12, 15]]), LIMIT).expect("decodes");
    let all = import_with_sites(&parts, &view, (0.0, &creation), &sites).expect("imports");
    assert_eq!(target(&all), [(5, 2, ReferenceKind::Call)]);
    // Without the sites the import counts as a use, as before.
    let kept = import_with_sites(&decoded, &view, (0.0, &creation), &[]).expect("imports");
    assert_eq!(kept.references.len(), 2);
}
