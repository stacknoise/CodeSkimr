//! Tests of the writer of the tree of a base commit (ADR 0305): its limits and the attacks a
//! foreign tree can make (tests only).

use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use codeskimr_codes::Coded;
use codeskimr_domain::{CommitHash, RelativePath};

use crate::base_work::{BaseLimits, BaseTarget, BaseWritten, write_base_tree};
use crate::pack_tests::add_pack_bomb;
use crate::testing_git::git;

const ROOMY: BaseLimits = BaseLimits {
    entries: 10_000,
    files: 1_000,
    bytes: 1_000_000,
    file_bytes: 100_000,
    depth: 10,
    millis: 60_000,
};
const FREE: u64 = u64::MAX;
const REGULAR: &str = "100644";
const LINK: &str = "120000";
const SUBMODULE: &str = "160000";
const FOLDER: &str = "040000";

/// Runs git in `dir` with `input` on stdin and returns what it printed, without the line end.
fn out(dir: &Path, args: &[&str], input: impl AsRef<[u8]>) -> String {
    let mut child = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=Ada Lovelace",
            "-c",
            "user.email=ada@example.com",
        ])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_ref())
        .unwrap();
    let done = child.wait_with_output().unwrap();
    assert!(done.status.success(), "git {args:?}");
    String::from_utf8(done.stdout).unwrap().trim().to_owned()
}

fn init() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    dir
}

fn blob(dir: &Path, text: &str) -> String {
    out(dir, &["hash-object", "-w", "--stdin"], text)
}

/// One line of a tree: mode, the id of the object and the name.
type Item<'a> = (&'a str, String, &'a str);

