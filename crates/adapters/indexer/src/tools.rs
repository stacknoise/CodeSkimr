//! Finding a tool and reading its version, without running project code.
//!
//! A tool is looked up in the `PATH` of the user only, never in the project, and a version probe
//! runs in a neutral folder: tools such as the `rustup` proxy or `dotnet` read files of the
//! working folder and may act on them.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{ToolIssue, ToolProblem, ToolSeen, ToolSpec, ToolVersion};

use crate::consts::{
    ERROR_WORD, EXECUTABLE_SUFFIXES, PATH_ENV, PROBE_MAX_MEMORY, PROBE_MAX_OUTPUT, PROBE_TIMEOUT,
    VERSION_EXCERPT_CHARS, WORD_SEPARATOR,
};
use crate::env::{Environment, safe_dirs};
use crate::launcher_version::jar_version;
use crate::process::{Launch, Limits, run_guarded};
use crate::redact::{Redact, excerpt};

/// Finds `program` in `path`, skipping entries that are relative or inside `project_root`.
#[must_use]
pub fn resolve(program: &str, path: &OsStr, project_root: &Path) -> Option<PathBuf> {
    safe_dirs(path, project_root).into_iter().find_map(|dir| {
        EXECUTABLE_SUFFIXES
            .iter()
            .map(|suffix| dir.join([program, suffix].concat()))
            .find(|candidate| candidate.is_file())
    })
}

/// Everything a check needs besides the tool.
#[derive(Clone, Copy)]
pub struct Probe<'a> {
    /// The environment the tool will run with.
    pub env: &'a Environment,
    /// Masks secrets in what a tool printed before it is kept.
    pub redact: Redact,
    /// A folder that belongs to no project, used as working folder.
    pub neutral_dir: &'a Path,
    /// The project folder, which `PATH` must not lead into.
    pub project_root: &'a Path,
    /// The variables of the real home, for the one probe that asks npm where its global packages
    /// are (ADR 0180); no indexer gets them.
    pub npm_home: &'a Environment,
}

/// Why `tool` is not usable, or the version it reported if it is installed and recent enough.
///
/// # Errors
/// The problem: the tool is missing, or its version is too old or cannot be read. A tool that is
/// an npm package is always missing here: it is looked up by its package, never on the `PATH`
/// (see `package::check`).
pub fn check_tool(tool: &ToolSpec, probe: &Probe<'_>) -> Result<ToolSeen, ToolProblem> {
    let problem = |issue| {
        Err(ToolProblem {
            program: tool.program.clone(),
            issue,
        })
    };
    if !tool.npm_package.is_empty() {
        return problem(ToolIssue::Missing);
    }
    let Some(path) = path_of(probe.env) else {
        return problem(ToolIssue::Missing);
    };
    let Some(found) = resolve(&tool.program, &path, probe.project_root) else {
        return problem(ToolIssue::Missing);
    };
    // A program that cannot even print its version is not installed in a usable way, such as the
    // `rustup` shim of a component that was never added (#402) or an indexer that crashes on
    // start. It is reported as found but not runnable, with the line that tells why.
    let output = match version_output(&found, tool, probe) {
        Ok(output) => output,
        Err(failure) => {
            return problem(ToolIssue::NotRunnable {
                output: excerpt(&error_line(&failure), VERSION_EXCERPT_CHARS, probe.redact),
            });
        }
    };
    match reported_version(&output, &found, &tool.program) {
        Some(version) if version >= tool.min_version => Ok(ToolSeen {
            program: tool.program.clone(),
            version,
        }),
        _ => problem(ToolIssue::TooOld {
            found: excerpt(output.trim(), VERSION_EXCERPT_CHARS, probe.redact),
            required: tool.min_version,
        }),
    }
}

/// The version a tool reports. A launcher built by `cs bootstrap --standalone` prints
/// `0.0.0-SNAPSHOT`; its jars name the real version (see `launcher_version`).
fn reported_version(output: &str, found: &Path, program: &str) -> Option<ToolVersion> {
    let version = ToolVersion::find_in(output)?;
    if version == ToolVersion::default() {
        Some(jar_version(found, program).unwrap_or(version))
    } else {
        Some(version)
    }
}

pub(crate) fn path_of(env: &Environment) -> Option<OsString> {
    env.iter()
        .find(|(name, _)| name.to_string_lossy().eq_ignore_ascii_case(PATH_ENV))
        .map(|(_, value)| value.clone())
}

/// The line of a failure that says what went wrong: the first one that names an error (a crash
/// prints its path and source line first), else the first line that says anything.
fn error_line(failure: &str) -> String {
    let lines: Vec<&str> = failure
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    lines
        .iter()
        .copied()
        .find(|line| line.to_lowercase().contains(ERROR_WORD))
        .or_else(|| lines.first().copied())
        .unwrap_or_default()
        .to_owned()
}

