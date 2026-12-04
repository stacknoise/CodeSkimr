//! Suggestions for bridge rules from the contracts that a project already has (ADR 0126, point 5):
//! every operation of an `OpenAPI` file becomes the draft of a rule of the kind `route`. A draft
//! only names the symbols that the `operationId` suggests; the languages of the two sides are left
//! to the user, who accepts a draft by writing it as a rule. No link appears without that rule.

use serde_json::Value;

use codeskimr_application::config::{BridgeKind, BridgeRule, BridgeSide};

use crate::consts::{
    SUGGEST_CODE_MAX_BYTES, SUGGEST_CODE_MAX_FILES, SUGGEST_CONTRACT_SEPARATOR,
    SUGGEST_KEY_OPENAPI, SUGGEST_KEY_OPERATION_ID, SUGGEST_KEY_PATHS, SUGGEST_KEY_SWAGGER,
    SUGGEST_MAX_DEPTH, SUGGEST_MAX_ENTRIES, SUGGEST_MAX_FILE_BYTES, SUGGEST_MAX_FILES,
    SUGGEST_METHODS, SUGGEST_NAME_ENDS, SUGGEST_NAME_PREFIX, SUGGEST_NAME_STARTS,
    SUGGEST_PATH_SEPARATOR, SUGGEST_PROTO_END, SUGGEST_SKIPPED_FOLDERS, SUGGEST_SYMBOL_PREFIX,
};

/// What reading the drafts of one interface file gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Drafted {
    /// The file is an interface file; these are its drafts.
    Drafts(FileDrafts),
    /// The file is too big or nested too deep to be read within the limits (#949).
    TooBig,
    /// The file is no interface file.
    No,
}

/// What the suggestions of one interface file (`OpenAPI` or `.proto`) are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDrafts {
    /// One draft per operation that has an `operationId`, ordered by path.
    pub drafts: Vec<BridgeRule>,
    /// How many operations were left out because they have no `operationId` to look for.
    pub skipped: usize,
}

/// `text` with its first letter in upper case: a server often names the handler `GetOrder` where
/// the interface says `getOrder`.
fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// `text` with its first letter in lower case: a generated client names the call `getOrder` where
/// the interface says `GetOrder`.
fn decapitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// The names a symbol for `operation_id` may have (as written, first letter up, first letter
/// down), each once, in this order.
fn symbol_globs(operation_id: &str) -> Vec<String> {
    let mut names = vec![
        operation_id.to_owned(),
        capitalised(operation_id),
        decapitalised(operation_id),
    ];
    let mut seen = std::collections::HashSet::new();
    names.retain(|name| seen.insert(name.clone()));
    names
        .into_iter()
        .map(|name| [SUGGEST_SYMBOL_PREFIX, name.as_str()].concat())
        .collect()
}

/// A side that names the symbols for `operation_id` and no language.
pub(crate) fn side_of(operation_id: &str) -> BridgeSide {
    BridgeSide {
        symbols: symbol_globs(operation_id),
        ..BridgeSide::default()
    }
}

fn draft(operation_id: &str, method: &str, path: &str) -> BridgeRule {
    BridgeRule {
        name: [SUGGEST_NAME_PREFIX, operation_id].concat(),
        kind: BridgeKind::Route,
        contract: [
            method.to_uppercase().as_str(),
            SUGGEST_CONTRACT_SEPARATOR,
            path,
        ]
        .concat(),
        provider: side_of(operation_id),
        consumer: side_of(operation_id),
        reason: None,
    }
}

/// The drafts of an `OpenAPI` or Swagger document in JSON; `None` if `text` is no such document.
/// Two operations with the same `operationId` give one draft (the first).
#[must_use]
pub fn drafts_from_openapi(text: &str) -> Option<FileDrafts> {
    drafts_from_document(&serde_json::from_str(text).ok()?)
}

