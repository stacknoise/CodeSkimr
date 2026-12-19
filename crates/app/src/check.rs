//! `codeskimr check`: runs the convention checks over the current folder.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::config::Conventions;
use codeskimr_application::conventions::{
    BASELINE_FILE, Baseline, CheckReport, CheckRequest, ConventionChecker, Finding,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Excerpt, SourceText};
use codeskimr_cli::{CheckArgs, GlobalOptions};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, Principal, RelativePath};
use codeskimr_source::FolderText;

use crate::config_files;
use crate::consts::BASELINE_NEIGHBOUR_SUFFIX;
use crate::locations::Locations;
use crate::principal;
use crate::project_file::lock_project_files;
use crate::wiring::{Analysis, build_analysis};

/// Checks the files named in `args` (everything if none) below `current_dir`.
///
/// Nothing is stored: the files are analysed afresh, so the result shows the code as it is now,
/// not as the last scan saw it. The project's `.codeskimr.toml` in `current_dir` applies.
///
/// # Errors
/// - `PRJ-101` if the current folder cannot be used as a project root.
/// - Any coded failure of the configuration, the language packs or the file discovery.
pub fn run(
    args: &CheckArgs,
    global: &GlobalOptions,
    locations: &Locations,
    current_dir: &Path,
) -> Result<Checked, CodedError> {
    let root = fs::canonicalize(current_dir)
        .ok()
        .and_then(|path| FolderPath::new(path.to_str()?).ok())
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectSourceInvalid))?;
    let paths: Vec<String> = args
        .paths
        .iter()
        .map(|path| below_root(path, &root))
        .collect();
    let report = check_folder(&root, &paths, principal::resolve(), (global, locations))?.report;
    if !args.update_baseline {
        return Ok(Checked {
            report,
            written: None,
        });
    }
    let written = write_baseline(&root, &report)?;
    Ok(Checked {
        report: CheckReport {
            findings: Vec::new(),
            known: [report.known, report.findings].concat(),
            ..report
        },
        written: Some(written),
    })
}

/// What `codeskimr check` did.
#[derive(Debug)]
pub struct Checked {
    /// What the check found; after `--update-baseline` every finding is a known one.
    pub report: CheckReport,
    /// How many findings were written to the baseline file, if it was asked to.
    pub written: Option<usize>,
}

/// Writes every finding of `report`, known and new, as the baseline of the project at `root`
/// (ADR 0142) and tells how many there are.
///
/// # Errors
/// `CFG-108` if the file cannot be written.
pub(crate) fn write_baseline(root: &FolderPath, report: &CheckReport) -> Result<usize, CodedError> {
    let _files = lock_project_files();
    let all: Vec<Finding> = report
        .known
        .iter()
        .chain(&report.findings)
        .cloned()
        .collect();
    let baseline =
        Baseline::of(&all).keeping_notes_of(&Baseline::load(&FolderText, root).unwrap_or_default());
    store_baseline(root, &baseline)?;
    Ok(baseline.len())
}

/// Writes `baseline` as the baseline file of the project at `root`.
///
/// # Errors
/// `CFG-108` if the file cannot be written.
pub(crate) fn store_baseline(root: &FolderPath, baseline: &Baseline) -> Result<(), CodedError> {
    let text = baseline.render()?;
    write_whole(&Path::new(root.as_str()).join(BASELINE_FILE), &text)
        .map_err(|_| CodedError::new(ErrorCode::BaselineNotWritable))
}

/// Reads the baseline file from the folder of the project files and everything else from the
/// folder of the code (they are one folder, except for a Git project, ADR 0255).
struct ProjectText {
    files: FolderPath,
}

impl SourceText for ProjectText {
    fn excerpt(
        &self,
        root: &FolderPath,
        path: &RelativePath,
        range: (u32, u32),
        limits: (u32, u64),
    ) -> Result<Excerpt, CodedError> {
        let from = if path.as_str() == BASELINE_FILE {
            &self.files
        } else {
            root
        };
        FolderText.excerpt(from, path, range, limits)
    }
}

/// The result of `check_folder`.
#[derive(Debug)]
pub struct FolderCheck {
    /// What the check found.
    pub report: CheckReport,
}

/// Checks the files of the folder `root` named in `paths` (everything if none), the way the
/// command and the screen Conventions both do: the files are analysed afresh with the configuration of
/// the folder, and nothing is stored.
///
/// # Errors
/// Any coded failure of the configuration, the language packs or the file discovery.
pub fn check_folder(
    root: &FolderPath,
    paths: &[String],
    principal: Principal,
    context: (&GlobalOptions, &Locations),
) -> Result<FolderCheck, CodedError> {
    check_folder_with((root, root), paths, principal, context, |_| {})
}

/// Like [`check_folder`], with the project files (the configuration and the baseline) in `files`
/// and not in `root`, and with `tweak` applied to the limits first: the preview of a changed
/// limit in the screen Conventions asks what the check would find with it (ADR 0134).
///
/// # Errors
/// Any coded failure of the configuration, the language packs or the file discovery.
pub fn check_folder_with(
    (root, files): (&FolderPath, &FolderPath),
    paths: &[String],
    principal: Principal,
    (global, locations): (&GlobalOptions, &Locations),
    tweak: impl FnOnce(&mut Conventions),
) -> Result<FolderCheck, CodedError> {
    let mut config = config_files::load(locations, global, Some(Path::new(files.as_str())))?;
    tweak(&mut config.conventions);
    let Analysis {
        discovery,
        analyzer,
        ..
    } = build_analysis(&config, locations)?;
    let checker = ConventionChecker::new(
        discovery,
        analyzer,
        Arc::new(ProjectText {
            files: files.clone(),
        }),
        config.conventions,
    );
    let report = checker.check(&CheckRequest {
        principal: &principal,
        root,
        paths,
        stored: None,
    })?;
    Ok(FolderCheck { report })
}

/// Writes `text` into `target` so that a failure half way leaves the old file: the text goes into
/// a neighbour first, which then replaces the file.
fn write_whole(target: &Path, text: &str) -> io::Result<()> {
    let mut neighbour = target.as_os_str().to_owned();
    neighbour.push(BASELINE_NEIGHBOUR_SUFFIX);
    let neighbour = PathBuf::from(neighbour);
    // A stale or planted neighbour (a link, too) is removed, never followed: the file is created
    // new, so the text cannot land in a file that a link points at.
    match fs::remove_file(&neighbour) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&neighbour)?;
    file.write_all(text.as_bytes())?;
    drop(file);
    fs::rename(&neighbour, target).inspect_err(|_| {
        let _ = fs::remove_file(&neighbour);
    })
}

/// The path as the check wants it: an absolute path inside the root loses the root. One outside
/// stays absolute and therefore selects nothing; it must never widen the selection.
fn below_root(path: &Path, root: &FolderPath) -> String {
    let inside: PathBuf = path
        .strip_prefix(root.as_str())
        .map_or_else(|_| path.to_path_buf(), Path::to_path_buf);
    inside.to_string_lossy().into_owned()
}
