//! `WalkDiscovery`: ignore rules, languages, change detection, limits, cancellation.
#![allow(missing_docs)]

mod common;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{DiscoveredFile, FileDiscovery};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{FileId, LanguageId, Loc, RelativePath, Scope, SnapshotId, SourceFile};
use codeskimr_source::{DiscoveryConfig, WalkDiscovery};
use common::{TestResult, folder, languages, write};

fn discovery(max_total_bytes: u64) -> TestResult<WalkDiscovery> {
    Ok(WalkDiscovery::new(
        DiscoveryConfig {
            excluded_folders: vec!["target".to_owned()],
            max_total_bytes,
        },
        languages()?,
    ))
}

fn paths(files: &[DiscoveredFile]) -> Vec<&str> {
    files.iter().map(|file| file.path.as_str()).collect()
}

fn stored(file: &DiscoveredFile) -> SourceFile {
    SourceFile {
        id: FileId::new(1),
        snapshot: SnapshotId::new(1),
        path: file.path.clone(),
        language: file.language.clone(),
        content_hash: file.content_hash.clone(),
        loc: Loc(1),
        syntax_problems: Vec::new(),
        legacy_text: false,
    }
}

#[test]
fn finds_known_languages_with_relative_paths() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "src/main.rs", "fn main() {}")?;
    write(dir.path(), "tools/run.PY", "print(1)")?;
    write(dir.path(), "notes.txt", "not code")?;
    let files = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(paths(&files), ["src/main.rs", "tools/run.PY"]);
    assert_eq!(files[0].language.as_str(), "rust");
    assert_eq!(files[1].language.as_str(), "python");
    assert!(files.iter().all(|file| file.changed));
    Ok(())
}

#[test]
fn honours_gitignore_and_excluded_folders() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), ".gitignore", "generated.rs\n")?;
    write(dir.path(), "generated.rs", "fn a() {}")?;
    write(dir.path(), "kept.rs", "fn b() {}")?;
    write(dir.path(), "target/debug/build.rs", "fn c() {}")?;
    write(dir.path(), "a/target/deep.rs", "fn d() {}")?;
    let files = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(paths(&files), ["kept.rs"]);
    Ok(())
}

#[test]
fn marks_only_changed_files() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "same.rs", "fn a() {}")?;
    write(dir.path(), "edited.rs", "fn b() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let previous: Vec<SourceFile> = first.iter().map(stored).collect();
    write(dir.path(), "edited.rs", "fn b() { 1; }")?;
    write(dir.path(), "added.rs", "fn c() {}")?;
    let second =
        discovery(u64::MAX)?.discover(&folder(dir.path())?, &previous, &CancelToken::new())?;
    let changed: Vec<(&str, bool)> = second
        .iter()
        .map(|file| (file.path.as_str(), file.changed))
        .collect();
    assert_eq!(
        changed,
        [("added.rs", true), ("edited.rs", true), ("same.rs", false)]
    );
    Ok(())
}

#[test]
fn equal_content_has_equal_hash() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "fn x() {}")?;
    write(dir.path(), "b.rs", "fn x() {}")?;
    let files = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(files[0].content_hash, files[1].content_hash);
    Ok(())
}

#[test]
fn rejects_a_source_over_the_size_limit() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "0123456789")?;
    write(dir.path(), "b.rs", "0123456789")?;
    let error = discovery(15)?
        .discover(&folder(dir.path())?, &[], &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourceTooLarge);
    Ok(())
}

#[test]
fn missing_folder_is_reported() -> TestResult {
    let dir = tempfile::tempdir()?;
    let error = discovery(u64::MAX)?
        .discover(
            &folder(&dir.path().join("missing"))?,
            &[],
            &CancelToken::new(),
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourcePathNotFound);
    Ok(())
}

#[test]
fn a_cancelled_walk_returns_the_partial_list_as_documented() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "fn a() {}")?;
    let cancel = CancelToken::new();
    cancel.cancel();
    let files = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &cancel)?;
    assert_eq!(files, Vec::new());
    Ok(())
}

#[test]
fn scans_hidden_files_but_never_the_git_folder() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), ".hidden/secret.rs", "fn a() {}")?;
    write(dir.path(), ".git/hooks/x.rs", "fn b() {}")?;
    let files = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(paths(&files), [".hidden/secret.rs"]);
    Ok(())
}