/// The drafts of an `OpenAPI` or Swagger document that is already read; `None` if it is no such
/// document. The same for JSON and YAML files.
#[must_use]
pub fn drafts_from_document(document: &Value) -> Option<FileDrafts> {
    if document.get(SUGGEST_KEY_OPENAPI).is_none() && document.get(SUGGEST_KEY_SWAGGER).is_none() {
        return None;
    }
    let paths = document.get(SUGGEST_KEY_PATHS)?.as_object()?;
    let mut found = FileDrafts {
        drafts: Vec::new(),
        skipped: 0,
    };
    let mut seen = std::collections::HashSet::new();
    for (path, item) in paths {
        for method in SUGGEST_METHODS {
            let Some(operation) = item.get(method) else {
                continue;
            };
            let id = operation
                .get(SUGGEST_KEY_OPERATION_ID)
                .and_then(Value::as_str);
            match id.filter(|name| !name.trim().is_empty()) {
                Some(name) if seen.insert(name) => {
                    found.drafts.push(draft(name, method, path));
                }
                Some(_) => {}
                None => found.skipped += 1,
            }
        }
    }
    Some(found)
}

/// An interface file of the project: its relative path with `/` and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InterfaceFile {
    pub(crate) path: String,
    pub(crate) text: String,
}

fn looks_like_interface(name: &str) -> bool {
    let lower = name.to_lowercase();
    let is_openapi = SUGGEST_NAME_ENDS.iter().any(|end| lower.ends_with(end))
        && SUGGEST_NAME_STARTS
            .iter()
            .any(|start| lower.starts_with(start));
    is_openapi || lower.ends_with(SUGGEST_PROTO_END)
}

fn relative(root: &std::path::Path, path: &std::path::Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join(SUGGEST_PATH_SEPARATOR)
}

/// The state of one search for interface files.
struct Search<'a> {
    root: &'a std::path::Path,
    /// Gets each file that was read, its text is dropped afterwards (#946); answers whether the
    /// file counts against the limit of files.
    visit: &'a mut dyn FnMut(InterfaceFile) -> bool,
    /// Files that were taken so far.
    taken: usize,
    /// Files that were over the byte limit and so were not read (#949).
    left_out: usize,
    /// Folders still to read, with their depth.
    open: Vec<(std::path::PathBuf, usize)>,
    /// Entries read so far.
    seen: usize,
    /// How many `.proto` files were taken; `OpenAPI` files and `.proto` files have a limit each.
    protos: usize,
    /// Whether a limit left something out.
    cut: bool,
    /// For a search for source files (ADR 0130): which file names are source files. `None` for a
    /// search for interface files.
    source: Option<fn(&str) -> bool>,
    /// Folders besides the usual ones that the search does not enter.
    excluded: &'a [String],
}

/// What a search left out: whether a limit made it stop early, and how many files were over the
/// byte limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Interfaces {
    pub(crate) cut: bool,
    pub(crate) left_out: usize,
}

impl Search<'_> {
    /// Whether the search has reached one of its limits.
    fn exhausted(&self) -> bool {
        self.seen > SUGGEST_MAX_ENTRIES
    }

    /// Whether the limit of files of the kind of `name` is reached; then the search notes the cut.
    fn full_for(&mut self, name: &str) -> bool {
        let proto = name.to_lowercase().ends_with(SUGGEST_PROTO_END);
        let (taken, limit) = if self.source.is_some() {
            (self.taken, SUGGEST_CODE_MAX_FILES)
        } else if proto {
            (self.protos, SUGGEST_MAX_FILES)
        } else {
            (self.taken - self.protos, SUGGEST_MAX_FILES)
        };
        let full = taken >= limit;
        self.cut |= full;
        full
    }

    /// Whether the file `name` is of the kind this search looks for.
    fn wanted(&self, name: &str) -> bool {
        self.source
            .map_or_else(|| looks_like_interface(name), |is_source| is_source(name))
    }

    /// Looks at one entry of a folder of depth `depth`.
    fn look_at(&mut self, entry: &std::fs::DirEntry, depth: usize) {
        let Ok(kind) = entry.file_type() else {
            return;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_dir() {
            if depth < SUGGEST_MAX_DEPTH
                && !SUGGEST_SKIPPED_FOLDERS.contains(&name.as_str())
                && !self.excluded.contains(&name)
            {
                self.open.push((entry.path(), depth + 1));
            }
        } else if kind.is_file() && self.wanted(&name) && !self.full_for(&name) {
            self.take_file(&name, &entry.path());
        }
    }

    /// Reads the file and hands it on; a file that is too big is counted as left out.
    fn take_file(&mut self, name: &str, path: &std::path::Path) {
        match read_interface(self.root, path, self.source.is_some()) {
            Read::File(file) => {
                if (self.visit)(file) {
                    self.taken += 1;
                    self.protos += usize::from(name.to_lowercase().ends_with(SUGGEST_PROTO_END));
                }
            }
            Read::TooBig => self.left_out += 1,
            Read::Unreadable => {}
        }
    }

    /// Reads one folder, in the order of its names; `false` once a limit is reached.
    fn read_folder(&mut self, folder: &std::path::Path, depth: usize) -> bool {
        let Ok(listing) = std::fs::read_dir(folder) else {
            return true;
        };
        let mut entries: Vec<_> = listing.flatten().collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries.into_iter().rev() {
            self.seen += 1;
            if self.exhausted() {
                self.cut = true;
                return false;
            }
            self.look_at(&entry, depth);
        }
        true
    }
}

