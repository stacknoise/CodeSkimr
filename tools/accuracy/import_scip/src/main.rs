//! Measuring tool for `tools/accuracy/measure.py --scip`: maps a SCIP index onto a database that
//! `codeskimr scan` wrote (level 1) and stores the level 2 references in it.
//!
//! It is not part of the product. It never asks for or changes the consent of a project: it calls
//! the public `codeskimr_scip` library on an index that a person made by hand, and writes only into
//! the throw-away database of the measurement.
//!
//! `import_scip <database> <project id> <index.scip> <min_mapped> <source folder> <max_index_bytes> <max_file_bytes> <max_created_symbols> <separator> <library_root> [SCIP kind=symbol kind ...]`
//!
//! Like the product (`ScipImporter`), it converts the columns of documents that are not UTF-8 with
//! the lines of the files in the source folder before the mapping. The limits come from the caller
//! (`measure.py` reads them from `config/default.toml`), and so does the table of the kinds that create
//! symbols (ADR 0055) from the language pack; without a pair nothing is created.

mod causes;

use std::collections::HashSet;
use std::num::NonZeroU32;
use std::path::Path;
use std::process::ExitCode;

use crate::causes::{Causes, causes};
use codeskimr_application::level2::renumbered;
use codeskimr_application::ports::{
    Level2Replacement, ProjectRepository, SnapshotStore, SourceText,
};
use codeskimr_domain::{FolderPath, ProjectId, RelativePath, SnapshotId, SymbolKind};
use codeskimr_scip::{
    Creation, ImportOutcome, ImportStats, SnapshotView, convert_columns, import_with_creation,
    read_index,
};
use codeskimr_source::FolderText;
use codeskimr_storage::SqliteStore;

/// The arguments, in order: database, project id, index, `min_mapped`, source folder,
/// `max_index_bytes`, `max_file_bytes`, `max_created_symbols`, separator, library root.
const ARGUMENTS: usize = 10;
/// Lines of a file from the first one to the last.
const ALL_LINES: (u32, u32) = (1, u32::MAX);

/// What the caller asks for.
struct Job<'a> {
    project: ProjectId,
    index: &'a Path,
    min_mapped: f64,
    root: &'a str,
    max_index_bytes: u64,
    max_file_bytes: u64,
    max_created: usize,
    separator: &'a str,
    library_root: &'a str,
    kinds: Vec<(String, SymbolKind)>,
}

/// The lines of a file below the source folder, as the product reads them for the conversion.
fn lines(job: &Job<'_>, path: &RelativePath) -> Option<Vec<String>> {
    let root = FolderPath::new(job.root).ok()?;
    FolderText
        .excerpt(&root, path, ALL_LINES, (u32::MAX, job.max_file_bytes))
        .ok()
        .map(|excerpt| excerpt.lines)
}

/// Reads the snapshot, maps the index onto it and returns the outcome and the snapshot id.
/// What the import produced, with the split of the uses of namespaces by cause.
struct Imported {
    snapshot: SnapshotId,
    outcome: ImportOutcome,
    causes: Causes,
}

fn import(store: &SqliteStore, job: &Job<'_>) -> Result<Imported, String> {
    let files = store.latest_files(job.project).map_err(|e| chain(&e))?;
    let previous = store.latest_index(job.project).map_err(|e| chain(&e))?;
    let snapshot = files.first().map(|file| file.snapshot).ok_or("no files")?;
    let mut index = read_index(job.index, job.max_index_bytes).map_err(|e| chain(&e))?;
    let known: HashSet<&RelativePath> = files.iter().map(|file| &file.path).collect();
    convert_columns(&mut index, &mut |path| {
        known.contains(path).then(|| lines(job, path)).flatten()
    });
    let view = SnapshotView {
        files: &files,
        symbols: &previous.symbols,
        references: &previous.references,
    };
    let creation = Creation {
        kinds: &job.kinds,
        separator: job.separator,
        max_symbols: job.max_created,
        library_root: job.library_root,
        // The limit of references per import stays at its default, as in the program.
        ..Creation::off()
    };
    let outcome = import_with_creation(&index, &view, job.min_mapped, &creation)
        .map_err(|e| chain(&e))?;
    let causes = causes(&index, &files, &previous.symbols, &outcome);
    Ok(Imported {
        snapshot,
        outcome,
        causes,
    })
}

