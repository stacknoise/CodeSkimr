//! An npm package that is installed globally (ADR 0180): where it is, and which version.
//!
//! The folder comes from `npm root -g`, run in a neutral folder and never in the project (an
//! `.npmrc` of the project could redirect it), with the environment of the indexer, which holds
//! neither `NODE_OPTIONS` nor `NPM_CONFIG_*`. A folder that is not absolute or lies inside the
//! project is not used.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{ToolIssue, ToolProblem, ToolSeen, ToolSpec, ToolVersion};

use crate::consts::{
    MAX_PACKAGE_JSON_BYTES, NPM_PROGRAM, NPM_ROOT_ARGS, PACKAGE_JSON, PACKAGE_VERSION_KEY,
    PROBE_MAX_MEMORY, PROBE_MAX_OUTPUT, PROBE_TIMEOUT,
};
use crate::process::{Launch, Limits, run_guarded};
use crate::tools::{Probe, path_of, resolve};

/// Where a package is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The folder of the global packages, which `NODE_PATH` names.
    pub root: PathBuf,
    /// The folder of the package.
    pub folder: PathBuf,
    /// The version in its `package.json`.
    pub version: ToolVersion,
}

/// The installation of the package of `tool`, or why there is none.
///
/// # Errors
/// `Missing` if npm or the package is not found or lies where it must not, `TooOld` if the version
/// is too old or cannot be read.
pub fn check(tool: &ToolSpec, probe: &Probe<'_>) -> Result<ToolSeen, ToolProblem> {
    let problem = |issue| ToolProblem {
        program: tool.program.clone(),
        issue,
    };
    let root = global_root(probe).ok_or_else(|| problem(ToolIssue::Missing))?;
    let folder =
        package_folder(&root, &tool.npm_package).ok_or_else(|| problem(ToolIssue::Missing))?;
    let text = read_package_json(&folder).ok_or_else(|| problem(ToolIssue::Missing))?;
    match version_of(&text) {
        Some(version) if version >= tool.min_version => Ok(ToolSeen {
            program: tool.program.clone(),
            version,
        }),
        found => Err(problem(ToolIssue::TooOld {
            found: found.map(|version| version.to_string()).unwrap_or_default(),
            required: tool.min_version,
        })),
    }
}

/// Where the package of `tool` is installed.
#[must_use]
pub fn locate(tool: &ToolSpec, probe: &Probe<'_>) -> Option<Installed> {
    let root = global_root(probe)?;
    let folder = package_folder(&root, &tool.npm_package)?;
    let version = version_of(&read_package_json(&folder)?)?;
    Some(Installed {
        root,
        folder,
        version,
    })
}

/// The folder of the global packages, from `npm root -g`.
fn global_root(probe: &Probe<'_>) -> Option<PathBuf> {
    let path = path_of(probe.env)?;
    let npm = resolve(NPM_PROGRAM, &path, probe.project_root)?;
    let launch = Launch {
        program: npm,
        args: NPM_ROOT_ARGS.iter().map(OsString::from).collect(),
        env: probe.env.clone(),
        cwd: probe.neutral_dir.to_path_buf(),
        limits: Limits {
            timeout: PROBE_TIMEOUT,
            max_memory_bytes: PROBE_MAX_MEMORY,
            max_output_bytes: PROBE_MAX_OUTPUT,
        },
        watch_dir: None,
        note_dir: None,
    };
    let finished = run_guarded(&launch, &CancelToken::new()).ok()?;
    if !finished.success {
        return None;
    }
    let text = finished.stdout_text();
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    outside_project(Path::new(line), probe.project_root)
}

/// `root` if it is absolute, exists and does not lie inside the project.
fn outside_project(root: &Path, project: &Path) -> Option<PathBuf> {
    if !root.is_absolute() {
        return None;
    }
    let real = fs::canonicalize(root).ok()?;
    let project = fs::canonicalize(project).ok()?;
    (!real.starts_with(&project)).then_some(real)
}

/// The folder of `package` below `root`, if it is a folder that stays below `root`.
fn package_folder(root: &Path, package: &str) -> Option<PathBuf> {
    let folder = fs::canonicalize(root.join(package)).ok()?;
    (folder.starts_with(root) && folder.is_dir()).then_some(folder)
}

fn read_package_json(folder: &Path) -> Option<String> {
    let file = folder.join(PACKAGE_JSON);
    let meta = fs::metadata(&file).ok()?;
    if !meta.is_file() || meta.len() > MAX_PACKAGE_JSON_BYTES {
        return None;
    }
    fs::read_to_string(file).ok()
}

/// The value of the key `"version"` in the text of a `package.json`.
fn version_of(text: &str) -> Option<ToolVersion> {
    let after = text.split_once(PACKAGE_VERSION_KEY)?.1;
    let value = after.split('"').nth(1)?;
    ToolVersion::parse(value)
}
