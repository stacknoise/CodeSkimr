//! The file that an import names (ADR 0146): the module of an import is a relative path or one of
//! the aliases of the nearest `tsconfig.json`, and the qualified names of that file's symbols
//! start with its path, so the import can name exactly one qualified name.
//!
//! The configuration is read, never run. Only files inside the project folder are opened, and a
//! link that leads out of it is not followed.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use serde_json::Value;

use crate::consts::{
    COMMENT_MARK_LEN, EXTENDS_DEPTH_DEFAULT, HIDDEN_FOLDER_PREFIX, JSON_BACKSLASH, JSON_CLOSERS,
    JSON_COMMA, JSON_NEWLINE, JSON_QUOTE, JSON_SLASH, JSON_STAR, MODULE_BASE_URL_KEY,
    MODULE_CONFIG_MAX_BYTES, MODULE_CONFIG_SKIPPED_FOLDERS, MODULE_CONFIG_UNREADABLE, MODULE_DOT,
    MODULE_DOT_CHAR, MODULE_EXTENDS_KEY, MODULE_JSON_EXTENSION, MODULE_OPTIONS_KEY, MODULE_PARENT,
    MODULE_PATHS_KEY, MODULE_RELATIVE_PREFIXES, MODULE_WILDCARD, NO_EXTENSION, NO_STAR_TEXT,
    PATH_SEPARATOR_TEXT, ROOT_RELATIVE,
};

/// How a pack names the files of its imports (`[module_paths]` of `language.toml`).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulePaths {
    /// File name of the configuration with the aliases, such as `tsconfig.json`; empty for a
    /// language without one.
    #[serde(default)]
    pub config: String,
    /// Extensions, without the dot, that an import may leave out; the first existing file wins.
    pub extensions: Vec<String>,
    /// File stem of the file a folder stands for (`index`); empty if a folder stands for nothing.
    #[serde(default)]
    pub index: String,
    /// Whether a specifier without `./` is first a path from the folder of the importing file
    /// (`#include "x.h"` in C).
    #[serde(default)]
    pub relative_first: bool,
    /// Folders of the project, relative to its root and in this order, below which a specifier
    /// that is no relative path is also looked for; an empty entry is the project folder itself.
    #[serde(default)]
    pub search_folders: Vec<String>,
    /// Whether the specifier is a dotted module name (`a.b`, `.a`, `..a.b`: Python) and not a path:
    /// each leading dot after the first goes one folder up, the other dots are folder separators.
    #[serde(default)]
    pub dotted: bool,
    /// Endings of specifiers (`module.css`) whose file is of another language and whose default or
    /// namespace import stands for the whole file, so a name behind it is a member of that file
    /// (ADR 0313).
    #[serde(default)]
    pub bound_extensions: Vec<String>,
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

/// A project folder whose files may be opened: nothing outside of it is read (S-05).
struct Project<'a> {
    root: &'a Path,
    /// The real place of the folder; a file counts only if its real place is below it.
    real: PathBuf,
}

/// What identifies one state of a file: its size and the time it was changed.
type Stamp = (u64, SystemTime);

/// The aliases of one configuration file with the files they were read from and what those were
/// like then; the entry is valid as long as every one of them still is.
#[derive(Debug, Clone)]
struct Cached {
    files: Vec<(PathBuf, Option<Stamp>)>,
    aliases: Option<Aliases>,
}

/// Resolves the module of an import to a file of the project.
#[derive(Debug)]
pub struct ModuleResolver {
    /// How many configuration files a chain of `extends` may pass (`scan.max_tsconfig_depth`).
    extends_depth: usize,
    /// What was read per project folder and configuration file (relative path).
    read: Mutex<HashMap<(PathBuf, PathBuf), Cached>>,
    /// The real place of every project folder that was asked about, so that it is looked up once.
    roots: Mutex<HashMap<PathBuf, PathBuf>>,
}

impl Default for ModuleResolver {
    fn default() -> Self {
        Self {
            extends_depth: EXTENDS_DEPTH_DEFAULT,
            read: Mutex::default(),
            roots: Mutex::default(),
        }
    }
}

impl ModuleResolver {
    /// A resolver that follows at most `depth` configuration files of a chain of `extends`
    /// (`scan.max_tsconfig_depth`); a longer chain gives no aliases.
    #[must_use]
    pub fn with_extends_depth(mut self, depth: usize) -> Self {
        self.extends_depth = depth;
        self
    }

