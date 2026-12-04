//! Benchmark of the convention check over a whole project (issue #1311, ADR 0183). It runs the
//! real binary (`codeskimr check`) on the generated corpus of about 100k lines of Rust: the same
//! use case as the MCP tool `check_conventions`, which reads the files as they are and compares
//! them with the stored state. The corpus is generated, so it needs no download and is the same on
//! every machine. Budget: `conventions_check_ms`.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use criterion::Criterion;

mod common;

use common::{SCRATCH, build_binary, build_corpus, build_duplicate_corpus, measure, root};

const SAMPLES: usize = 10;
const MEASUREMENT_SECONDS: u64 = 30;
/// The data folder of the check, below the scratch folder.
const DATA_FOLDER: &str = "data-conventions";

/// Runs one check of the whole corpus and returns the time of the process. The check exits with 1
/// if it finds something, which the generated code may; only a failure to run is an error.
fn check_once(binary: &Path, corpus: &Path, data: &Path) -> io::Result<Duration> {
    let started = Instant::now();
    let status = Command::new(binary)
        .current_dir(corpus)
        .args(["check", "--format", "json", "--data-dir"])
        .arg(data)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    let elapsed = started.elapsed();
    match status.code() {
        Some(0 | 1) => Ok(elapsed),
        _ => Err(io::Error::other("the check failed")),
    }
}

/// Measures the check of one corpus under the name `name` of the group `conventions`.
fn check_corpus(criterion: &mut Criterion, binary: &Path, corpus: &Path, name: &str) {
    let data = root().join(SCRATCH).join(DATA_FOLDER);
    measure(
        criterion,
        ("conventions", name),
        (SAMPLES, MEASUREMENT_SECONDS),
        || check_once(binary, corpus, &data),
    );
}

fn main() -> io::Result<()> {
    let scratch = root().join(SCRATCH);
    let binary = build_binary()?;
    let mut criterion = Criterion::default().configure_from_args();
    check_corpus(
        &mut criterion,
        &binary,
        &build_corpus(&scratch)?,
        "check_100k_loc",
    );
    // Near copies and long functions: the duplicate check and the findings have real work.
    check_corpus(
        &mut criterion,
        &binary,
        &build_duplicate_corpus(&scratch)?,
        "check_duplicates_100k_loc",
    );
    criterion.final_summary();
    Ok(())
}
