//! The `ReferenceImporter` port: reads an index, converts its columns and maps it onto the
//! snapshot (ADR 0033).

use std::collections::HashSet;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ImportRequest, Imported, ReferenceImporter, SourceText};
use codeskimr_domain::{FolderPath, Reference, RelativePath, SourceFile};

use crate::columns::convert_columns;
use crate::consts::{FIRST_LINE, MAX_REFERENCES_PER_IMPORT};
use crate::create::Creation;
use crate::decode::read_index;
use crate::mapping::{ImportOutcome, SnapshotView, import_with_sites};
use crate::model::{PositionEncoding, ScipIndex};

/// Imports SCIP indexes. `text` gives the lines of the project files, which the conversion of
/// UTF-16 and UTF-32 columns needs.
pub struct ScipImporter {
    text: Arc<dyn SourceText>,
}

impl ScipImporter {
    /// An importer that reads source lines through `text`.
    #[must_use]
    pub fn new(text: Arc<dyn SourceText>) -> Self {
        Self { text }
    }

    /// The lines of a file; `None` if it cannot be read, which leaves its occurrences unchanged.
    fn lines(&self, root: &FolderPath, path: &RelativePath, max_bytes: u64) -> Option<Vec<String>> {
        self.text
            .excerpt(root, path, (FIRST_LINE, u32::MAX), (u32::MAX, max_bytes))
            .ok()
            .map(|excerpt| excerpt.lines)
    }
}

impl std::fmt::Debug for ScipImporter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(std::any::type_name::<Self>()).finish()
    }
}

/// What the import may create and how many references it may produce, from the request.
fn creation_of<'a>(request: &ImportRequest<'a>) -> Creation<'a> {
    Creation {
        kinds: request.symbol_kinds,
        separator: request.separator,
        max_symbols: request.max_created_symbols,
        library_root: request.library_root,
        names_after_file: request.names_after_file,
        max_references: MAX_REFERENCES_PER_IMPORT,
        min_uses: request.min_project_uses,
    }
}

/// Puts the folder of the run in front of every document: the indexer named its files relative
/// to the folder it ran in, the snapshot names them relative to the project (ADR 0100).
fn place_in_workspace(index: &mut ScipIndex, workspace: &RelativePath) {
    // A document whose path cannot be placed is dropped, never mapped onto a file of the root.
    index.documents.retain_mut(|document| {
        document
            .path
            .in_folder(workspace)
            .map(|path| document.path = path)
            .is_some()
    });
}

/// A file that was read as Windows-1252 has one byte per character, so the columns of an indexer
/// that read it so are counts of characters of the decoded text, whatever encoding the index
/// names (ADR 0214); the conversion then gives the bytes of the decoded text.
fn count_characters_of_legacy_files(index: &mut ScipIndex, files: &[SourceFile]) {
    let legacy: HashSet<&RelativePath> = files
        .iter()
        .filter(|file| file.legacy_text)
        .map(|file| &file.path)
        .collect();
    for document in &mut index.documents {
        if legacy.contains(&document.path) {
            document.encoding = PositionEncoding::Utf32;
        }
    }
}

/// The result of the import: the references only of the files that the index covers.
fn imported_of(outcome: ImportOutcome) -> Imported {
    let references: Vec<Reference> = outcome
        .references
        .into_iter()
        .filter(|reference| outcome.covered.binary_search(&reference.file).is_ok())
        .collect();
    Imported {
        files: outcome.covered,
        symbols: outcome.symbols,
        references,
        disowned: outcome.disowned,
        mapped: outcome.stats.mapped,
        dropped: outcome.stats.dropped(),
        outside_scan: outcome.stats.outside_scan,
    }
}

impl ReferenceImporter for ScipImporter {
    fn import(&self, request: &ImportRequest<'_>) -> Result<Imported, CodedError> {
        let mut index =
            read_index(request.index, request.max_index_bytes).map_err(CodedError::caused_by)?;
        if let Some(workspace) = request.workspace {
            place_in_workspace(&mut index, workspace);
        }
        count_characters_of_legacy_files(&mut index, request.files);
        let known: HashSet<&RelativePath> = request.files.iter().map(|file| &file.path).collect();
        // Only files of the snapshot are read, and only up to the limit: the paths come from a
        // process that ran project code.
        convert_columns(&mut index, &mut |path| {
            known
                .contains(path)
                .then(|| self.lines(request.root, path, request.max_file_bytes))
                .flatten()
        });
        let view = SnapshotView {
            files: request.files,
            symbols: request.symbols,
            references: request.references,
        };
        let creation = creation_of(request);
        let outcome = import_with_sites(
            &index,
            &view,
            (request.min_mapped, &creation),
            request.import_sites,
        )
        .map_err(CodedError::caused_by)?;
        Ok(imported_of(outcome))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::columns::convert_columns;
    use crate::model::{Occurrence, ScipDocument, SymbolRef};
    use codeskimr_domain::{ContentHash, FileId, LanguageId, Loc, Position, SnapshotId, Span};

    fn file(path: &str, legacy_text: bool) -> SourceFile {
        SourceFile {
            id: FileId::new(1),
            snapshot: SnapshotId::new(1),
            path: RelativePath::new(path).unwrap(),
            language: LanguageId::new("csharp").unwrap(),
            content_hash: ContentHash::new("h").unwrap(),
            loc: Loc(1),
            syntax_problems: Vec::new(),
            legacy_text,
        }
    }

    #[test]
    fn the_columns_of_a_windows_1252_file_become_bytes_of_the_decoded_text() {
        let place = |column| Position { line: 0, column };
        let document = |path: &str| ScipDocument {
            path: RelativePath::new(path).unwrap(),
            encoding: PositionEncoding::Utf8,
            occurrences: vec![Occurrence {
                range: Span::new(place(2), place(3)).unwrap(),
                symbol: SymbolRef(0),
                roles: 0,
            }],
            infos: Vec::new(),
            extents: std::collections::HashMap::new(),
            local_names: std::collections::HashMap::new(),
            facts: crate::model::TextFacts::default(),
        };
        let mut index = ScipIndex {
            documents: vec![document("old.cs"), document("new.cs")],
            ..ScipIndex::default()
        };
        count_characters_of_legacy_files(
            &mut index,
            &[file("old.cs", true), file("new.cs", false)],
        );
        let lines = vec!["\u{e9} x".to_owned()];
        convert_columns(&mut index, &mut |_| Some(lines.clone()));
        let columns: Vec<u32> = index
            .documents
            .iter()
            .map(|document| document.occurrences[0].range.start().column)
            .collect();
        // The raw column 2 is the `x` after "é ": byte 3 of the decoded text. The UTF-8 document
        // keeps its columns.
        assert_eq!(columns, [3, 2]);
    }
}
