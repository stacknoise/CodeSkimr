//! The file that an import names (ADR 0146): the module of an import is a relative path or one of
//! the aliases of the nearest `tsconfig.json`, and the qualified names of that file's symbols
//! start with its path, so the import can name exactly one qualified name.
//!
//! The configuration is read, never run. Only files inside the project folder are opened, and a
//! link that leads out of it is not followed.

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use crate::consts::{
    EXTENDS_DEPTH, JSON_BACKSLASH, JSON_CLOSERS, JSON_COMMA, JSON_NEWLINE, JSON_QUOTE, JSON_SLASH,
    JSON_STAR, MODULE_BASE_URL_KEY, MODULE_DOT, MODULE_EXTENDS_KEY, MODULE_JSON_EXTENSION,
    MODULE_OPTIONS_KEY, MODULE_PARENT, MODULE_PATHS_KEY, MODULE_RELATIVE_PREFIXES, MODULE_WILDCARD,
    NO_EXTENSION, PATH_SEPARATOR_TEXT,
};

/// How a pack names the files of its imports (`[module_paths]` of `language.toml`).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulePaths {
    /// File name of the configuration with the aliases, such as `tsconfig.json`.
    pub config: String,
    /// Extensions, without the dot, that an import may leave out; the first existing file wins.
    pub extensions: Vec<String>,
    /// File stem of the file a folder stands for (`index`).
    pub index: String,
}

/// The aliases one configuration file defines: `paths` entries and the folder they count from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Aliases {
    /// Folder (inside the project, `/` separators, relative to it) that the targets count from.
    base: PathBuf,
    /// Pattern and the targets it may stand for, in the order written.
    paths: Vec<(String, Vec<String>)>,
    /// The `baseUrl`, if one was given: a bare import is also tried below it.
    base_url: Option<PathBuf>,
}

/// Resolves the module of an import to a file of the project.
#[derive(Debug, Default)]
pub struct ModuleResolver {
    /// What was read per configuration file (relative path), `None` for one that is unusable.
    read: Mutex<HashMap<PathBuf, Option<Aliases>>>,
}

impl ModuleResolver {
    /// The file that `specifier`, written in the file `from`, names, as a path relative to
    /// `root` with `/` as separator and without its extension; `None` if no file of the project
    /// answers to it (a package, a file that is not there).
    pub fn resolve(
        &self,
        rules: &ModulePaths,
        root: &Path,
        (from, specifier): (&str, &str),
    ) -> Option<String> {
        let inside = Path::new(from).parent().map(Path::to_path_buf)?;
        let candidates = if is_relative(specifier) {
            vec![join(&inside, specifier)?]
        } else {
            self.aliased(rules, root, &inside, specifier)
        };
        candidates
            .into_iter()
            .find_map(|candidate| existing(rules, root, &candidate))
            .map(|file| without_extension(&file))
    }

    /// The places an alias or `baseUrl` lets `specifier` stand for, in the order they are tried.
    fn aliased(
        &self,
        rules: &ModulePaths,
        root: &Path,
        inside: &Path,
        specifier: &str,
    ) -> Vec<PathBuf> {
        let Some(aliases) = self.nearest(rules, root, inside) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for (pattern, targets) in &aliases.paths {
            let Some(star) = matched(pattern, specifier) else {
                continue;
            };
            for target in targets {
                let target = target.replacen(MODULE_WILDCARD, star, 1);
                found.extend(join(&aliases.base, &target));
            }
        }
        if let Some(base_url) = &aliases.base_url {
            found.extend(join(base_url, specifier));
        }
        found
    }

    /// The aliases of the nearest configuration above `inside`.
    fn nearest(&self, rules: &ModulePaths, root: &Path, inside: &Path) -> Option<Aliases> {
        let mut folder = Some(inside);
        while let Some(current) = folder {
            let file = current.join(&rules.config);
            if root.join(&file).is_file() {
                return self.aliases_of(root, &file);
            }
            folder = current.parent();
        }
        None
    }

    fn aliases_of(&self, root: &Path, file: &Path) -> Option<Aliases> {
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = read.get(file) {
            return known.clone();
        }
        let aliases = read_aliases(root, file, EXTENDS_DEPTH);
        read.insert(file.to_path_buf(), aliases.clone());
        aliases
    }
}

/// Whether the specifier names a file next to the importing one.
fn is_relative(specifier: &str) -> bool {
    specifier == MODULE_DOT
        || specifier == MODULE_PARENT
        || MODULE_RELATIVE_PREFIXES
            .iter()
            .any(|prefix| specifier.starts_with(prefix))
}

/// What the `*` of `pattern` stands for in `specifier`; an empty text for a pattern without star
/// that equals the specifier; `None` if the pattern does not match.
fn matched<'s>(pattern: &str, specifier: &'s str) -> Option<&'s str> {
    match pattern.split_once(MODULE_WILDCARD) {
        None => (pattern == specifier).then_some(""),
        Some((head, tail)) => specifier
            .strip_prefix(head)?
            .strip_suffix(tail)
            .filter(|_| specifier.len() >= head.len() + tail.len()),
    }
}

