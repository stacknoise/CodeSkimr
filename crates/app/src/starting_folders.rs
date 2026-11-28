//! Where the packages of a folder language start in a project (ADR 0119).

use std::io::Read;
use std::path::Path;

use codeskimr_application::abapgit::{AbapGitConfig, CONFIG_FILE, parse_config};
use codeskimr_application::ports::StartingFolders;
use codeskimr_domain::{Project, ProjectSource, RelativePath};

use crate::consts::ABAPGIT_CONFIG_MAX_BYTES;

/// Reads the starting folder of an abapGit repository from its `.abapgit.xml`.
pub struct AbapGitStartingFolders;

impl StartingFolders for AbapGitStartingFolders {
    /// The folder `.abapgit.xml` names in a folder project, else the default; `None` if it is the
    /// project folder itself or no valid relative path.
    fn starting_folder(&self, project: &Project) -> Option<RelativePath> {
        RelativePath::new(starting_folder(project)).ok()
    }
}

/// The text of a regular file below `root`, read through `fsguard` and not further than
/// `ABAPGIT_CONFIG_MAX_BYTES`; `None` if there is no such file or it is no text.
pub(crate) fn read_text(path: &Path) -> Option<String> {
    let file = codeskimr_fsguard::open_regular(path).ok()?;
    let mut text = String::new();
    file.take(ABAPGIT_CONFIG_MAX_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    Some(text)
}

/// The configuration in `.abapgit.xml` of a project folder, if the file is there and is a regular
/// file; it is read through `fsguard` and not further than `ABAPGIT_CONFIG_MAX_BYTES`.
pub(crate) fn read_config(root: &Path) -> Option<AbapGitConfig> {
    read_text(&root.join(CONFIG_FILE)).map(|text| parse_config(&text))
}

/// The folder below which the objects of an abapGit project lie: the one `.abapgit.xml` names in a
/// folder project, else the default (a Git project cannot read the file).
pub(crate) fn starting_folder(project: &Project) -> String {
    let config = match &project.source {
        ProjectSource::Folder(root) => read_config(Path::new(root.as_str())),
        ProjectSource::Git { .. } => None,
    };
    config
        .unwrap_or_else(AbapGitConfig::default)
        .starting_folder
}