fn tree(dir: &Path, items: &[Item<'_>]) -> String {
    let mut lines = String::new();
    for (mode, id, name) in items {
        let kind = match *mode {
            FOLDER => "tree",
            SUBMODULE => "commit",
            _ => "blob",
        };
        writeln!(lines, "{mode} {kind} {id}\t{name}").unwrap();
    }
    out(dir, &["mktree", "--missing"], &lines)
}

fn commit(dir: &Path, tree: &str) -> CommitHash {
    let id = out(dir, &["commit-tree", tree, "-m", "base"], "");
    CommitHash::new(id).unwrap()
}

/// A clone whose only commit holds `items`.
fn clone_with(items: &[Item<'_>]) -> (tempfile::TempDir, CommitHash) {
    let dir = init();
    let root = tree(dir.path(), items);
    let commit = commit(dir.path(), &root);
    (dir, commit)
}

fn file(dir: &Path, text: &str, name: &'static str) -> Item<'static> {
    (REGULAR, blob(dir, text), name)
}

struct Run {
    work: tempfile::TempDir,
    result: Result<BaseWritten, codeskimr_application::error::CodedError>,
}

impl Run {
    fn folder(&self) -> PathBuf {
        self.work.path().join("base")
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.folder())
            .map(|entries| {
                entries
                    .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn written(&self) -> BaseWritten {
        *self.result.as_ref().unwrap()
    }
}

fn write_with(
    clone: &tempfile::TempDir,
    commit: &CommitHash,
    sub: Option<&str>,
    limits: &BaseLimits,
) -> Run {
    let work = tempfile::tempdir().unwrap();
    let folder = work.path().join("base");
    let sub = sub.map(|s| RelativePath::new(s).unwrap());
    let target = BaseTarget {
        folder: &folder,
        apart_from: &[],
        free_bytes: FREE,
    };
    let result = write_base_tree(clone.path(), (commit, sub.as_ref()), &target, limits);
    Run { work, result }
}

fn write(clone: &tempfile::TempDir, commit: &CommitHash) -> Run {
    write_with(clone, commit, None, &ROOMY)
}

#[test]
fn the_files_and_folders_of_the_tree_are_written_as_they_are() {
    let dir = init();
    let inner = tree(dir.path(), &[file(dir.path(), "inner", "b.txt")]);
    let root = tree(
        dir.path(),
        &[
            file(dir.path(), "top", "a.txt"),
            (FOLDER, inner, "src"),
            ("100755", blob(dir.path(), "#!/bin/sh"), "run.sh"),
        ],
    );
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.written().files, 3);
    assert_eq!(run.names(), ["a.txt", "run.sh", "src"]);
    assert_eq!(
        fs::read_to_string(run.folder().join("src/b.txt")).unwrap(),
        "inner"
    );
    assert_eq!(run.written().bytes, "top".len() as u64 + 5 + 9);
}

#[test]
fn a_link_a_submodule_and_a_name_that_is_a_place_are_skipped_and_counted() {
    let dir = init();
    let outside = blob(dir.path(), "/etc/passwd");
    let root = tree(
        dir.path(),
        &[
            file(dir.path(), "ok", "ok.txt"),
            (LINK, outside, "link-to-file"),
            (LINK, blob(dir.path(), "../.."), "link-to-folder"),
            (SUBMODULE, "1".repeat(40), "module"),
        ],
    );
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.names(), ["ok.txt"]);
    assert_eq!(run.written().skipped, 3);
}

#[test]
fn a_name_that_is_not_harmless_on_every_system_is_never_written() {
    let bad = [
        "..",
        ".git",
        ".GIT",
        "git~1",
        "GIT~2",
        ".git.",
        ".git ",
        "a.txt:stream",
        "CON.txt",
        "nul",
        "aux",
        "COM1",
        "lpt9.log",
        "a\\b",
        "tab\there",
        "trailing.",
        "space ",
        "q?",
        ".gi\u{200c}t",
        "\u{feff}.git",
        ".g\u{206a}it",
        "a\u{202e}txt",
    ];
    let dir = init();
    let mut items = vec![file(dir.path(), "ok", "ok.txt")];
    let id = blob(dir.path(), "bad");
    items.extend(bad.iter().map(|name| (REGULAR, id.clone(), *name)));
    let root = tree(dir.path(), &items);
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.names(), ["ok.txt"], "only the harmless name is there");
    assert_eq!(run.written().skipped, u64::try_from(bad.len()).unwrap());
    let escaped = run.work.path().join("a.txt:stream");
    assert!(!escaped.exists());
}

#[test]
fn the_project_files_of_the_program_are_never_written_in_any_folder() {
    let dir = init();
    let inner = tree(
        dir.path(),
        &[
            file(dir.path(), "x", ".codeskimr.toml"),
            file(dir.path(), "x", ".CodeSkimr-Baseline.toml"),
            file(dir.path(), "y", "keep.txt"),
        ],
    );
    let root = tree(
        dir.path(),
        &[
            file(dir.path(), "x", ".codeskimr.toml"),
            file(dir.path(), "x", ".codeskimr-baseline.toml"),
            file(dir.path(), "*.txt", ".gitattributes"),
            (FOLDER, inner, "sub"),
        ],
    );
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.names(), [".gitattributes", "sub"]);
    assert_eq!(fs::read_dir(run.folder().join("sub")).unwrap().count(), 1);
    assert_eq!(run.written().skipped, 4);
}

#[test]
fn two_names_that_differ_only_by_case_or_unicode_form_are_one_and_the_first_wins() {
    let dir = init();
    let composed = "caf\u{e9}.txt";
    let decomposed = "cafe\u{301}.txt";
    let items = [
        file(dir.path(), "first", "Readme.md"),
        file(dir.path(), "second", "README.md"),
        file(dir.path(), "third", composed),
        file(dir.path(), "fourth", decomposed),
    ];
    let mut sorted = items.to_vec();
    sorted.sort_by(|a, b| a.2.as_bytes().cmp(b.2.as_bytes()));
    let root = tree(dir.path(), &sorted);
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.written().files, 2);
    assert_eq!(run.written().skipped, 2);
    assert_eq!(run.names().len(), 2);
}

#[test]
fn a_path_over_the_longest_path_is_skipped() {
    let dir = init();
    let mut inner = tree(dir.path(), &[file(dir.path(), "deep", "f.txt")]);
    let long = "n".repeat(200);
    let name: &'static str = Box::leak(long.into_boxed_str());
    for _ in 0..2 {
        inner = tree(dir.path(), &[(FOLDER, inner, name)]);
    }
    let root = tree(
        dir.path(),
        &[(FOLDER, inner, name), file(dir.path(), "x", "ok.txt")],
    );
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert!(run.written().skipped >= 1, "the third level does not fit");
    assert!(run.names().contains(&"ok.txt".to_owned()));
}

