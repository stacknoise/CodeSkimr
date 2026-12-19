//! `codeskimr export`: writes the HTML export of a scanned project to a file.

use std::fs;
use std::path::Path;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectCatalog, ProjectGroups, ProjectOverview};
use codeskimr_application::registry::Registry;
use codeskimr_cli::{ExportArgs, GlobalOptions};
use codeskimr_codes::ErrorCode;

use crate::consts::{BYTES_PER_KILOBYTE, SUB_PROJECT_NAME_SEPARATOR};
use crate::locations::Locations;
use crate::source_arg::classify;
use crate::ui_commands::{ExportInput, HtmlExport, export_command};
use crate::wiring::open_store;
use crate::{config_files, principal};
use codeskimr_storage::SqliteStore;

/// What was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// Number of symbols in the page.
    pub symbols: usize,
    /// Size of the file, rounded up to whole kilobytes.
    pub kilobytes: usize,
}

/// Runs the registered command `export.html` as the local owner and writes the page to the file.
///
/// # Errors
/// - `PRJ-201` if the project is not registered, `MCP-203` if it has not been scanned.
/// - `EXP-201` if the built export page is missing, `EXP-601` if the file cannot be written.
/// - Any coded failure of the configuration or the storage.
pub fn run(
    args: &ExportArgs,
    global: &GlobalOptions,
    locations: &Locations,
) -> Result<Written, CodedError> {
    let config = config_files::load(locations, global, None)?;
    let store = open_store(locations, &config)?;
    let project = resolve(&args.project, &store)?;
    let mut registry = Registry::new();
    registry
        .register(export_command(&store, &config, locations))
        .map_err(CodedError::caused_by)?;
    let out = registry.execute::<HtmlExport>(&principal::resolve(), ExportInput { project })?;
    write_file(&args.html, &out.html)?;
    Ok(Written {
        symbols: out.symbols,
        kilobytes: out.html.len().div_ceil(BYTES_PER_KILOBYTE),
    })
}

/// A number names a project by its id; anything else is the source it was scanned from (an
/// existing folder or a Git URL). If no project carries that source, for instance because the
/// folder of that name is not registered, the text is tried as a display name (issues #1333,
/// #1366).
///
/// # Errors
/// `PRJ-201` if the source is registered nowhere and no name matches, `PRJ-106` if the name
/// belongs to several projects, `PRJ-101` if the text is none of the three.
pub(crate) fn resolve(argument: &str, store: &SqliteStore) -> Result<u64, CodedError> {
    if let Ok(id) = argument.parse::<u64>() {
        return Ok(id);
    }
    match classify(argument, None) {
        Ok(spec) => match store.project_by_source(&spec.source)? {
            Some(project) => Ok(project.id.get()),
            None => match_name(argument, store)?
                .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotFound)),
        },
        Err(not_a_source) => match_name(argument, store)?.ok_or_else(|| not_a_source.into()),
    }
}

/// The project whose display name is `name`: an exact match first, else one that differs only in
/// letter case. `main/sub` names a sub project of the main project `main` (ADR 0256). `None` if no
/// project has that name.
fn match_name(name: &str, store: &SqliteStore) -> Result<Option<u64>, CodedError> {
    let projects = store.overviews()?;
    if let Some(found) = match_sub_project(name, &projects, store)? {
        return Ok(Some(found));
    }
    let exact = |candidate: &str| candidate == name;
    let loose = |candidate: &str| candidate.eq_ignore_ascii_case(name);
    single(named(&projects, &exact).or_else(|| named(&projects, &loose)))
}

/// The ids of the projects whose name `same` accepts; `None` if there is none.
fn named(projects: &[ProjectOverview], same: &dyn Fn(&str) -> bool) -> Option<Vec<u64>> {
    let found: Vec<u64> = projects
        .iter()
        .filter(|overview| same(overview.project.name.as_str()))
        .map(|overview| overview.project.id.get())
        .collect();
    (!found.is_empty()).then_some(found)
}