/// Stores the references of the covered files with fresh ids.
fn replace(
    store: &SqliteStore,
    project: ProjectId,
    snapshot: SnapshotId,
    outcome: ImportOutcome,
) -> Result<(), String> {
    let (first, _) = store.next_free_ids(project).map_err(|e| chain(&e))?;
    let symbol_count = u64::try_from(outcome.symbols.len()).map_err(|e| chain(&e))?;
    let symbol_first = first;
    let first = first.saturating_add(symbol_count);
    let covered = &outcome.covered;
    let (symbols, references) = renumbered(
        &outcome.symbols,
        outcome
            .references
            .iter()
            .filter(|reference| covered.binary_search(&reference.file).is_ok()),
        symbol_first,
        first,
    );
    let replacement = Level2Replacement {
        snapshot,
        files: outcome.covered,
        symbols,
        references,
        disowned: outcome.disowned,
    };
    store
        .replace_level2(replacement)
        .map_err(|e| chain(&e))?;
    Ok(())
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

/// `SCIP kind=symbol kind` pairs.
fn kinds(pairs: &[String]) -> Result<Vec<(String, SymbolKind)>, String> {
    pairs
        .iter()
        .map(|pair| {
            let (scip, kind) = pair.split_once('=').ok_or(format!("not a pair: {pair}"))?;
            let kind = kind
                .parse::<SymbolKind>()
                .map_err(|_| format!("not a kind: {kind}"))?;
            Ok((scip.to_owned(), kind))
        })
        .collect()
}

/// The database and the job that the arguments name.
fn job_of(args: &[String]) -> Result<(&Path, Job<'_>), String> {
    let [
        database,
        project,
        index,
        min_mapped,
        root,
        max_index,
        max_file,
        max_created,
        separator,
        library_root,
        pairs @ ..,
    ] = args
    else {
        return Err(format!("expected {ARGUMENTS} arguments"));
    };
    let job = Job {
        project: ProjectId::new(number(project)?),
        index: Path::new(index),
        min_mapped: number(min_mapped)?,
        root,
        max_index_bytes: number(max_index)?,
        max_file_bytes: number(max_file)?,
        max_created: number(max_created)?,
        separator,
        library_root,
        kinds: kinds(pairs)?,
    };
    Ok((Path::new(database), job))
}

/// The counters as one line of JSON, for `measure.py`.
fn report(stats: ImportStats, created: usize, causes: Causes) -> String {
    format!(
        "{{\"mapped\": {}, \"library\": {}, \"unmapped\": {}, \"outside_scan\": {}, \"ignored\": {}, \"files_replaced\": {}, \"files_unmatched\": {}, \"created\": {}, \"by_cause\": {{\"crate_root\": {}, \"module_file\": {}, \"skipped_namespace\": {}, \"skipped_item\": {}, \"other\": {}}}}}",
        stats.mapped,
        stats.library,
        stats.unmapped,
        stats.outside_scan,
        stats.ignored,
        stats.files_replaced,
        stats.files_unmatched,
        created,
        causes.crate_root,
        causes.module_file,
        causes.skipped_namespace,
        causes.skipped_item,
        stats.unmapped,
    )
}

/// The message of an error and of every error behind it, so that a coded storage error also names the database failure.
fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

fn run(args: &[String]) -> Result<String, String> {
    let (database, job) = job_of(args)?;
    let store = SqliteStore::open(database, NonZeroU32::MIN).map_err(|e| chain(&e))?;
    let Imported {
        snapshot,
        outcome,
        causes,
    } = import(&store, &job)?;
    let stats = outcome.stats;
    let created = outcome.symbols.len();
    replace(&store, job.project, snapshot, outcome)?;
    Ok(report(stats, created, causes))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