#[test]
fn a_tree_over_a_limit_stops_with_the_code_and_leaves_nothing_behind() {
    let dir = init();
    let items: Vec<Item<'static>> = (0..5)
        .map(|n| {
            let name: &'static str = Box::leak(format!("f{n}.txt").into_boxed_str());
            file(dir.path(), "0123456789", name)
        })
        .collect();
    let root = tree(dir.path(), &items);
    let commit = commit(dir.path(), &root);
    let few = BaseLimits { files: 3, ..ROOMY };
    let small = BaseLimits { bytes: 25, ..ROOMY };
    for limits in [few, small] {
        let run = write_with(&dir, &commit, None, &limits);
        let error = run.result.as_ref().unwrap_err();
        assert_eq!(error.code().entry().id, "CMP-405");
        assert!(
            !run.folder().exists(),
            "a failed writing removes its folder"
        );
    }
}

#[test]
fn a_tree_too_deep_or_too_slow_stops_and_a_single_big_file_is_skipped() {
    let dir = init();
    let one = tree(dir.path(), &[file(dir.path(), "x", "f.txt")]);
    let two = tree(dir.path(), &[(FOLDER, one, "b")]);
    let root = tree(
        dir.path(),
        &[
            (FOLDER, two, "a"),
            file(dir.path(), &"z".repeat(50), "big.txt"),
        ],
    );
    let commit = commit(dir.path(), &root);
    let shallow = BaseLimits { depth: 1, ..ROOMY };
    let slow = BaseLimits { millis: 0, ..ROOMY };
    for limits in [shallow, slow] {
        let run = write_with(&dir, &commit, None, &limits);
        assert_eq!(
            run.result.as_ref().unwrap_err().code().entry().id,
            "CMP-405"
        );
        assert!(!run.folder().exists());
    }
    let small_files = BaseLimits {
        file_bytes: 10,
        ..ROOMY
    };
    let run = write_with(&dir, &commit, None, &small_files);
    assert_eq!(run.written().files, 1);
    assert_eq!(run.written().skipped, 1);
}

#[test]
fn a_pack_with_a_delta_bomb_is_not_inflated_and_nothing_is_written() {
    let dir = init();
    git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "one"]);
    let bomb = add_pack_bomb(dir.path(), 40 * 1024 * 1024);
    let run = write(&dir, &CommitHash::new(bomb).unwrap());
    assert_eq!(
        run.result.as_ref().unwrap_err().code().entry().id,
        "SRC-201"
    );
    assert!(!run.folder().exists());
}

#[test]
fn only_the_sub_path_is_written_and_a_link_as_sub_path_is_not_found() {
    let dir = init();
    let inner = tree(dir.path(), &[file(dir.path(), "in", "in.txt")]);
    let root = tree(
        dir.path(),
        &[
            file(dir.path(), "out", "out.txt"),
            (FOLDER, inner, "web"),
            (LINK, blob(dir.path(), "web"), "alias"),
        ],
    );
    let commit = commit(dir.path(), &root);
    let run = write_with(&dir, &commit, Some("web"), &ROOMY);
    assert_eq!(run.names(), ["in.txt"]);
    for missing in ["alias", "nowhere", "out.txt"] {
        let run = write_with(&dir, &commit, Some(missing), &ROOMY);
        assert_eq!(
            run.result.as_ref().unwrap_err().code().entry().id,
            "SRC-201"
        );
    }
}

#[test]
fn the_work_folder_may_not_lie_in_the_clone_or_the_project_and_needs_room() {
    let (clone, commit) = clone_with(&[]);
    let project = tempfile::tempdir().unwrap();
    let apart = [project.path()];
    let work = tempfile::tempdir().unwrap();
    let cases: [(PathBuf, u64); 4] = [
        (clone.path().join("base"), FREE),
        (project.path().join("base"), FREE),
        (clone.path().to_path_buf(), FREE),
        (work.path().join("base"), ROOMY.bytes),
    ];
    for (folder, free) in cases {
        let target = BaseTarget {
            folder: &folder,
            apart_from: &apart,
            free_bytes: free,
        };
        let error = write_base_tree(clone.path(), (&commit, None), &target, &ROOMY).unwrap_err();
        assert_eq!(error.code().entry().id, "CMP-405", "{folder:?}");
    }
    assert!(!clone.path().join("base").exists());
    assert!(!work.path().join("base").exists());
    let existing = work.path().join("there");
    fs::create_dir(&existing).unwrap();
    let target = BaseTarget {
        folder: &existing,
        apart_from: &[],
        free_bytes: FREE,
    };
    assert!(write_base_tree(clone.path(), (&commit, None), &target, &ROOMY).is_err());
}

