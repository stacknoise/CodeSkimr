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
use codeskimr_application::ports::ToolVersion;
use codeskimr_application::ports::{ToolIssue, ToolProblem, ToolSeen, ToolSpec};

use crate::consts::{
    DRIVE_COLON, MAX_PACKAGE_JSON_BYTES, NPM_PROGRAM, NPM_ROOT_ARGS, PACKAGE_JSON,
    PACKAGE_VERSION_KEY, PROBE_MAX_MEMORY, PROBE_MAX_OUTPUT, PROBE_TIMEOUT, VERBATIM_PREFIX,
    WINDOWS_SEPARATOR,
};
use crate::env::Environment;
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
    // The paths go to Node.js as grants and as `NODE_PATH`: on Windows the verbatim form that
    // `canonicalize` gives does not match the path that Node resolves a file to.
    let (root, folder) = absolute_pair(plain(root), plain(folder))?;
    Some(Installed {
        root,
        folder,
        version,
    })
}

/// `path` without the verbatim prefix (`\\?\C:\x` is `C:\x`) that `canonicalize` adds on Windows;
/// only the form with a drive letter is shortened, every other one keeps it.
fn plain(path: PathBuf) -> PathBuf {
    let shortened = path
        .to_str()
        .and_then(|text| text.strip_prefix(VERBATIM_PREFIX))
        .filter(|rest| starts_with_drive(rest));
    match shortened {
        Some(rest) => PathBuf::from(rest),
        None => path,
    }
}

/// The two paths if both are absolute, `None` otherwise: a grant or a `NODE_PATH` that is relative
/// would mean something else in every folder the process is started in.
fn absolute_pair(root: PathBuf, folder: PathBuf) -> Option<(PathBuf, PathBuf)> {
    (root.is_absolute() && folder.is_absolute()).then_some((root, folder))
}

/// Whether a path starts with a drive letter, a colon and a backslash (`C:\`); any other verbatim form
/// (`UNC\`, `Volume{...}\`) keeps its prefix.
fn starts_with_drive(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && chars.next() == Some(DRIVE_COLON)
        && chars.next() == Some(WINDOWS_SEPARATOR)
}