#[test]
fn ignore_files_of_parent_folders_do_not_count() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), ".gitignore", "*.rs\n")?;
    write(dir.path(), "project/code.rs", "fn a() {}")?;
    let root = dir.path().join("project");
    let files = discovery(u64::MAX)?.discover(&folder(&root)?, &[], &CancelToken::new())?;
    assert_eq!(paths(&files), ["code.rs"]);
    Ok(())
}

#[test]
fn files_without_a_known_language_do_not_count_against_the_limit() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "big.bin", &"x".repeat(1_000))?;
    write(dir.path(), "small.rs", "fn a() {}")?;
    let files = discovery(100)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(paths(&files), ["small.rs"]);
    Ok(())
}

#[test]
fn a_changed_language_marks_the_file_changed() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "same.rs", "fn a() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let mut previous: Vec<SourceFile> = first.iter().map(stored).collect();
    previous[0].language = codeskimr_domain::LanguageId::new("other")?;
    let second =
        discovery(u64::MAX)?.discover(&folder(dir.path())?, &previous, &CancelToken::new())?;
    assert!(second[0].changed);
    Ok(())
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_fails_the_run() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir()?;
    write(dir.path(), "locked.rs", "fn a() {}")?;
    let locked = dir.path().join("locked.rs");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))?;
    if std::fs::read(&locked).is_ok() {
        // Running with rights that ignore file modes (for example as root): nothing to test.
        return Ok(());
    }
    let error = discovery(u64::MAX)?
        .discover(&folder(dir.path())?, &[], &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourcePathNotFound);
    Ok(())
}

/// The paths `unchanged_files` keeps for `listed`, with no total size limit.
fn unchanged_names(root: &std::path::Path, listed: &[SourceFile]) -> TestResult<Vec<String>> {
    let unchanged =
        discovery(u64::MAX)?.unchanged_files(&folder(root)?, listed, &CancelToken::new())?;
    Ok(names_of(&unchanged))
}

/// The paths as text.
fn names_of(paths: &[codeskimr_domain::RelativePath]) -> Vec<String> {
    paths.iter().map(|path| path.as_str().to_owned()).collect()
}

#[test]
fn only_the_listed_files_are_checked_and_a_changed_or_missing_one_is_left_out() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "same.rs", "fn a() {}")?;
    write(dir.path(), "edited.rs", "fn b() {}")?;
    write(dir.path(), "gone.rs", "fn c() {}")?;
    write(dir.path(), "other.rs", "fn d() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    // `other.rs` is not in the list: it is neither read nor reported.
    let listed: Vec<SourceFile> = first
        .iter()
        .filter(|file| file.path.as_str() != "other.rs")
        .map(stored)
        .collect();
    write(dir.path(), "edited.rs", "fn b() { 1; }")?;
    std::fs::remove_file(dir.path().join("gone.rs"))?;
    let names = unchanged_names(dir.path(), &listed)?;
    assert_eq!(names, ["same.rs"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_a_listed_file_counts_as_changed() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "real.rs", "fn a() {}")?;
    write(dir.path(), "linked.rs", "fn a() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let listed: Vec<SourceFile> = first.iter().map(stored).collect();
    std::fs::remove_file(dir.path().join("linked.rs"))?;
    std::os::unix::fs::symlink(dir.path().join("real.rs"), dir.path().join("linked.rs"))?;
    let names = unchanged_names(dir.path(), &listed)?;
    assert_eq!(names, ["real.rs"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_named_pipe_in_place_of_a_listed_file_counts_as_changed_and_does_not_block() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "piped.rs", "fn a() {}")?;
    write(dir.path(), "kept.rs", "fn b() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let listed: Vec<SourceFile> = first.iter().map(stored).collect();
    let pipe = dir.path().join("piped.rs");
    std::fs::remove_file(&pipe)?;
    if !std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .is_ok_and(|status| status.success())
    {
        // No `mkfifo` here: nothing to test.
        return Ok(());
    }
    let root = folder(dir.path())?;
    let checker = discovery(u64::MAX)?;
    let (done, result) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        done.send(checker.unchanged_files(&root, &listed, &CancelToken::new()))
            .ok();
    });
    let unchanged = result
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("a named pipe must not block the check")?;
    assert_eq!(names_of(&unchanged), ["kept.rs"]);
    Ok(())
}

#[test]
fn a_file_that_grew_or_that_is_over_the_total_limit_counts_as_changed() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "fn a() {}")?;
    write(dir.path(), "b.rs", "fn b() {}")?;
    let first = discovery(u64::MAX)?.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let listed: Vec<SourceFile> = first.iter().map(stored).collect();
    // Room for one of the two files only: the second is not read and counts as changed.
    let room = "fn a() {}".len() as u64;
    let unchanged =
        discovery(room)?.unchanged_files(&folder(dir.path())?, &listed, &CancelToken::new())?;
    assert_eq!(unchanged.len(), 1);
    // A file that grew no longer matches, whatever the limit is.
    write(dir.path(), "a.rs", &"fn a() {}".repeat(1000))?;
    let names = unchanged_names(dir.path(), &listed)?;
    assert_eq!(names, ["b.rs"]);
    Ok(())
}

