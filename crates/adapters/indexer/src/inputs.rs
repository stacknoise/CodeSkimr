//! The files an indexer reads that the run writes itself (ADR 0180): the embedded script of the
//! pack and the list of files of the language. Both are created new in a folder of the run, so a
//! file that is already there is never reused, and the script is compared with the embedded text
//! once more right before the process starts.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use codeskimr_application::ports::IndexJob;
use codeskimr_domain::RelativePath;

use crate::consts::{
    CONFIG_FILE_NAME, FILES_FILE_NAME, INPUT_DIR_NAME, LINE_END, PATH_SEPARATOR,
    PLACEHOLDER_FILES_JSON, SCRIPT_FILE_NAME, SCRIPTS,
};
use crate::error::{FailureReason, IndexerError};

/// The files of one run.
#[derive(Debug, Clone)]
pub struct Inputs {
    /// The copy of the script, if the pack names one, with the text it must still have.
    pub script: Option<(PathBuf, &'static str)>,
    /// The list of files: one path relative to the folder of the run per line.
    pub files: PathBuf,
    /// The configuration for the files of the job, if the pack names a text for it (ADR 0298).
    pub config: Option<PathBuf>,
}

fn refused(detail: &impl ToString) -> IndexerError {
    IndexerError::Failed {
        reason: FailureReason::Inputs(detail.to_string()),
        excerpt: String::new(),
    }
}

/// The embedded script of that name.
fn embedded(name: &str) -> Option<&'static str> {
    SCRIPTS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, text)| *text)
}

/// Writes a new file with `content`; an existing file is an error.
fn create(path: &Path, content: &str) -> Result<(), IndexerError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|cause| refused(&cause))?;
    file.write_all(content.as_bytes())
        .map_err(|cause| refused(&cause))
}

/// The path of `path` relative to the folder the indexer runs in; `None` if it lies outside.
fn below<'a>(path: &'a RelativePath, workspace: Option<&RelativePath>) -> Option<&'a str> {
    match workspace {
        Some(folder) if path.is_below(folder) => path
            .as_str()
            .get(folder.as_str().len()..)
            .map(|rest| rest.trim_start_matches(PATH_SEPARATOR)),
        Some(_) => None,
        None => Some(path.as_str()),
    }
}

/// The paths of the job, relative to the folder the indexer runs in.
fn listed(job: &IndexJob<'_>) -> String {
    job.files
        .iter()
        .filter_map(|path| below(path, job.workspace))
        .flat_map(|name| [name, LINE_END])
        .collect()
}

/// Writes the inputs of the job into a new folder below `run`.
///
/// # Errors
/// The folder or a file cannot be created, or the pack names a script that the program does not
/// have.
pub fn write(run: &Path, job: &IndexJob<'_>) -> Result<Inputs, IndexerError> {
    let folder = run.join(INPUT_DIR_NAME);
    fs::create_dir(&folder).map_err(|cause| refused(&cause))?;
    let script = if job.spec.script.is_empty() {
        None
    } else {
        let text = embedded(&job.spec.script).ok_or_else(|| refused(&job.spec.script))?;
        let path = folder.join(SCRIPT_FILE_NAME);
        create(&path, text)?;
        Some((path, text))
    };
    let files = folder.join(FILES_FILE_NAME);
    create(&files, &listed(job))?;
    let config = configured(&folder, job)?;
    Ok(Inputs {
        script,
        files,
        config,
    })
}

/// The text `template` with the absolute paths of `files` below `root` as a JSON array in place
/// of `{files_json}`.
fn config_text(
    template: &str,
    root: &Path,
    files: &[RelativePath],
) -> Result<String, IndexerError> {
    let paths: Vec<String> = files
        .iter()
        .map(|path| root.join(path.as_str()).to_string_lossy().into_owned())
        .collect();
    let json = serde_json::to_string(&paths).map_err(|cause| refused(&cause))?;
    Ok(template.replace(PLACEHOLDER_FILES_JSON, &json))
}

/// The configuration file of a run for the files that no other run covered: the text of the pack
/// with the absolute paths of the files of the job as a JSON array in place of `{files_json}`.
fn configured(folder: &Path, job: &IndexJob<'_>) -> Result<Option<PathBuf>, IndexerError> {
    if job.spec.config.is_empty() {
        return Ok(None);
    }
    let text = config_text(&job.spec.config, job.permit.project_root(), job.files)?;
    let path = folder.join(CONFIG_FILE_NAME);
    create(&path, &text)?;
    Ok(Some(path))
}

impl Inputs {
    /// Whether the script still is what was written. Right before the process starts.
    ///
    /// # Errors
    /// The script is gone, cannot be read or has another text.
    pub fn verify(&self) -> Result<(), IndexerError> {
        let Some((path, text)) = &self.script else {
            return Ok(());
        };
        let found = fs::read_to_string(path).map_err(|cause| refused(&cause))?;
        if found == *text {
            Ok(())
        } else {
            Err(refused(&path.display()))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use codeskimr_domain::RelativePath;

    use super::{Inputs, below, config_text, create};

    fn path(text: &str) -> RelativePath {
        RelativePath::new(text).unwrap()
    }

    #[test]
    fn a_path_is_listed_relative_to_the_workspace_and_a_path_outside_is_left_out() {
        let workspace = path("src/abap");
        assert_eq!(
            below(&path("src/abap/a.prog.abap"), Some(&workspace)),
            Some("a.prog.abap")
        );
        assert_eq!(below(&path("src/abap_x/a.abap"), Some(&workspace)), None);
        assert_eq!(below(&path("src/a.abap"), None), Some("src/a.abap"));
    }

    #[test]
    fn the_configuration_names_the_files_by_absolute_path_as_json() {
        let root = std::path::Path::new("/p");
        let files = [path("tools/a.mjs"), path("tools/b \"q\".cjs")];
        let text = config_text("{\"files\":{files_json}}", root, &files).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
        let listed: Vec<&str> = parsed["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect();
        let expected = |name: &str| root.join(name).to_string_lossy().into_owned();
        assert_eq!(
            listed,
            [expected("tools/a.mjs"), expected("tools/b \"q\".cjs")]
        );
    }

    #[test]
    fn a_file_that_is_already_there_is_never_reused() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("x");
        fs::write(&file, "planted").unwrap();
        assert!(create(&file, "mine").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "planted");
    }

    #[test]
    fn a_changed_script_is_found_before_the_start() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("s.cjs");
        create(&file, "text").unwrap();
        let inputs = Inputs {
            script: Some((file.clone(), "text")),
            files: dir.path().join("files.txt"),
            config: None,
        };
        assert!(inputs.verify().is_ok());
        fs::write(&file, "other").unwrap();
        assert!(inputs.verify().is_err());
    }
}
