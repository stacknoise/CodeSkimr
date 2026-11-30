//! The packages of a workspace, read from the manifests next to their root files (ADR 0136).

use std::fs;
use std::path::Path;

use codeskimr_application::ports::WorkspaceCrate;
use codeskimr_domain::RelativePath;
use toml::{Table, Value};

use crate::manifest::WorkspaceRules;

/// What separates the folders of a project path.
const PATH_SEPARATOR: char = '/';
/// The key of a dependency that names the package it really is.
const PACKAGE_KEY: &str = "package";

/// The packages that `rules` find among `files`: every folder that holds `source_folder/<root
/// file>` and a readable manifest with a name. A package with several root files is found once,
/// by the one `rules` list first. A manifest that cannot be read or has no name makes no package.
pub fn crates_of(
    rules: &WorkspaceRules,
    root: &Path,
    files: &[RelativePath],
) -> Vec<WorkspaceCrate> {
    let mut found: Vec<(usize, &str, &RelativePath)> = files
        .iter()
        .filter_map(|file| {
            let (folder, rank) = package_folder(rules, file.as_str())?;
            Some((rank, folder, file))
        })
        .collect();
    found.sort_by(|a, b| (a.1, a.0).cmp(&(b.1, b.0)));
    found.dedup_by(|later, first| later.1 == first.1);
    found
        .into_iter()
        .filter_map(|(_, folder, file)| package(rules, (root, folder), file))
        .collect()
}

/// The folder of the package that `path` is the root file of, and how early `rules` list that
/// file; `None` for every other file.
fn package_folder<'p>(rules: &WorkspaceRules, path: &'p str) -> Option<(&'p str, usize)> {
    let (inside, name) = path.rsplit_once(PATH_SEPARATOR).unwrap_or(("", path));
    let rank = rules.root_files.iter().position(|root| root == name)?;
    if inside == rules.source_folder {
        return Some(("", rank));
    }
    let folder = inside.strip_suffix(rules.source_folder.as_str())?;
    Some((folder.strip_suffix(PATH_SEPARATOR)?, rank))
}

fn package(
    rules: &WorkspaceRules,
    (root, folder): (&Path, &str),
    root_file: &RelativePath,
) -> Option<WorkspaceCrate> {
    let text = fs::read_to_string(root.join(folder).join(&rules.manifest)).ok()?;
    let manifest: Table = text.parse().ok()?;
    let name = text_at(&manifest, &rules.name_key)?;
    Some(WorkspaceCrate {
        name: written(rules, name),
        folder: folder.to_owned(),
        root_file: root_file.clone(),
        uses: dependencies(rules, &manifest),
    })
}

/// The name as code writes it.
fn written(rules: &WorkspaceRules, name: &str) -> String {
    name.replace(rules.name_from.as_str(), rules.name_to.as_str())
}

/// The text at `path` inside nested tables.
fn text_at<'t>(table: &'t Table, path: &[String]) -> Option<&'t str> {
    let (last, parents) = path.split_last()?;
    let mut current = table;
    for key in parents {
        current = current.get(key)?.as_table()?;
    }
    current.get(last)?.as_str()
}

/// The packages the manifest lists as dependencies, renamed ones under the name they really have.
fn dependencies(rules: &WorkspaceRules, manifest: &Table) -> Vec<String> {
    rules
        .dependency_tables
        .iter()
        .filter_map(|table| manifest.get(table)?.as_table())
        .flat_map(|table| table.iter())
        .map(|(key, value)| {
            let real = match value {
                Value::Table(entry) => entry.get(PACKAGE_KEY).and_then(Value::as_str),
                _ => None,
            };
            written(rules, real.unwrap_or(key))
        })
        .collect()
}