#[test]
fn a_scope_keeps_folders_and_languages_out_of_the_walk() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "src/main.rs", "fn main() {}")?;
    write(dir.path(), "docs/note.rs", "fn n() {}")?;
    write(dir.path(), "docs/deep/more.rs", "fn m() {}")?;
    write(dir.path(), "docs_old/kept.rs", "fn k() {}")?;
    write(dir.path(), "tools/run.py", "print(1)")?;
    let scope = Scope::new([LanguageId::new("python")?], [RelativePath::new("docs")?]);
    let walk = discovery(u64::MAX)?;
    let files = walk.discover_scoped(&folder(dir.path())?, &[], &scope, &CancelToken::new())?;
    assert_eq!(paths(&files), ["docs_old/kept.rs", "src/main.rs"]);
    Ok(())
}

#[test]
fn a_file_the_scope_leaves_out_does_not_count_against_the_size_limit() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "src/main.rs", "fn main() {}")?;
    write(dir.path(), "vendor/big.rs", &"fn a() {}\n".repeat(1000))?;
    let scope = Scope::new([], [RelativePath::new("vendor")?]);
    let walk = discovery(100)?;
    let files = walk.discover_scoped(&folder(dir.path())?, &[], &scope, &CancelToken::new())?;
    assert_eq!(paths(&files), ["src/main.rs"]);
    let refused = walk.discover(&folder(dir.path())?, &[], &CancelToken::new());
    assert_eq!(refused.unwrap_err().code(), ErrorCode::SourceTooLarge);
    Ok(())
}

/// C owns `.h`, C++ takes it over in a project that has C++ files and no C files (ADR 0174).
fn shared_header_discovery(chosen: Option<&str>) -> TestResult<WalkDiscovery> {
    let mut map: codeskimr_source::LanguageMap = [
        ("c", LanguageId::new("c")?),
        ("h", LanguageId::new("c")?),
        ("cpp", LanguageId::new("cpp")?),
    ]
    .into_iter()
    .collect();
    map.insert_shared("h", LanguageId::new("cpp")?);
    if let Some(language) = chosen {
        map.choose("h", &LanguageId::new(language)?);
    }
    Ok(WalkDiscovery::new(
        DiscoveryConfig {
            excluded_folders: Vec::new(),
            max_total_bytes: u64::MAX,
        },
        map,
    ))
}

fn language_of<'a>(files: &'a [DiscoveredFile], path: &str) -> Option<&'a str> {
    files
        .iter()
        .find(|file| file.path.as_str() == path)
        .map(|file| file.language.as_str())
}

fn discover_headers(files: &[&str]) -> TestResult<Vec<DiscoveredFile>> {
    discover_headers_as(files, None)
}

fn discover_headers_as(files: &[&str], chosen: Option<&str>) -> TestResult<Vec<DiscoveredFile>> {
    let dir = tempfile::tempdir()?;
    for name in files {
        write(dir.path(), name, "int x;\n")?;
    }
    Ok(
        shared_header_discovery(chosen)?.discover(
            &folder(dir.path())?,
            &[],
            &CancelToken::new(),
        )?,
    )
}

#[test]
fn a_header_is_cpp_in_a_project_with_cpp_files_and_no_c_files() -> TestResult {
    let files = discover_headers(&["a.h", "a.cpp", "sub/b.h"])?;
    assert_eq!(language_of(&files, "a.h"), Some("cpp"));
    assert_eq!(language_of(&files, "sub/b.h"), Some("cpp"));
    Ok(())
}

#[test]
fn a_header_stays_c_with_c_files_without_files_and_when_both_languages_are_there() -> TestResult {
    for names in [
        &["a.h", "a.c"][..],
        &["a.h"][..],
        &["a.h", "a.c", "b.cpp"][..],
    ] {
        let files = discover_headers(names)?;
        assert_eq!(language_of(&files, "a.h"), Some("c"), "{names:?}");
    }
    Ok(())
}

