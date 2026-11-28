//! The package of a file in a language whose packages are folders (ADR 0119).

use codeskimr_application::level2::hides_text;
use codeskimr_domain::RelativePath;

use crate::consts::{
    PACKAGE_FORBIDDEN, PACKAGE_JOIN, PACKAGE_REPLACEMENT, PACKAGE_SCOPE, PATH_SEPARATOR,
};
use crate::manifest::NamespaceSource;
use crate::pack::LanguagePack;

/// The package of the file at `path`: its folder relative to the starting folder, the parts joined
/// with `.`, each one in the case of the pack and without the characters that a qualified name
/// uses. `None` if the pack names nothing after folders or the file lies in the root package (the
/// starting folder itself, or the project folder). A folder outside the starting folder is the
/// package as it lies, relative to the project.
pub(crate) fn package_of(
    pack: &LanguagePack,
    path: &RelativePath,
    starting_folder: Option<&RelativePath>,
) -> Option<String> {
    if pack.namespace != NamespaceSource::Folder {
        return None;
    }
    let (folder, _) = path.as_str().rsplit_once(PATH_SEPARATOR)?;
    let relative = match starting_folder {
        Some(start) if start.as_str() == folder => return None,
        Some(start) => folder
            .strip_prefix(start.as_str())
            .and_then(|rest| rest.strip_prefix(PATH_SEPARATOR))
            .unwrap_or(folder),
        None => folder,
    };
    let parts: Vec<String> = relative
        .split(PATH_SEPARATOR)
        .map(|part| pack.fold_name(&plain(part)).into_owned())
        .collect();
    Some(parts.join(PACKAGE_JOIN))
}

/// The qualified name of a symbol of `package` that stands at the top of the file.
pub(crate) fn in_package(package: &str, name: &str) -> String {
    [package, PACKAGE_SCOPE, name].concat()
}

/// A folder name with every character replaced that the syntax of qualified names uses, a space
/// and every control or invisible character.
fn plain(part: &str) -> String {
    part.chars()
        .map(|c| {
            let hidden = hides_text(&c.to_string());
            if hidden || PACKAGE_FORBIDDEN.contains(&c) {
                PACKAGE_REPLACEMENT
            } else {
                c
            }
        })
        .collect()
}