    /// The file that `specifier`, written in the file `from`, names, as a path relative to
    /// `root` with `/` as separator and without its extension; `None` if no file of the project
    /// answers to it (a package, a file that is not there).
    pub fn resolve(
        &self,
        rules: &ModulePaths,
        root: &Path,
        (from, specifier): (&str, &str),
    ) -> Option<String> {
        let project = Project {
            root,
            real: self.real_root(root)?,
        };
        let inside = Path::new(from).parent().map(Path::to_path_buf)?;
        let path = if rules.dotted {
            dotted_path(specifier)?
        } else {
            specifier.to_owned()
        };
        let specifier = path.as_str();
        let candidates = if is_relative(specifier) {
            vec![join(&inside, specifier)?]
        } else {
            let mut found = rules
                .relative_first
                .then(|| join(&inside, specifier))
                .flatten()
                .into_iter()
                .collect::<Vec<_>>();
            found.extend(
                rules
                    .search_folders
                    .iter()
                    .filter_map(|folder| join(Path::new(folder), specifier)),
            );
            found.extend(self.aliased(rules, &project, &inside, specifier));
            found
        };
        candidates
            .into_iter()
            .find_map(|candidate| project.existing(rules, &candidate))
            .map(|file| without_extension(&file))
    }

    /// The configuration files below `root`, relative to it, that cannot be read or are not valid
    /// (too large, not JSON): their aliases are ignored and the imports stay plain names.
    pub fn config_problems(
        &self,
        rules: &ModulePaths,
        root: &Path,
        excluded: &[String],
    ) -> Vec<String> {
        self.with_configs(rules, root, excluded, |project, mut configs| {
            configs.sort();
            configs
                .into_iter()
                .filter(|config| {
                    project
                        .read_aliases(config, self.extends_depth, &mut Vec::new())
                        .is_none()
                })
                .map(|config| slash_path(&config))
                .collect()
        })
    }

    /// A fingerprint of every configuration file below `root` and of the files they extend: it
    /// changes when one of them is edited, added or removed, because the aliases (and with them
    /// what an import names) can then differ although no source file did (ADR 0146). Empty for a
    /// pack without a configuration file or a project without one.
    pub fn config_state(&self, rules: &ModulePaths, root: &Path, excluded: &[String]) -> String {
        self.with_configs(rules, root, excluded, |project, configs| {
            let mut files = BTreeSet::new();
            for config in configs {
                let mut seen = Vec::new();
                project.read_aliases(&config, self.extends_depth, &mut seen);
                files.extend(seen);
            }
            if files.is_empty() {
                return String::new();
            }
            let mut hasher = blake3::Hasher::new();
            hasher.update(&self.extends_depth.to_le_bytes());
            for file in &files {
                hasher.update(file.to_string_lossy().as_bytes());
                hasher.update(&state_of(&root.join(file)));
            }
            hasher.finalize().to_hex().to_string()
        })
    }

    /// The words of which one must stand in a file that imports one of the `moved` files (paths
    /// relative to `root`): the name of the moved file without its extension and every alias without a star, all in lower
    /// case. `None` if the aliases cannot be told in words (a target that does not end in the star
    /// of its pattern, a moved index file or a moved file whose extension the pack does not know): every file may
    /// then import it (ADR 0146, addendum).
    pub fn import_needles(
        &self,
        rules: &ModulePaths,
        root: &Path,
        excluded: &[String],
        moved: &[String],
    ) -> Option<Vec<String>> {
        let mut needles = moved
            .iter()
            .map(|file| moved_word(rules, file))
            .collect::<Option<Vec<String>>>()?;
        if !rules.config.is_empty() {
            let keys = self.with_configs(rules, root, excluded, |project, configs| {
                self.alias_words(project, configs)
            })?;
            needles.extend(keys);
        }
        Some(needles)
    }

    /// The aliases without a star of the configuration files `configs`, in lower case; `None` if
    /// an alias with a star has a target that does not end in the star (its file name is then not
    /// in the import).
    fn alias_words(&self, project: &Project<'_>, configs: Vec<PathBuf>) -> Option<Vec<String>> {
        let mut words = Vec::new();
        for config in configs {
            let read = project.read_aliases(&config, self.extends_depth, &mut Vec::new());
            for (pattern, targets) in read.map(|aliases| aliases.paths).unwrap_or_default() {
                if !pattern.contains(MODULE_WILDCARD) {
                    words.push(pattern.to_lowercase());
                } else if targets.iter().any(|target| !ends_in_star(target)) {
                    return None;
                }
            }
        }
        Some(words)
    }

