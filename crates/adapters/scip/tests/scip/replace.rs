//! Replacement per file and the threshold of mapped occurrences.

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ReferenceKind;
use codeskimr_scip::{Creation, ScipError, SnapshotView, decode_index, import_with_sites};

use crate::common::{LIMIT, definition, document, index, level_one, run_index, scip, usage};
use crate::mapping::{run, run_with, service_world};

#[test]
fn all_level_one_references_of_a_covered_file_are_replaced() {
    let (files, symbols) = service_world();
    let old = [
        level_one(1, (5, 3), 2, (3, 12), ReferenceKind::Call),
        level_one(2, (5, 3), 2, (6, 0), ReferenceKind::Call),
        level_one(3, (3, 2), 1, (8, 0), ReferenceKind::Read),
    ];
    let outcome = run(&run_index(&[[3, 12, 15]]), &files, &symbols, &old);
    assert!(outcome.references.iter().all(|r| r.verified));
    let places: Vec<_> = outcome
        .references
        .iter()
        .map(|r| (r.file.get(), r.span.start().line))
        .collect();
    assert_eq!(places, [(2, 3)]);
    assert_eq!(outcome.stats.files_replaced, 2);
}

#[test]
fn a_file_without_an_index_keeps_its_level_one_references() {
    let (mut files, mut symbols) = service_world();
    files.push(crate::common::file(3, "src/c.cs"));
    symbols.push(crate::common::symbol(
        6,
        3,
        codeskimr_domain::SymbolKind::Method,
        "Other",
        ((0, 0), (9, 1)),
    ));
    let kept = level_one(9, (6, 2), 3, (4, 4), ReferenceKind::Call);
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call), kept];
    let outcome = run(&run_index(&[[3, 12, 15]]), &files, &symbols, &old);
    assert!(outcome.references.contains(&kept));
    assert!(!outcome.references.iter().any(|r| r.id.get() == 1));
    assert_eq!(outcome.references.len(), 2);
    assert_eq!(outcome.stats.files_replaced, 2);
}

#[test]
fn documents_that_match_no_file_are_counted() {
    let (files, symbols) = service_world();
    let run_symbol = scip("ns/Svc#Run().");
    let bytes = index(
        "",
        &[
            document("src/a.cs", &[definition(&[2, 16, 19], &run_symbol)]),
            document("obj/generated.cs", &[usage(&[1, 1, 2], &run_symbol)]),
        ],
    );
    let outcome = run(&bytes, &files, &symbols, &[]);
    assert_eq!(outcome.stats.files_unmatched, 1);
    assert_eq!(outcome.stats.files_replaced, 1);
}

fn share_bytes() -> Vec<u8> {
    let run_symbol = scip("ns/Svc#Run().");
    let ghost = scip("ns/Ghost#Haunt().");
    let library = "scip-dotnet nuget Lib 1 Lib/Thing#";
    index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 16, 19], &run_symbol),
                    definition(&[90, 4, 9], &ghost),
                ],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], &run_symbol),
                    usage(&[4, 12, 15], &ghost),
                    usage(&[5, 12, 15], &ghost),
                    usage(&[6, 12, 15], library),
                    usage(&[7, 12, 15], library),
                    usage(&[8, 12, 15], library),
                ],
            ),
        ],
    )
}

#[test]
fn a_low_mapping_share_fails_the_index_and_leaves_level_one() {
    let (files, symbols) = service_world();
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let snapshot = (files.as_slice(), symbols.as_slice(), old.as_slice());
    let error = run_with(&share_bytes(), snapshot, 0.5).expect_err("one of three is mapped");
    assert!(matches!(
        error,
        ScipError::MappingTooLow {
            mapped: 1,
            total: 3,
            ..
        }
    ));
    assert_eq!(error.code(), ErrorCode::ScipMappingTooLow);
    let outcome = run_with(&share_bytes(), snapshot, 0.3).expect("a third is enough");
    assert_eq!(outcome.stats.mapped, 1);
    assert_eq!(outcome.stats.unmapped, 2);
    assert_eq!(outcome.stats.library, 3);
}

#[test]
fn an_index_that_covers_no_file_fails() {
    let (files, symbols) = service_world();
    let bytes = index("", &[document("elsewhere/x.cs", &[])]);
    let result = run_with(&bytes, (&files, &symbols, &[]), 0.0);
    assert!(matches!(result, Err(ScipError::MappingTooLow { .. })));
}

#[test]
fn an_index_where_no_use_maps_fails_and_leaves_level_one() {
    let (files, symbols) = service_world();
    let library = "scip-dotnet nuget Lib 1 Lib/Thing#";
    let run_symbol = scip("ns/Svc#Run().");
    let only_library = index("", &[document("src/b.cs", &[usage(&[3, 12, 15], library)])]);
    // The indexer never sets the definition bit, so every symbol looks like a library symbol.
    let no_definition_bit = index(
        "",
        &[
            document("src/a.cs", &[usage(&[2, 16, 19], &run_symbol)]),
            document("src/b.cs", &[usage(&[3, 12, 15], &run_symbol)]),
        ],
    );
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    for bytes in [only_library, no_definition_bit] {
        let result = run_with(&bytes, (&files, &symbols, &old), 0.0);
        assert!(matches!(
            result,
            Err(ScipError::MappingTooLow { mapped: 0, .. })
        ));
    }
}

