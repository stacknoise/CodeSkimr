//! Suggestions for bridge rules from the contracts that a project already has (ADR 0126, point 5):
//! every operation of an `OpenAPI` file becomes the draft of a rule of the kind `route`. A draft
//! only names the symbols that the `operationId` suggests; the languages of the two sides are left
//! to the user, who accepts a draft by writing it as a rule. No link appears without that rule.

use serde_json::Value;

use codeskimr_application::config::{BridgeKind, BridgeRule, BridgeSide};

/// The key that marks an `OpenAPI` 3 document.
const KEY_OPENAPI: &str = "openapi";
/// The key that marks a Swagger 2 document.
const KEY_SWAGGER: &str = "swagger";
/// The table of the paths of the interface.
const KEY_PATHS: &str = "paths";
/// The name of an operation that a client or a server is generated from.
const KEY_OPERATION_ID: &str = "operationId";
/// The methods an operation can have; other keys of a path (`parameters`, `summary`) are no
/// operations.
const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];
/// The start of the name of every suggested rule.
const NAME_PREFIX: &str = "openapi-";
/// Between the method and the path in the contract of a draft.
const CONTRACT_SEPARATOR: &str = " ";
/// Matches the symbol whose name ends with the operation, whatever its namespace.
const SYMBOL_PREFIX: &str = "*.";

/// What the suggestions of one `OpenAPI` file are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenApiDrafts {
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

/// The two names a symbol for `operation_id` may have, without a repeated name.
fn symbol_globs(operation_id: &str) -> Vec<String> {
    let mut names = vec![operation_id.to_owned(), capitalised(operation_id)];
    names.dedup();
    names
        .into_iter()
        .map(|name| [SYMBOL_PREFIX, name.as_str()].concat())
        .collect()
}

fn side_of(operation_id: &str) -> BridgeSide {
    BridgeSide {
        symbols: symbol_globs(operation_id),
        ..BridgeSide::default()
    }
}

fn draft(operation_id: &str, method: &str, path: &str) -> BridgeRule {
    BridgeRule {
        name: [NAME_PREFIX, operation_id].concat(),
        kind: BridgeKind::Route,
        contract: [method.to_uppercase().as_str(), CONTRACT_SEPARATOR, path].concat(),
        provider: side_of(operation_id),
        consumer: side_of(operation_id),
        reason: None,
    }
}

/// The drafts of an `OpenAPI` or Swagger document in JSON; `None` if `text` is no such document.
/// Two operations with the same `operationId` give one draft (the first).
#[must_use]
pub fn drafts_from_openapi(text: &str) -> Option<OpenApiDrafts> {
    let document: Value = serde_json::from_str(text).ok()?;
    if document.get(KEY_OPENAPI).is_none() && document.get(KEY_SWAGGER).is_none() {
        return None;
    }
    let paths = document.get(KEY_PATHS)?.as_object()?;
    let mut found = OpenApiDrafts {
        drafts: Vec::new(),
        skipped: 0,
    };
    for (path, item) in paths {
        for method in METHODS {
            let Some(operation) = item.get(method) else {
                continue;
            };
            let id = operation.get(KEY_OPERATION_ID).and_then(Value::as_str);
            match id.filter(|name| !name.trim().is_empty()) {
                Some(name)
                    if found
                        .drafts
                        .iter()
                        .all(|known| known.name != [NAME_PREFIX, name].concat()) =>
                {
                    found.drafts.push(draft(name, method, path));
                }
                Some(_) => {}
                None => found.skipped += 1,
            }
        }
    }
    Some(found)
}

/// Folders that never hold the interface of the project itself.
const SKIPPED_FOLDERS: [&str; 7] = [
    ".git",
    ".claude",
    "node_modules",
    "target",
    "dist",
    "build",
    "vendor",
];
/// How deep below the project folder interface files are looked for.
const MAX_DEPTH: usize = 6;
/// The most folder entries one search reads.
const MAX_ENTRIES: usize = 50_000;
/// The largest interface file that is read, in bytes.
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
/// The most interface files one search returns.
const MAX_FILES: usize = 20;
/// A file name that starts like this (in lower case) and ends in `.json` may be an interface.
const NAME_STARTS: [&str; 2] = ["openapi", "swagger"];
/// The ending of the files that are read.
const NAME_END: &str = ".json";

/// An `OpenAPI` file of the project: its relative path with `/` and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InterfaceFile {
    pub(crate) path: String,
    pub(crate) text: String,
}

fn looks_like_interface(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(NAME_END) && NAME_STARTS.iter().any(|start| lower.starts_with(start))
}

fn relative(root: &std::path::Path, path: &std::path::Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The state of one search for interface files.
struct Search<'a> {
    root: &'a std::path::Path,
    found: Vec<InterfaceFile>,
    /// Folders still to read, with their depth.
    open: Vec<(std::path::PathBuf, usize)>,
    /// Entries read so far.
    seen: usize,
}

impl Search<'_> {
    /// Whether the search has reached one of its limits.
    fn exhausted(&self) -> bool {
        self.seen > MAX_ENTRIES || self.found.len() >= MAX_FILES
    }

    /// Looks at one entry of a folder of depth `depth`.
    fn look_at(&mut self, entry: &std::fs::DirEntry, depth: usize) {
        let Ok(kind) = entry.file_type() else {
            return;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_dir() {
            if depth < MAX_DEPTH && !SKIPPED_FOLDERS.contains(&name.as_str()) {
                self.open.push((entry.path(), depth + 1));
            }
        } else if kind.is_file()
            && looks_like_interface(&name)
            && let Some(file) = read_interface(self.root, &entry.path())
        {
            self.found.push(file);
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
                return false;
            }
            self.look_at(&entry, depth);
        }
        true
    }
}

/// The `OpenAPI` files below `root` (folders such as `node_modules` are skipped; links are not
/// followed). The search is bounded in depth, entries, size and number of files, so a huge folder
/// cannot hold it up; folders are read in the order of their names.
pub(crate) fn interface_files(root: &std::path::Path) -> Vec<InterfaceFile> {
    let mut search = Search {
        root,
        found: Vec::new(),
        open: vec![(root.to_path_buf(), 0)],
        seen: 0,
    };
    while let Some((folder, depth)) = search.open.pop() {
        if !search.read_folder(&folder, depth) {
            break;
        }
    }
    search.found
}

fn read_interface(root: &std::path::Path, path: &std::path::Path) -> Option<InterfaceFile> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE_BYTES {
        return None;
    }
    Some(InterfaceFile {
        path: relative(root, path),
        text: std::fs::read_to_string(path).ok()?,
    })
}