/// The one id of `found`; `PRJ-106` if there are several.
fn single(found: Option<Vec<u64>>) -> Result<Option<u64>, CodedError> {
    match found.unwrap_or_default().as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(*only)),
        _ => Err(CodedError::new(ErrorCode::ProjectNameAmbiguous)),
    }
}

/// The sub project that `main/sub` names: a project called `sub` that lies below a project called
/// `main`. The names are compared as exact first, else without letter case. `None` if `name` has
/// no such form or names no sub project.
fn match_sub_project(
    name: &str,
    projects: &[ProjectOverview],
    store: &SqliteStore,
) -> Result<Option<u64>, CodedError> {
    let Some((main_name, sub_name)) = name.split_once(SUB_PROJECT_NAME_SEPARATOR) else {
        return Ok(None);
    };
    let subs_of = |same_main: &dyn Fn(&str) -> bool,
                   same_sub: &dyn Fn(&str) -> bool|
     -> Result<Option<Vec<u64>>, CodedError> {
        let mut found = Vec::new();
        for main in named(projects, same_main).unwrap_or_default() {
            let below = store.sub_projects(codeskimr_domain::ProjectId::new(main))?;
            let wanted = projects.iter().filter(|overview| {
                same_sub(overview.project.name.as_str())
                    && below.iter().any(|(id, _)| *id == overview.project.id)
            });
            found.extend(wanted.map(|overview| overview.project.id.get()));
        }
        Ok((!found.is_empty()).then_some(found))
    };
    let exact = |left: &str, right: &str| left == right;
    let loose = |left: &str, right: &str| left.eq_ignore_ascii_case(right);
    let found = match subs_of(&|main| exact(main, main_name), &|sub| exact(sub, sub_name))? {
        Some(found) => Some(found),
        None => subs_of(&|main| loose(main, main_name), &|sub| loose(sub, sub_name))?,
    };
    single(found)
}

fn write_file(path: &Path, html: &str) -> Result<(), CodedError> {
    fs::write(path, html).map_err(|_| CodedError::new(ErrorCode::ExportWriteFailed))
}

#[cfg(test)]
mod sub_project_name_tests {
    use std::num::NonZeroU32;

    use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
    use codeskimr_domain::{FolderPath, ProjectName, ProjectSource, RelativePath};

    use super::*;

    fn folder(path: &str) -> ProjectSource {
        ProjectSource::Folder(FolderPath::new(path).unwrap())
    }

    fn request(main: &str, name: &str, at: &str) -> SubProjectRequest {
        SubProjectRequest {
            name: ProjectName::new(name).unwrap(),
            path: RelativePath::new(at).unwrap(),
            source: folder(&format!("/{main}/{at}")),
        }
    }

    fn store_with(mains: &[(&str, &[(&str, &str)])]) -> SqliteStore {
        let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
        for (main, subs) in mains {
            let requests: Vec<SubProjectRequest> = subs
                .iter()
                .map(|(name, at)| request(main, name, at))
                .collect();
            store
                .add_group(
                    ProjectName::new(*main).unwrap(),
                    folder(&format!("/{main}")),
                    &requests,
                )
                .unwrap();
        }
        store
    }

    fn id_of(store: &SqliteStore, name: &str) -> u64 {
        match_name(name, store).unwrap().unwrap()
    }

    #[test]
    fn main_slash_sub_names_a_sub_project_in_any_letter_case() {
        let store = store_with(&[("codeskimr", &[("rust", "rust"), ("web", "web")])]);
        let web = id_of(&store, "web");
        assert_eq!(id_of(&store, "codeskimr/web"), web);
        assert_eq!(id_of(&store, "CodeSkimr/WEB"), web);
        assert_ne!(id_of(&store, "codeskimr/rust"), web);
    }

    #[test]
    fn a_sub_project_of_another_main_project_is_not_found_below_this_one() {
        let store = store_with(&[("one", &[("web", "web")]), ("two", &[("api", "api")])]);
        assert_eq!(match_name("one/api", &store).unwrap(), None);
        assert_eq!(match_name("nothing/web", &store).unwrap(), None);
    }
}