#[test]
fn the_text_of_a_low_mapping_share_names_the_counts() {
    let (files, symbols) = service_world();
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let error = run_with(&share_bytes(), (&files, &symbols, &old), 0.5).expect_err("too low");
    let text = error.to_string();
    assert!(text.contains("mapped: 1"), "{text}");
    assert!(text.contains("of project symbols: 3"), "{text}");
    assert!(
        text.contains("left out (libraries, skipped folders, ignored): 3"),
        "{text}"
    );
    assert!(text.contains("documents matching a file: 2"), "{text}");
}

#[test]
fn an_index_with_too_few_uses_of_project_symbols_is_too_little_material_not_a_low_share() {
    let (files, symbols) = service_world();
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let decoded = decode_index(&share_bytes(), LIMIT).expect("decodes");
    let view = SnapshotView {
        files: &files,
        symbols: &symbols,
        references: &old,
    };
    let creation = |min_uses| Creation {
        min_uses,
        ..Creation::off()
    };
    let few = import_with_sites(&decoded, &view, (0.5, &creation(10)), &[]);
    let error = few.expect_err("three uses are fewer than ten");
    assert!(matches!(error, ScipError::TooLittleMaterial { total: 3 }));
    assert_eq!(error.code(), ErrorCode::ScipTooLittleMaterial);
    let enough = import_with_sites(&decoded, &view, (0.3, &creation(3)), &[]);
    assert!(enough.is_ok(), "three uses reach a minimum of three");
    let off = import_with_sites(&decoded, &view, (0.5, &creation(0)), &[]);
    assert!(
        matches!(off, Err(ScipError::MappingTooLow { .. })),
        "0 asks for no minimum: the low share fails as before"
    );
}

#[test]
fn a_tiny_index_that_covers_no_file_is_too_little_material() {
    let (files, symbols) = service_world();
    let decoded =
        decode_index(&index("", &[document("elsewhere/x.cs", &[])]), LIMIT).expect("decodes");
    let view = SnapshotView {
        files: &files,
        symbols: &symbols,
        references: &[],
    };
    let creation = |min_uses| Creation {
        min_uses,
        ..Creation::off()
    };
    let tiny = import_with_sites(&decoded, &view, (0.5, &creation(10)), &[]);
    assert!(matches!(tiny, Err(ScipError::TooLittleMaterial { .. })));
    let off = import_with_sites(&decoded, &view, (0.5, &creation(0)), &[]);
    assert!(matches!(off, Err(ScipError::MappingTooLow { .. })));
}

#[test]
fn uses_of_a_variable_at_file_level_stay_out_of_the_share() {
    let (files, symbols) = service_world();
    let run_symbol = scip("ns/Svc#Run().");
    // A script: the index defines a variable in no function or type, and the snapshot holds no
    // symbol for it. Its uses cannot map, and that is no fault of the index.
    let variable = scip("ns/script/value.");
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 16, 19], &run_symbol),
                    definition(&[90, 4, 9], &variable),
                ],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], &run_symbol),
                    usage(&[4, 12, 15], &variable),
                    usage(&[5, 12, 15], &variable),
                    usage(&[6, 12, 15], &variable),
                ],
            ),
        ],
    );
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let outcome = run_with(&bytes, (&files, &symbols, &old), 0.5).expect("one of one is mapped");
    assert_eq!(outcome.stats.mapped, 1);
    assert_eq!(outcome.stats.file_level, 3);
    assert_eq!(outcome.stats.unmapped, 0);
}

#[test]
fn the_text_of_a_failed_share_names_the_paths_that_do_not_fit() {
    let (files, symbols) = service_world();
    let run_symbol = scip("ns/Svc#Run().");
    let ghost = scip("ns/Ghost#Haunt().");
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 16, 19], &run_symbol),
                    definition(&[90, 4, 9], &ghost),
                ],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], &run_symbol),
                    usage(&[4, 12, 15], &ghost),
                    usage(&[5, 12, 15], &ghost),
                ],
            ),
            document("lost/elsewhere.cs", &[usage(&[1, 1, 2], &run_symbol)]),
        ],
    );
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let error = run_with(&bytes, (&files, &symbols, &old), 0.9).expect_err("one of three");
    let text = error.to_string();
    assert!(text.contains("documents without a file: 1"), "{text}");
    assert!(text.contains("lost/elsewhere.cs"), "{text}");
    assert!(text.contains("src/a.cs"), "{text}");
}

#[test]
fn a_variable_inside_a_symbol_without_a_matching_name_stays_unmapped() {
    let (files, symbols) = service_world();
    let run_symbol = scip("ns/Svc#Run().");
    // Defined inside the method `Run`: not at file level, so it is a real gap, not a script.
    let inner = scip("ns/Svc#Run().value.");
    let bytes = index(
        "",
        &[
            document(
                "src/a.cs",
                &[
                    definition(&[2, 16, 19], &run_symbol),
                    definition(&[3, 8, 13], &inner),
                ],
            ),
            document(
                "src/b.cs",
                &[
                    usage(&[3, 12, 15], &run_symbol),
                    usage(&[4, 12, 15], &inner),
                    usage(&[5, 12, 15], &inner),
                ],
            ),
        ],
    );
    let old = [level_one(1, (5, 3), 2, (6, 0), ReferenceKind::Call)];
    let error = run_with(&bytes, (&files, &symbols, &old), 0.5).expect_err("one of three");
    assert!(
        matches!(
            error,
            ScipError::MappingTooLow {
                mapped: 1,
                total: 3,
                ..
            }
        ),
        "{error}"
    );
}
