//! The command `scans.syntax_errors`: the files of the newest scan that the parser read with
//! syntax errors (`PRS-103`, ADR 0122), so that the scan tab can name them and open them.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    ports::{ProjectCatalog, SyntaxErrorFile},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{Permission, ProjectId, in_test_folder};
use serde::{Deserialize, Serialize};

use super::consts::{SYNTAX_ERRORS, SYNTAX_ERRORS_DESCRIPTION, SYNTAX_ERRORS_TITLE};

/// The input of `scans.syntax_errors`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntaxErrorsInput {
    /// Id of the project.
    pub project: u64,
}

/// The first symbol of a file: what the explorer needs to open it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FirstSymbol {
    /// Id of the symbol in the newest scan, what the explorer opens it by.
    pub id: u64,
    /// Qualified name of the symbol.
    pub name: String,
    /// Kind label of the symbol.
    pub kind: String,
}

/// One file that was read with syntax errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyntaxErrorRow {
    /// The path of the file, relative to the root of the project.
    pub path: String,
    /// The language of the file.
    pub language: String,
    /// Lines of code of the file.
    pub loc: u32,
    /// Whether the file lies in a test folder (a fixture that is broken on purpose, for one), so
    /// that the screen can hide it.
    pub test: bool,
    /// The first symbol of the file, `null` if the parser found none.
    pub symbol: Option<FirstSymbol>,
}

/// The answer of `scans.syntax_errors`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyntaxErrorsOut {
    /// The files in the order of their paths; empty before the first scan.
    pub files: Vec<SyntaxErrorRow>,
}

/// The row of a file; `test_names` are the folder names that mark test code.
fn row_of(file: SyntaxErrorFile, test_names: &[String]) -> SyntaxErrorRow {
    SyntaxErrorRow {
        test: in_test_folder(&file.path, test_names),
        path: file.path.as_str().to_owned(),
        language: file.language.as_str().to_owned(),
        loc: file.loc,
        symbol: file.symbol.map(|symbol| FirstSymbol {
            id: symbol.id,
            name: symbol.name,
            kind: symbol.kind,
        }),
    }
}

/// The answer of `scans.syntax_errors` for one project, also what `codeskimr syntax-errors` prints.
///
/// # Errors
/// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
pub(crate) fn syntax_errors_answer(
    catalog: &dyn ProjectCatalog,
    project: ProjectId,
    test_names: &[String],
) -> Result<SyntaxErrorsOut, CodedError> {
    let files = catalog.syntax_error_files(project)?;
    Ok(SyntaxErrorsOut {
        files: files
            .into_iter()
            .map(|file| row_of(file, test_names))
            .collect(),
    })
}

/// Lists the files of the newest scan that were read with syntax errors.
pub struct ScansSyntaxErrors {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
    /// The folder names that mark test code (`conventions.test_folders`).
    pub(super) test_names: Vec<String>,
}

impl Command for ScansSyntaxErrors {
    type Input = SyntaxErrorsInput;
    type Output = SyntaxErrorsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYNTAX_ERRORS),
        title_key: SYNTAX_ERRORS_TITLE,
        description_key: SYNTAX_ERRORS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<SyntaxErrorsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        syntax_errors_answer(
            self.catalog.as_ref(),
            ProjectId::new(request.input.project),
            &self.test_names,
        )
    }
}