/// Hands each `OpenAPI` and `.proto` file below `root` to `visit` (folders such as `node_modules`
/// are skipped; links are not followed), one at a time, so no more than one text is held. `visit`
/// answers whether the file counts against the limit of files. The search is bounded in depth,
/// entries, size and number of files per kind, so a huge folder cannot hold it up; folders are
/// read in the order of their names.
pub(crate) fn interface_files(
    root: &std::path::Path,
    visit: &mut dyn FnMut(InterfaceFile) -> bool,
) -> Interfaces {
    search(root, None, &[], visit)
}

/// Hands each source file below `root` whose language has route attributes (ADR 0130) to
/// `visit`, without the folders in `excluded`; bounded like [`interface_files`], with limits of
/// its own for code. Only a file for which `visit` answers `true` (it has a route attribute)
/// counts against the limit of files (#946).
pub(crate) fn code_files(
    root: &std::path::Path,
    excluded: &[String],
    is_source: fn(&str) -> bool,
    visit: &mut dyn FnMut(InterfaceFile) -> bool,
) -> Interfaces {
    search(root, Some(is_source), excluded, visit)
}

fn search(
    root: &std::path::Path,
    source: Option<fn(&str) -> bool>,
    excluded: &[String],
    visit: &mut dyn FnMut(InterfaceFile) -> bool,
) -> Interfaces {
    let mut search = Search {
        root,
        visit,
        taken: 0,
        left_out: 0,
        open: vec![(root.to_path_buf(), 0)],
        seen: 0,
        protos: 0,
        cut: false,
        source,
        excluded,
    };
    while let Some((folder, depth)) = search.open.pop() {
        if !search.read_folder(&folder, depth) {
            break;
        }
    }
    Interfaces {
        cut: search.cut,
        left_out: search.left_out,
    }
}

/// What reading one file gave.
enum Read {
    File(InterfaceFile),
    TooBig,
    Unreadable,
}

/// Reads a file within the byte limit. A text that is not UTF-8 (an older `.cs` or `.java` in
/// Windows-1252) is read with its odd bytes replaced: the attributes and names that are looked for
/// are ASCII (#946).
fn read_interface(root: &std::path::Path, path: &std::path::Path, code: bool) -> Read {
    let limit = if code {
        SUGGEST_CODE_MAX_BYTES
    } else {
        SUGGEST_MAX_FILE_BYTES
    };
    let Ok(meta) = std::fs::metadata(path) else {
        return Read::Unreadable;
    };
    if meta.len() > limit {
        return Read::TooBig;
    }
    match std::fs::read(path) {
        Ok(bytes) => Read::File(InterfaceFile {
            path: relative(root, path),
            text: String::from_utf8_lossy(&bytes).into_owned(),
        }),
        Err(_) => Read::Unreadable,
    }
}