/// What the tool prints when asked for its version, console streams joined (`java -version`
/// writes to standard error). The error is what it printed if the command ran but did not
/// succeed; it is empty if the command could not run at all.
fn version_output(program: &Path, tool: &ToolSpec, probe: &Probe<'_>) -> Result<String, String> {
    let launch = Launch {
        program: program.to_path_buf(),
        args: tool.version_args.iter().map(OsString::from).collect(),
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
    match run_guarded(&launch, &CancelToken::new()) {
        Ok(finished) => {
            let text = [finished.stdout_text(), finished.stderr_text()].join(WORD_SEPARATOR);
            if finished.success {
                Ok(text)
            } else {
                Err(text)
            }
        }
        Err(_) => Err(String::new()),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{OsStr, OsString};
    use std::path::Path;

    use codeskimr_application::ports::{ToolIssue, ToolSpec, ToolVersion};

    use super::{Probe, check_tool, error_line, resolve};

    /// A tool with `npm_package` is not looked up on the `PATH`, even if a program of its name is
    /// there (#1368): `cargo` runs this test, so it is on the `PATH` and would pass.
    #[test]
    fn a_tool_that_is_an_npm_package_is_not_found_on_the_path() {
        let env = vec![(
            OsString::from("PATH"),
            std::env::var_os("PATH").unwrap_or_default(),
        )];
        let folder = std::env::temp_dir();
        let probe = Probe {
            env: &env,
            redact: str::to_owned,
            neutral_dir: &folder,
            project_root: &folder,
            npm_home: &env,
        };
        let mut tool = ToolSpec {
            program: "cargo".to_owned(),
            version_args: vec!["--version".to_owned()],
            min_version: ToolVersion::parse("0.0.1").unwrap(),
            tested_version: None,
            npm_package: String::new(),
        };
        assert!(check_tool(&tool, &probe).is_ok());
        tool.npm_package = "pkg".to_owned();
        let problem = check_tool(&tool, &probe).unwrap_err();
        assert!(matches!(problem.issue, ToolIssue::Missing));
    }

    /// A file of the folder the tests run in must not be found through an empty or relative path.
    #[test]
    fn a_program_in_the_working_folder_is_not_found_through_an_empty_or_relative_path() {
        let root = std::env::temp_dir();
        let program = if cfg!(windows) { "Cargo" } else { "Cargo.toml" };
        for path in ["", ".", "./", ".."] {
            assert_eq!(resolve(program, OsStr::new(path), &root), None, "{path:?}");
        }
        assert!(Path::new("Cargo.toml").is_file());
    }

    /// A crash prints the path and the source line before the error: the error line is the one
    /// that is kept.
    #[test]
    fn the_error_line_of_a_crash_is_the_one_that_names_the_error() {
        let crash = "C:\\x\\Env.ts:4\nconst a = 1;\n   ^\n\nSyntaxError: Invalid regular expression\n    at new RegExp";
        assert_eq!(error_line(crash), "SyntaxError: Invalid regular expression");
        assert_eq!(error_line("\n first words \nsecond"), "first words");
        assert_eq!(error_line(""), "");
    }

    /// A launcher that prints `0.0.0-SNAPSHOT` is judged by the version in the names of its jars.
    #[cfg(unix)]
    #[test]
    fn a_development_version_is_replaced_by_the_version_of_the_jars_in_the_launcher() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let name = "snapshot-tool";
        let mut bytes =
            b"#!/bin/sh\necho 'snapshot-tool version 0.0.0-SNAPSHOT'\nexit 0\n".to_vec();
        bytes.extend_from_slice(&crate::launcher_version::tests_support::zip_with(&[
            "jars/snapshot-tool-0.14.2.jar",
        ]));
        let program = folder.path().join(name);
        std::fs::write(&program, bytes).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let env = vec![(OsString::from("PATH"), folder.path().as_os_str().to_owned())];
        let neutral = std::env::temp_dir();
        let probe = Probe {
            env: &env,
            redact: str::to_owned,
            neutral_dir: &neutral,
            project_root: &neutral.join("codeskimr-no-project"),
            npm_home: &env,
        };
        let tool = ToolSpec {
            program: name.to_owned(),
            version_args: vec!["--version".to_owned()],
            min_version: ToolVersion::parse("0.10.0").unwrap(),
            tested_version: None,
            npm_package: String::new(),
        };
        let seen = check_tool(&tool, &probe).unwrap();
        assert_eq!(seen.version, ToolVersion::parse("0.14.2").unwrap());
    }
}