    /// Hands the project at `root` and the configuration files found below it to `with` and returns
    /// its result; the default value when the pack names no configuration file or the folder cannot
    /// be resolved.
    fn with_configs<T: Default>(
        &self,
        rules: &ModulePaths,
        root: &Path,
        excluded: &[String],
        with: impl FnOnce(&Project, Vec<PathBuf>) -> T,
    ) -> T {
        if rules.config.is_empty() {
            return T::default();
        }
        let Some(real) = self.real_root(root) else {
            return T::default();
        };
        let project = Project { root, real };
        let mut configs = Vec::new();
        let search = Search {
            root,
            name: &rules.config,
            excluded,
        };
        find_named(&search, Path::new(ROOT_RELATIVE), &mut configs);
        with(&project, configs)
    }

    /// The real place of the project folder `root`; looked up once per folder.
    fn real_root(&self, root: &Path) -> Option<PathBuf> {
        let mut roots = self.roots.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(real) = roots.get(root) {
            return Some(real.clone());
        }
        let real = fs::canonicalize(root).ok()?;
        roots.insert(root.to_path_buf(), real.clone());
        Some(real)
    }

    /// The places an alias or `baseUrl` lets `specifier` stand for, in the order they are tried.
    fn aliased(
        &self,
        rules: &ModulePaths,
        project: &Project<'_>,
        inside: &Path,
        specifier: &str,
    ) -> Vec<PathBuf> {
        if rules.config.is_empty() {
            return Vec::new();
        }
        let Some(aliases) = self.nearest(rules, project, inside) else {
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
    fn nearest(
        &self,
        rules: &ModulePaths,
        project: &Project<'_>,
        inside: &Path,
    ) -> Option<Aliases> {
        let mut folder = Some(inside);
        while let Some(current) = folder {
            let file = current.join(&rules.config);
            if project.is_file(&file) {
                return self.aliases_of(project, &file);
            }
            folder = current.parent();
        }
        None
    }

    /// The aliases of `file`, from the memory if nothing it was read from has changed since. The
    /// memory is not locked while files are read.
    fn aliases_of(&self, project: &Project<'_>, file: &Path) -> Option<Aliases> {
        let key = (project.real.clone(), file.to_path_buf());
        let known = self.remembered(&key);
        if let Some(known) = known
            && known
                .files
                .iter()
                .all(|(path, stamp)| project.stamp(path) == *stamp)
        {
            return known.aliases;
        }
        let mut files = Vec::new();
        let aliases = project.read_aliases(file, self.extends_depth, &mut files);
        let files = files
            .into_iter()
            .map(|path| {
                let stamp = project.stamp(&path);
                (path, stamp)
            })
            .collect();
        let entry = Cached {
            files,
            aliases: aliases.clone(),
        };
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, entry);
        aliases
    }

    fn remembered(&self, key: &(PathBuf, PathBuf)) -> Option<Cached> {
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()
    }
}

impl Project<'_> {
    /// Whether `file` (relative) is a file whose real place is inside the project folder.
    fn is_file(&self, file: &Path) -> bool {
        let place = self.root.join(file);
        place.is_file() && fs::canonicalize(&place).is_ok_and(|real| real.starts_with(&self.real))
    }

    /// The size and change time of `file` (relative); `None` if there is no such file. Only used
    /// to tell whether a file that was read before has changed: whether it may be read at all is
    /// decided by [`Self::is_file`] each time it is.
    fn stamp(&self, file: &Path) -> Option<Stamp> {
        let meta = fs::metadata(self.root.join(file)).ok()?;
        meta.is_file().then_some(())?;
        Some((meta.len(), meta.modified().ok()?))
    }

    /// The file `candidate` stands for: itself, with an extension the pack lets an import leave
    /// out, or the index file of a folder. Never a file whose real place is outside the project.
    fn existing(&self, rules: &ModulePaths, candidate: &Path) -> Option<PathBuf> {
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
        if !rules.index.is_empty() {
            for extension in &rules.extensions {
                tries.push(candidate.join(with_dot(&rules.index, extension)));
            }
        }
        tries.into_iter().find(|file| self.is_file(file))
    }