#[test]
fn a_header_that_changes_its_language_counts_as_changed() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.h", "int x;\n")?;
    let discovery = shared_header_discovery(None)?;
    let first = discovery.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    assert_eq!(language_of(&first, "a.h"), Some("c"));
    let before = stored(&first[0]);
    write(dir.path(), "a.cpp", "int y;\n")?;
    let next = discovery.discover(&folder(dir.path())?, &[before], &CancelToken::new())?;
    let header = next.iter().find(|file| file.path.as_str() == "a.h");
    assert_eq!(header.map(|file| file.language.as_str()), Some("cpp"));
    assert_eq!(header.map(|file| file.changed), Some(true));
    Ok(())
}

#[test]
fn an_unchanged_header_with_an_unchanged_language_is_not_changed() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.h", "int x;\n")?;
    write(dir.path(), "a.cpp", "int y;\n")?;
    let discovery = shared_header_discovery(None)?;
    let first = discovery.discover(&folder(dir.path())?, &[], &CancelToken::new())?;
    let header = first
        .iter()
        .find(|file| file.path.as_str() == "a.h")
        .map(stored);
    let next = discovery.discover(
        &folder(dir.path())?,
        &[header.expect("header")],
        &CancelToken::new(),
    )?;
    let again = next.iter().find(|file| file.path.as_str() == "a.h");
    assert_eq!(again.map(|file| file.changed), Some(false));
    Ok(())
}

#[test]
fn a_scope_that_leaves_out_the_settled_language_drops_the_header() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.h", "int x;\n")?;
    write(dir.path(), "a.cpp", "int y;\n")?;
    let scope = Scope::new([LanguageId::new("cpp")?], []);
    let files = shared_header_discovery(None)?.discover_scoped(
        &folder(dir.path())?,
        &[],
        &scope,
        &CancelToken::new(),
    )?;
    assert!(files.is_empty(), "{:?}", paths(&files));
    Ok(())
}

#[test]
fn a_scope_that_leaves_out_c_keeps_the_headers_of_a_cpp_project() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.h", "int x;\n")?;
    write(dir.path(), "a.cpp", "int y;\n")?;
    let scope = Scope::new([LanguageId::new("c")?], []);
    let files = shared_header_discovery(None)?.discover_scoped(
        &folder(dir.path())?,
        &[],
        &scope,
        &CancelToken::new(),
    )?;
    assert_eq!(language_of(&files, "a.h"), Some("cpp"));
    Ok(())
}

/// `scan.header_language` fixes the language of `.h` whatever the project holds (ADR 0174).
#[test]
fn a_chosen_header_language_wins_over_the_files_of_the_project() -> TestResult {
    let mixed = ["a.h", "a.c", "b.cpp"];
    let cpp = discover_headers_as(&mixed, Some("cpp"))?;
    assert_eq!(language_of(&cpp, "a.h"), Some("cpp"));
    let c = discover_headers_as(&["a.h", "b.cpp"], Some("c"))?;
    assert_eq!(language_of(&c, "a.h"), Some("c"));
    Ok(())
}

/// A language that cannot own `.h` is ignored: the project decides as before.
#[test]
fn a_chosen_language_that_cannot_own_headers_is_ignored() -> TestResult {
    let files = discover_headers_as(&["a.h", "b.cpp"], Some("rust"))?;
    assert_eq!(language_of(&files, "a.h"), Some("cpp"));
    Ok(())
}

#[test]
fn an_extension_with_a_dot_is_the_ending_of_the_file_name_and_the_longest_one_wins() -> TestResult {
    // ADR 0313: `module.css` is the CSS module pack, a plain style sheet belongs to nobody.
    let map: codeskimr_source::LanguageMap = [
        ("module.css", LanguageId::new("css")?),
        ("css", LanguageId::new("styles")?),
        ("ts", LanguageId::new("typescript")?),
    ]
    .into_iter()
    .collect();
    let detect = |path: &str| {
        map.detect(std::path::Path::new(path))
            .map(LanguageId::as_str)
    };
    assert_eq!(detect("src/Lists.module.css"), Some("css"));
    assert_eq!(detect("src/LISTS.MODULE.CSS"), Some("css"));
    assert_eq!(detect("src/site.css"), Some("styles"));
    assert_eq!(detect("src/main.ts"), Some("typescript"));
    assert_eq!(detect("src/module"), None);
    Ok(())
}