/// The folder of the global packages, from `npm root -g`.
fn global_root(probe: &Probe<'_>) -> Option<PathBuf> {
    let path = path_of(probe.env)?;
    let npm = resolve(NPM_PROGRAM, &path, probe.project_root)?;
    let launch = Launch {
        program: npm,
        args: NPM_ROOT_ARGS.iter().map(OsString::from).collect(),
        env: with_real_home(probe),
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

/// The environment of the probe with the variables of the real home in place of the empty one.
fn with_real_home(probe: &Probe<'_>) -> Environment {
    let mut env = probe.env.clone();
    env.retain(|(name, _)| {
        !probe
            .npm_home
            .iter()
            .any(|(real, _)| real.eq_ignore_ascii_case(name))
    });
    env.extend(probe.npm_home.iter().cloned());
    env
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

/// The top-level field `version` of a `package.json`.
fn version_of(text: &str) -> Option<ToolVersion> {
    let json: serde_json::Value = serde_json::from_str(text).ok()?;
    ToolVersion::parse(json.get(PACKAGE_VERSION_KEY)?.as_str()?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{absolute_pair, outside_project, package_folder, plain, version_of};

    #[test]
    fn the_version_is_the_top_level_field_and_nothing_else() {
        let text =
            r#"{"description":"\"version\": \"9.9.9\"","version":"2.1.0","x":{"version":"7.0.0"}}"#;
        assert_eq!(version_of(text).unwrap().to_string(), "2.1.0");
        assert!(version_of("not json").is_none());
        assert!(version_of(r#"{"name":"x"}"#).is_none());
    }

    #[test]
    fn the_verbatim_prefix_of_a_drive_path_is_taken_off() {
        use std::path::PathBuf;
        assert_eq!(
            plain(PathBuf::from(r"\\?\C:\g\node_modules")),
            PathBuf::from(r"C:\g\node_modules")
        );
        let network = PathBuf::from(r"\\?\UNC\host\share");
        assert_eq!(plain(network.clone()), network);
        for other in [
            r"\\?\Volume{1}\x",
            r"\\?\GLOBALROOT\Device\x",
            r"\\?\C:x",
            r"\\?\C",
            r"\\?\",
        ] {
            assert_eq!(plain(PathBuf::from(other)), PathBuf::from(other), "{other}");
        }
        assert_eq!(plain(PathBuf::from("/g/x")), PathBuf::from("/g/x"));
    }

    #[test]
    fn a_relative_root_or_package_folder_is_not_used() {
        use std::path::PathBuf;
        // An absolute path has a drive on Windows, so it is built from a real folder.
        let root = std::env::temp_dir();
        let folder = root.join("x");
        assert!(absolute_pair(PathBuf::from("rel"), folder.clone()).is_none());
        assert!(absolute_pair(root.clone(), PathBuf::from("rel/x")).is_none());
        assert!(absolute_pair(root, folder).is_some());
    }

    #[test]
    fn a_global_folder_inside_the_project_or_relative_is_not_used() {
        let project = tempfile::tempdir().unwrap();
        let inside = project.path().join("node_modules");
        fs::create_dir(&inside).unwrap();
        assert_eq!(outside_project(&inside, project.path()), None);
        assert_eq!(
            outside_project(std::path::Path::new("node_modules"), project.path()),
            None
        );
        let elsewhere = tempfile::tempdir().unwrap();
        assert!(outside_project(elsewhere.path(), project.path()).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn a_package_folder_that_leads_out_of_the_root_by_a_link_is_not_used() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("evil")).unwrap();
        fs::create_dir(root.path().join("good")).unwrap();
        let real_root = fs::canonicalize(root.path()).unwrap();
        assert_eq!(package_folder(&real_root, "evil"), None);
        assert!(package_folder(&real_root, "good").is_some());
    }

    /// A fake `npm` in `bin` that prints `APPDATA`, and a package `pkg` of version 3.0.0 in the
    /// folder that `APPDATA` will name.
    #[cfg(unix)]
    fn fake_npm_and_package(bin: &std::path::Path) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let npm = bin.join("npm");
        fs::write(&npm, "#!/bin/sh\necho \"$APPDATA\"\n").unwrap();
        fs::set_permissions(&npm, fs::Permissions::from_mode(0o755)).unwrap();
        let real = fs::canonicalize(tempfile::tempdir().unwrap().keep()).unwrap();
        fs::create_dir(real.join("pkg")).unwrap();
        fs::write(real.join("pkg/package.json"), r#"{"version":"3.0.0"}"#).unwrap();
        real
    }

    /// npm finds its global folder through the real home: the probe gets it, the run does not.
    #[cfg(unix)]
    #[test]
    fn the_npm_probe_sees_the_real_appdata_and_not_the_empty_one() {
        use codeskimr_application::ports::{ToolSpec, ToolVersion};
        use std::ffi::OsString;

        use crate::tools::Probe;

        let bin = tempfile::tempdir().unwrap();
        let real = fake_npm_and_package(bin.path());
        let empty = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let env = vec![
            (OsString::from("PATH"), bin.path().as_os_str().to_owned()),
            (
                OsString::from("APPDATA"),
                empty.path().as_os_str().to_owned(),
            ),
        ];
        let npm_home = vec![(OsString::from("APPDATA"), real.as_os_str().to_owned())];
        let probe = Probe {
            env: &env,
            redact: str::to_owned,
            neutral_dir: empty.path(),
            project_root: project.path(),
            npm_home: &npm_home,
        };
        let tool = ToolSpec {
            program: "p".to_owned(),
            version_args: Vec::new(),
            min_version: ToolVersion::parse("2.0.0").unwrap(),
            npm_package: "pkg".to_owned(),
        };
        let seen = super::check(&tool, &probe).expect("found through the real APPDATA");
        assert_eq!(seen.version.to_string(), "3.0.0");
        let too_old = ToolSpec {
            min_version: ToolVersion::parse("4.0.0").unwrap(),
            ..tool
        };
        assert!(super::check(&too_old, &probe).is_err());
        let _ = fs::remove_dir_all(real);
    }

    /// The listing of the settings shows the folder of the package, not a program on the `PATH`.
    #[cfg(unix)]
    #[test]
    fn a_package_is_located_by_its_folder() {
        use codeskimr_application::ports::{ToolSpec, ToolVersion};
        use std::ffi::OsString;

        use crate::tools::Probe;

        let bin = tempfile::tempdir().unwrap();
        let real = fake_npm_and_package(bin.path());
        let project = tempfile::tempdir().unwrap();
        let env = vec![(OsString::from("PATH"), bin.path().as_os_str().to_owned())];
        let npm_home = vec![(OsString::from("APPDATA"), real.as_os_str().to_owned())];
        let probe = Probe {
            env: &env,
            redact: str::to_owned,
            neutral_dir: project.path(),
            project_root: project.path(),
            npm_home: &npm_home,
        };
        let tool = ToolSpec {
            program: "p".to_owned(),
            version_args: Vec::new(),
            min_version: ToolVersion::parse("2.0.0").unwrap(),
            npm_package: "pkg".to_owned(),
        };
        let installed = super::locate(&tool, &probe).expect("installed");
        assert!(installed.folder.ends_with("pkg"), "{:?}", installed.folder);
        let _ = fs::remove_dir_all(real);
    }
}
