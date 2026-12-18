//! Counting a folder for the choice of sub projects (ADR 0256): the walk of a scan, with files and
//! lines per folder and the marker files of each folder. It parses nothing and stores nothing.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BrowsedFolder, BrowsedLanguage, FolderBrowser};
use codeskimr_domain::{FolderPath, LanguageId, Scope};
use codeskimr_fsguard::open_regular;
use ignore::DirEntry;

use crate::consts::{BROWSE_BUFFER_BYTES, LINE_BREAK, MARKER_SUFFIX_STAR, RELATIVE_PATH_SEPARATOR};
use crate::discovery::{DiscoveryConfig, builder};
use crate::error::SourceError;
use crate::folder::open_folder;
use crate::languages::LanguageMap;
use crate::paths::relative_path;

/// Counts the folders of a folder source.
///
/// A marker is a file name (`Cargo.toml`) or a name with a leading `*` (`*.csproj`, matched at the
/// end of the file name, letter case ignored). The size limit of a scan applies: the browse of a
/// folder that no scan could read fails like the scan.
#[derive(Debug, Clone)]
pub struct WalkBrowser {
    config: DiscoveryConfig,
    languages: LanguageMap,
    markers: Vec<String>,
}

impl WalkBrowser {
    /// Creates the adapter.
    #[must_use]
    pub const fn new(
        config: DiscoveryConfig,
        languages: LanguageMap,
        markers: Vec<String>,
    ) -> Self {
        Self {
            config,
            languages,
            markers,
        }
    }

    /// Whether a file name is one of the markers.
    fn is_marker(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.markers.iter().any(|marker| {
            let marker = marker.to_lowercase();
            marker
                .strip_prefix(MARKER_SUFFIX_STAR)
                .map_or(name == marker, |suffix| name.ends_with(suffix))
        })
    }
}

/// What one folder holds directly, before the totals are made.
#[derive(Default)]
struct Direct {
    languages: BTreeMap<LanguageId, u64>,
    lines: u64,
    markers: Vec<String>,
}

impl WalkBrowser {
    /// Notes one file in the folder that holds it: its marker, and for a file of a known language
    /// its line count. `bytes` adds up what was read, against the limit of a scan.
    fn note(
        &self,
        slot: &mut Direct,
        (root, entry): (&FolderPath, &DirEntry),
        bytes: &mut u64,
    ) -> Result<(), SourceError> {
        let name = entry.file_name().to_string_lossy();
        if self.is_marker(&name) {
            slot.markers.push(name.into_owned());
        }
        let Some(language) = self.languages.detect(entry.path()) else {
            return Ok(());
        };
        let size = entry.metadata().map_or(0, |data| data.len());
        *bytes = bytes.saturating_add(size);
        if *bytes > self.config.max_total_bytes {
            return Err(SourceError::TooLarge {
                limit_bytes: self.config.max_total_bytes,
            });
        }
        let lines = count_lines(entry.path(), size)
            .map_err(|_| SourceError::PathNotFound { path: root.clone() })?;
        *slot.languages.entry(language.clone()).or_default() += 1;
        slot.lines += lines;
        Ok(())
    }
}

impl FolderBrowser for WalkBrowser {
    fn browse(
        &self,
        root: &FolderPath,
        cancel: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, CodedError> {
        open_folder(root)?;
        let base = Path::new(root.as_str());
        let walk = builder(base, &Scope::default(), &self.config.excluded_folders).build();
        let mut direct: BTreeMap<String, Direct> = BTreeMap::new();
        let mut bytes = 0_u64;
        for entry in walk.take_while(|_| !cancel.is_cancelled()) {
            let entry = entry.map_err(|_| SourceError::PathNotFound { path: root.clone() })?;
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                continue;
            }
            let Some(folder) = folder_of(base, entry.path()) else {
                continue;
            };
            self.note(
                direct.entry(folder).or_default(),
                (root, &entry),
                &mut bytes,
            )?;
        }
        Ok(totals(direct))
    }
}

/// The folder of a file below `base`, `""` for a file in `base` itself; `None` for a path that is
/// not valid UTF-8.
fn folder_of(base: &Path, file: &Path) -> Option<String> {
    let parent = file.parent().unwrap_or(base);
    if parent == base {
        return Some(String::new());
    }
    relative_path(base, parent).map(|path| path.as_str().to_owned())
}

/// The number of lines of a file: the line breaks, plus one for a last line without a break.
fn count_lines(path: &Path, size: u64) -> std::io::Result<u64> {
    // Reads no more than the size that was counted against the limit, even if the file grows.
    let file = open_regular(path)?.take(size);
    let mut reader = BufReader::with_capacity(BROWSE_BUFFER_BYTES, file);
    let (mut lines, mut last) = (0_u64, None);
    loop {
        let chunk = reader.fill_buf()?;
        let Some(&end) = chunk.last() else {
            break;
        };
        // A chunk with n line breaks falls into n + 1 parts.
        lines += chunk.split(|byte| *byte == LINE_BREAK).count() as u64 - 1;
        last = Some(end);
        let used = chunk.len();
        reader.consume(used);
    }
    Ok(lines + u64::from(last.is_some_and(|byte| byte != LINE_BREAK)))
}

/// Adds every folder to the folders above it and keeps the folders that hold code or a marker.
fn totals(direct: BTreeMap<String, Direct>) -> Vec<BrowsedFolder> {
    let mut folders: BTreeMap<String, BrowsedFolder> = BTreeMap::new();
    for (path, own) in direct {
        for above in self_and_parents(&path) {
            let folder = folders.entry(above.clone()).or_insert_with(|| empty(above));
            folder.lines += own.lines;
            for (language, files) in &own.languages {
                folder.files += files;
                add_language(&mut folder.languages, language, *files);
            }
        }
        if let Some(folder) = folders.get_mut(&path) {
            folder.markers.extend(own.markers);
            folder.markers.sort();
        }
    }
    let mut kept: Vec<BrowsedFolder> = folders
        .into_values()
        .filter(|folder| folder.files > 0 || !folder.markers.is_empty())
        .collect();
    for folder in &mut kept {
        folder.languages.sort_by(|a, b| {
            b.files
                .cmp(&a.files)
                .then_with(|| a.language.cmp(&b.language))
        });
    }
    kept
}

fn empty(path: String) -> BrowsedFolder {
    BrowsedFolder {
        path,
        files: 0,
        lines: 0,
        languages: Vec::new(),
        markers: Vec::new(),
    }
}

fn add_language(languages: &mut Vec<BrowsedLanguage>, language: &LanguageId, files: u64) {
    match languages
        .iter_mut()
        .find(|known| known.language == *language)
    {
        Some(known) => known.files += files,
        None => languages.push(BrowsedLanguage {
            language: language.clone(),
            files,
        }),
    }
}

/// The folder and every folder above it up to the root (`""`), the folder first.
fn self_and_parents(path: &str) -> Vec<String> {
    let mut found = vec![path.to_owned()];
    let mut rest = path;
    while let Some((above, _)) = rest.rsplit_once(RELATIVE_PATH_SEPARATOR) {
        found.push(above.to_owned());
        rest = above;
    }
    if !path.is_empty() {
        found.push(String::new());
    }
    found
}