    /// The aliases of the configuration `file` and of the ones it extends, at most `depth` deep;
    /// every file that was looked at is added to `seen`.
    fn read_aliases(&self, file: &Path, depth: usize, seen: &mut Vec<PathBuf>) -> Option<Aliases> {
        if seen.iter().any(|known| known == file) {
            return None;
        }
        seen.push(file.to_path_buf());
        if !self.is_file(file) {
            return None;
        }
        let place = self.root.join(file);
        if fs::metadata(&place).ok()?.len() > MODULE_CONFIG_MAX_BYTES {
            return None;
        }
        let text = fs::read_to_string(place).ok()?;
        let json: Value = serde_json::from_str(&without_comments(&text)).ok()?;
        let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        let inherited = match (depth, json.get(MODULE_EXTENDS_KEY).and_then(Value::as_str)) {
            (1.., Some(parent)) if is_relative(parent) => {
                let parent = with_json(&join(&folder, parent)?);
                self.read_aliases(&parent, depth - 1, seen)
                    .unwrap_or_default()
            }
            _ => Aliases::default(),
        };
        Some(own_aliases(&json, &folder, inherited))
    }
}

/// What a configuration file adds to the fingerprint: its content, or only its size and change
/// time if it is over the limit that is read for the aliases, or a mark if it cannot be read.
fn state_of(place: &Path) -> Vec<u8> {
    let Ok(meta) = fs::metadata(place) else {
        return MODULE_CONFIG_UNREADABLE.to_vec();
    };
    if meta.len() > MODULE_CONFIG_MAX_BYTES {
        let changed = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok());
        return format!("{}{:?}", meta.len(), changed).into_bytes();
    }
    fs::read(place).unwrap_or_else(|_| MODULE_CONFIG_UNREADABLE.to_vec())
}

/// What the search for configuration files looks for and where it does not go.
struct Search<'a> {
    /// The project folder.
    root: &'a Path,
    /// The file name looked for.
    name: &'a str,
    /// Folder names a scan never enters (`scan.excluded_folders`).
    excluded: &'a [String],
}

impl Search<'_> {
    /// Whether the search goes into a folder of this name: not into a hidden folder, a package
    /// folder or an excluded one.
    fn enters(&self, folder: &str) -> bool {
        !folder.starts_with(HIDDEN_FOLDER_PREFIX)
            && !MODULE_CONFIG_SKIPPED_FOLDERS.contains(&folder)
            && !self.excluded.iter().any(|item| item == folder)
    }
}

/// The paths (relative to `root`) of the files called `name` anywhere in the project folder, in
/// the order they are found; a hidden folder, a package folder, an excluded folder and a link to a
/// folder are not entered.
pub fn named_files(root: &Path, name: &str, excluded: &[String]) -> Vec<PathBuf> {
    let search = Search {
        root,
        name,
        excluded,
    };
    let mut found = Vec::new();
    find_named(&search, Path::new(ROOT_RELATIVE), &mut found);
    found
}

/// Adds the paths (relative to `root`) of the files called `name` below `inside` to `found`. A
/// hidden folder, a package folder, an excluded folder and a link to a folder are not entered.
fn find_named(search: &Search<'_>, inside: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(search.root.join(inside)) else {
        return;
    };
    for entry in entries.flatten() {
        let (file_name, Ok(kind)) = (entry.file_name(), entry.file_type()) else {
            continue;
        };
        let text = file_name.to_string_lossy();
        let relative = inside.join(&file_name);
        if kind.is_file() && text == search.name {
            found.push(relative);
        } else if kind.is_dir() && search.enters(&text) {
            find_named(search, &relative, found);
        }
    }
}

/// `inherited` with the `baseUrl` and `paths` that `json`, a configuration in `folder`, sets.
fn own_aliases(json: &Value, folder: &Path, mut aliases: Aliases) -> Aliases {
    let options = json.get(MODULE_OPTIONS_KEY);
    if let Some(url) = options
        .and_then(|o| o.get(MODULE_BASE_URL_KEY))
        .and_then(Value::as_str)
    {
        aliases.base_url = join(folder, url);
        aliases.base = aliases.base_url.clone().unwrap_or_default();
    }
    if let Some(paths) = options
        .and_then(|o| o.get(MODULE_PATHS_KEY))
        .and_then(Value::as_object)
    {
        if aliases.base_url.is_none() {
            aliases.base = folder.to_path_buf();
        }
        aliases.paths = paths
            .iter()
            .map(|(pattern, targets)| (pattern.clone(), strings(targets)))
            .collect();
    }
    aliases
}

/// The texts of a JSON array; none for anything else.
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the last part of the alias target `target` is the star of its pattern.
fn ends_in_star(target: &str) -> bool {
    let last = target.rsplit(JSON_SLASH).next().unwrap_or_default();
    last.chars().eq(std::iter::once(MODULE_WILDCARD))
}