/// `folder` and `relative` as one path without `.` and `..`; `None` if it leaves the project.
fn join(folder: &Path, relative: &str) -> Option<PathBuf> {
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for component in folder.join(relative).components() {
        match component {
            Component::Normal(part) => parts.push(part.to_owned()),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.iter().collect())
}

/// The file `candidate` stands for: itself, with an extension the pack lets an import leave out,
/// or the index file of a folder. Never a file whose real place is outside the project.
fn existing(rules: &ModulePaths, root: &Path, candidate: &Path) -> Option<PathBuf> {
    let name = candidate.to_string_lossy().into_owned();
    let mut tries = vec![candidate.to_path_buf()];
    for extension in &rules.extensions {
        tries.push(PathBuf::from(with_dot(&name, extension)));
    }
    // A specifier may name the file by the extension its output gets (`./x.js` for `x.ts`).
    if candidate.extension().is_some() {
        for extension in &rules.extensions {
            tries.push(candidate.with_extension(extension));
        }
    }
    for extension in &rules.extensions {
        tries.push(candidate.join(with_dot(&rules.index, extension)));
    }
    tries.into_iter().find(|file| is_project_file(root, file))
}

/// `stem`, the dot and `extension`.
fn with_dot(stem: &str, extension: &str) -> String {
    [stem, MODULE_DOT, extension].concat()
}

/// Whether `file` (relative) is a file whose real place is inside the project folder.
fn is_project_file(root: &Path, file: &Path) -> bool {
    let place = root.join(file);
    if !place.is_file() {
        return false;
    }
    match (fs::canonicalize(&place), fs::canonicalize(root)) {
        (Ok(real), Ok(base)) => real.starts_with(base),
        _ => false,
    }
}

/// The path of `file` with `/` and without its extension: the start of the qualified names in it.
fn without_extension(file: &Path) -> String {
    let parts: Vec<String> = file
        .with_extension(NO_EXTENSION)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join(PATH_SEPARATOR_TEXT)
}

/// The aliases of the configuration `file` and of the ones it extends, at most `depth` deep.
fn read_aliases(root: &Path, file: &Path, depth: usize) -> Option<Aliases> {
    let text = fs::read_to_string(root.join(file)).ok()?;
    let json: Value = serde_json::from_str(&without_comments(&text)).ok()?;
    let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut aliases = match (depth, json.get(MODULE_EXTENDS_KEY).and_then(Value::as_str)) {
        (1.., Some(parent)) if is_relative(parent) => {
            let parent = join(&folder, parent)?;
            let parent = with_json(&parent);
            read_aliases(root, &parent, depth - 1).unwrap_or_default()
        }
        _ => Aliases::default(),
    };
    let options = json.get(MODULE_OPTIONS_KEY);
    if let Some(url) = options
        .and_then(|o| o.get(MODULE_BASE_URL_KEY))
        .and_then(Value::as_str)
    {
        aliases.base_url = join(&folder, url);
        aliases.base = aliases.base_url.clone().unwrap_or_default();
    }
    if let Some(paths) = options
        .and_then(|o| o.get(MODULE_PATHS_KEY))
        .and_then(Value::as_object)
    {
        if aliases.base_url.is_none() {
            aliases.base = folder;
        }
        aliases.paths = paths
            .iter()
            .map(|(pattern, targets)| {
                let targets = targets
                    .as_array()
                    .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned))
                    .map(Iterator::collect)
                    .unwrap_or_default();
                (pattern.clone(), targets)
            })
            .collect();
    }
    Some(aliases)
}

/// `path` with `.json` appended if it has no extension (`"extends": "./base"`).
fn with_json(path: &Path) -> PathBuf {
    if path.extension().is_some() {
        path.to_path_buf()
    } else {
        path.with_extension(MODULE_JSON_EXTENSION)
    }
}

/// The text of a JSON file with comments and trailing commas (tsconfig style) as plain JSON.
fn without_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut in_string = false;
    while let Some(&c) = chars.get(at) {
        let next = chars.get(at + 1).copied();
        if in_string {
            out.push(c);
            if c == JSON_BACKSLASH {
                out.extend(next);
                at += 1;
            } else if c == JSON_QUOTE {
                in_string = false;
            }
        } else if c == JSON_QUOTE {
            in_string = true;
            out.push(c);
        } else if c == JSON_SLASH && next == Some(JSON_SLASH) {
            while chars.get(at).is_some_and(|&x| x != JSON_NEWLINE) {
                at += 1;
            }
            continue;
        } else if c == JSON_SLASH && next == Some(JSON_STAR) {
            at = block_end(&chars, at + 2);
            continue;
        } else {
            out.push(c);
        }
        at += 1;
    }
    drop_trailing_commas(&out)
}

/// The place after the end of a block comment whose text starts at `at`.
fn block_end(chars: &[char], mut at: usize) -> usize {
    while chars.get(at).is_some() {
        if chars.get(at) == Some(&JSON_STAR) && chars.get(at + 1) == Some(&JSON_SLASH) {
            return at + 2;
        }
        at += 1;
    }
    at
}

/// `text` without the commas that stand right before a closing bracket.
fn drop_trailing_commas(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    for (at, &c) in chars.iter().enumerate() {
        if in_string {
            in_string = escaped || c != JSON_QUOTE;
            escaped = !escaped && c == JSON_BACKSLASH;
        } else if c == JSON_QUOTE {
            in_string = true;
        } else if c == JSON_COMMA {
            let after = chars.iter().skip(at + 1).find(|x| !x.is_whitespace());
            if after.is_some_and(|x| JSON_CLOSERS.contains(x)) {
                continue;
            }
        }
        out.push(c);
    }
    out
}