#[test]
fn the_clone_is_not_changed_by_the_writing() {
    let dir = init();
    let root = tree(dir.path(), &[file(dir.path(), "x", "a.txt")]);
    let commit = commit(dir.path(), &root);
    let listing = |path: &Path| {
        let mut all: Vec<_> = walk(path);
        all.sort();
        all
    };
    let before = listing(dir.path());
    let run = write(&dir, &commit);
    assert_eq!(run.written().files, 1);
    assert_eq!(before, listing(dir.path()));
}

fn walk(path: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap().path();
        if entry.is_dir() {
            all.extend(walk(&entry));
        }
        all.push(entry);
    }
    all
}

#[cfg(unix)]
#[test]
fn the_folder_and_the_files_belong_to_the_user_alone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = init();
    let inner = tree(dir.path(), &[file(dir.path(), "in", "in.txt")]);
    let root = tree(
        dir.path(),
        &[(FOLDER, inner, "web"), file(dir.path(), "x", "a.txt")],
    );
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(run.folder()), 0o700);
    assert_eq!(mode(run.folder().join("web")), 0o700);
    assert_eq!(mode(run.folder().join("a.txt")), 0o600);
    assert_eq!(mode(run.folder().join("web/in.txt")), 0o600);
}

fn target_error(clone: &Path, commit: &CommitHash, folder: &Path) -> String {
    let target = BaseTarget {
        folder,
        apart_from: &[],
        free_bytes: FREE,
    };
    let error = write_base_tree(clone, (commit, None), &target, &ROOMY).unwrap_err();
    error.code().entry().id.to_owned()
}

#[test]
fn a_work_folder_that_reaches_the_clone_by_dots_or_by_a_link_is_refused() {
    let (clone, commit) = clone_with(&[]);
    let work = tempfile::tempdir().unwrap();
    let sneaky = work
        .path()
        .join("..")
        .join(clone.path().file_name().unwrap())
        .join("base");
    assert_eq!(target_error(clone.path(), &commit, &sneaky), "CMP-405");
    assert!(!clone.path().join("base").exists());
    #[cfg(unix)]
    {
        let alias = work.path().join("alias");
        std::os::unix::fs::symlink(clone.path(), &alias).unwrap();
        assert_eq!(
            target_error(clone.path(), &commit, &alias.join("base")),
            "CMP-405"
        );
        assert!(!clone.path().join("base").exists());
    }
}

#[test]
fn a_tree_that_names_an_object_that_is_not_there_is_a_failure_and_not_a_smaller_tree() {
    let dir = init();
    let missing = (REGULAR, "7".repeat(40), "gone.txt");
    let root = tree(dir.path(), &[file(dir.path(), "ok", "ok.txt"), missing]);
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(
        run.result.as_ref().unwrap_err().code().entry().id,
        "CMP-405"
    );
    assert!(!run.folder().exists());
}

#[test]
fn a_tree_that_points_to_one_subtree_many_times_is_stopped_by_the_limit_of_entries() {
    let dir = init();
    let mut inner = tree(dir.path(), &[file(dir.path(), "x", "f.txt")]);
    for _ in 0..8 {
        let names: Vec<String> = (0..4).map(|n| format!("d{n}")).collect();
        let items: Vec<Item<'_>> = names
            .iter()
            .map(|name| (FOLDER, inner.clone(), name.as_str()))
            .collect();
        inner = tree(dir.path(), &items);
    }
    let commit = commit(dir.path(), &inner);
    let few = BaseLimits {
        entries: 500,
        ..ROOMY
    };
    let run = write_with(&dir, &commit, None, &few);
    assert_eq!(
        run.result.as_ref().unwrap_err().code().entry().id,
        "CMP-405"
    );
    assert!(!run.folder().exists());
}

#[test]
fn a_name_that_is_not_text_is_skipped() {
    let dir = init();
    let id = blob(dir.path(), "x");
    let mut lines = format!("100644 blob {id}\tok.txt\n").into_bytes();
    lines.extend_from_slice(format!("100644 blob {id}\tbad").as_bytes());
    lines.extend_from_slice(&[0xff, 0xfe]);
    lines.extend_from_slice(b"\n");
    let root = out(dir.path(), &["mktree", "--missing"], lines);
    let commit = commit(dir.path(), &root);
    let run = write(&dir, &commit);
    assert_eq!(run.names(), ["ok.txt"]);
    assert_eq!(run.written().skipped, 1);
}
