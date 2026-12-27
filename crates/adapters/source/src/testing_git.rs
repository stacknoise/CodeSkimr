//! A helper of the tests that make a repository with the `git` program (tests only).

use std::path::Path;
use std::process::Command;

const GIT_PROGRAM: &str = "git";
const AUTHOR: [&str; 4] = [
    "-c",
    "user.name=Ada Lovelace",
    "-c",
    "user.email=ada@example.com",
];

/// Runs `git` with `args` in `dir` as a fixed author and fails the test if it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let status = Command::new(GIT_PROGRAM)
        .current_dir(dir)
        .args(AUTHOR)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "{GIT_PROGRAM} {args:?}");
}