/// The word an import of `file` (relative to the project) contains: its name without the
/// extension that the pack lets an import leave out, in lower case. `None` for a name without such an
/// extension and for an index file:
/// besides its folder (`"./ui"`) an import of only dots (`".."`) names it, and that has no word.
fn moved_word(rules: &ModulePaths, file: &str) -> Option<String> {
    let path = Path::new(file);
    let name = path.file_name()?.to_str()?;
    let stem = rules
        .extensions
        .iter()
        .filter_map(|extension| name.strip_suffix(&with_dot(NO_STAR_TEXT, extension)))
        .min_by_key(|stem| stem.len())?;
    if !rules.index.is_empty() && stem == rules.index {
        return None;
    }
    Some(stem.to_lowercase())
}

/// The path a dotted module name stands for: `.a` is `./a`, `..a.b` is `../a/b`, `a.b` is `a/b`.
/// `None` for a name of only dots (`.`, `..`): it names a package folder, not a module, and what
/// is imported from it may be a module of that folder.
fn dotted_path(specifier: &str) -> Option<String> {
    let rest = specifier.trim_start_matches(MODULE_DOT_CHAR);
    if rest.is_empty() {
        return None;
    }
    let dots = specifier.len() - rest.len();
    let up = match dots {
        0 => String::new(),
        1 => MODULE_RELATIVE_PREFIXES[0].to_owned(),
        _ => MODULE_RELATIVE_PREFIXES[1].repeat(dots - 1),
    };
    Some(
        [
            up.as_str(),
            &rest.replace(MODULE_DOT_CHAR, PATH_SEPARATOR_TEXT),
        ]
        .concat(),
    )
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
        None => (pattern == specifier).then_some(NO_STAR_TEXT),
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

/// `stem`, the dot and `extension`.
fn with_dot(stem: &str, extension: &str) -> String {
    [stem, MODULE_DOT, extension].concat()
}

/// The path of `file` with `/` and without its extension: the start of the qualified names in it.
fn without_extension(file: &Path) -> String {
    slash_path(&file.with_extension(NO_EXTENSION))
}

/// `path` written with `/` between its parts, whatever the system uses.
fn slash_path(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join(PATH_SEPARATOR_TEXT)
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
    let uncommented = without(text, comment_end);
    without(&uncommented, |chars, at| {
        trailing_comma(chars, at).then_some(at + 1)
    })
}

/// `text` without what `skip` takes out: it gets the characters and a place that is not inside a
/// string, and answers the place after the part to leave out, if one starts there.
fn without(text: &str, skip: impl Fn(&[char], usize) -> Option<usize>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        if c == JSON_QUOTE {
            at = copy_string(&chars, at, &mut out);
        } else if let Some(end) = skip(&chars, at) {
            at = end;
        } else {
            out.push(c);
            at += 1;
        }
    }
    out
}

/// Copies the string that starts at `at` (its quote) to `out`; returns the place after it.
fn copy_string(chars: &[char], at: usize, out: &mut String) -> usize {
    out.push(JSON_QUOTE);
    let mut at = at + 1;
    while let Some(&c) = chars.get(at) {
        out.push(c);
        at += 1;
        if c == JSON_QUOTE {
            break;
        }
        if c == JSON_BACKSLASH {
            out.extend(chars.get(at));
            at += 1;
        }
    }
    at
}

/// The place after the comment that starts at `at`; `None` if none does.
fn comment_end(chars: &[char], at: usize) -> Option<usize> {
    if chars.get(at) != Some(&JSON_SLASH) {
        return None;
    }
    match chars.get(at + 1) {
        Some(&JSON_SLASH) => Some(
            chars
                .iter()
                .skip(at)
                .position(|&c| c == JSON_NEWLINE)
                .map_or(chars.len(), |end| at + end),
        ),
        Some(&JSON_STAR) => Some(block_end(chars, at + COMMENT_MARK_LEN)),
        _ => None,
    }
}

/// The place after the end of a block comment whose text starts at `at`.
fn block_end(chars: &[char], at: usize) -> usize {
    (at..chars.len())
        .find(|&place| {
            chars.get(place) == Some(&JSON_STAR) && chars.get(place + 1) == Some(&JSON_SLASH)
        })
        .map_or(chars.len(), |place| place + COMMENT_MARK_LEN)
}

/// Whether the comma at `at` stands right before a closing bracket.
fn trailing_comma(chars: &[char], at: usize) -> bool {
    chars.get(at) == Some(&JSON_COMMA)
        && chars
            .iter()
            .skip(at + 1)
            .find(|x| !x.is_whitespace())
            .is_some_and(|x| JSON_CLOSERS.contains(x))
}
