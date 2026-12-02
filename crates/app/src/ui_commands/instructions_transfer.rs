//! The commands that import files into the instructions and export them to files (ADR 0153,
//! package 4). All three are commands of the UI only (`UiProof::Required`): the registry refuses
//! them without the proof before it looks at the right, so the console, MCP and a REST call from
//! another program never reach them. The checks of the paths are in `instructions_files`.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::{
    FileImport, INSTRUCTION_IMPORT_MAX, ListFilter, Saved, Viewer,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Instruction, Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{
    INSTRUCTION_EXPORT_FILES, INSTRUCTIONS_EXPORT, INSTRUCTIONS_EXPORT_DESCRIPTION,
    INSTRUCTIONS_EXPORT_TITLE, INSTRUCTIONS_FILES, INSTRUCTIONS_FILES_DESCRIPTION,
    INSTRUCTIONS_FILES_TITLE, INSTRUCTIONS_IMPORT, INSTRUCTIONS_IMPORT_DESCRIPTION,
    INSTRUCTIONS_IMPORT_TITLE, INSTRUCTIONS_SCHEMA,
};
use super::instructions::{InstructionPorts, ProjectInput};
use super::instructions_files::{
    Target, Wrote, candidates, export_target, folder_of, read_import, write_export,
};
use super::instructions_wire::InstructionOut;

/// The descriptor of a command of the files: it asks for `manage` and the proof of the UI.
const fn descriptor(
    id: &'static str,
    (title_key, description_key): (&'static str, &'static str),
) -> CommandDescriptor {
    CommandDescriptor {
        permission: Permission::Manage,
        read_only: false,
        shortcut: None,
        description_key,
        title_key,
        id: CommandId::new(id),
    }
}

/// A file of the project that can be imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportableOut {
    /// The path below the project folder.
    pub path: String,
    /// The size in bytes.
    pub bytes: u64,
    /// Whether a document was imported from this path before.
    pub imported: bool,
}

/// A file that an export may write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportableOut {
    /// The name of the file, at the root of the project folder.
    pub file: &'static str,
    /// Whether the file exists, so that writing it replaces it.
    pub exists: bool,
    /// Whether the name is taken by a link or something that is not a plain file: the export
    /// refuses to write it, whatever the request says.
    pub blocked: bool,
}

/// The answer of `instructions.files`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilesOut {
    /// The version of this answer.
    pub schema: u32,
    /// Whether the project has a folder on this machine; without it nothing can be read or written.
    pub folder: bool,
    /// The files the import offers.
    pub import: Vec<ImportableOut>,
    /// The files the export may write.
    pub export: Vec<ExportableOut>,
    /// The most bytes of a file that is imported.
    pub import_max: usize,
    /// How many approved instructions for all agents an export would write; with none it refuses.
    pub documents: u32,
    /// How many of them an agent wrote (the origin stays `agent` even after a person approved it).
    pub agent_documents: u32,
    /// The setting `instructions.agent_write` of the project.
    pub agent_write: &'static str,
}

/// Shows the files of the project folder that the import and the export deal with.
pub struct InstructionsFiles {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsFiles {
    type Input = ProjectInput;
    type Output = FilesOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_FILES,
        (INSTRUCTIONS_FILES_TITLE, INSTRUCTIONS_FILES_DESCRIPTION),
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<FilesOut, CodedError> {
        let project = self.ports.project(request.input.project)?;
        let agent_write = self.ports.service.agent_write(project)?.label();
        let mut out = FilesOut {
            schema: INSTRUCTIONS_SCHEMA,
            folder: false,
            import: Vec::new(),
            export: Vec::new(),
            import_max: INSTRUCTION_IMPORT_MAX,
            documents: 0,
            agent_documents: 0,
            agent_write,
        };
        let Ok(root) = folder_of(&self.ports.project_source(project)?) else {
            return Ok(out);
        };
        let known = self
            .ports
            .service
            .list(project, Viewer::Person, ListFilter::default())?;
        out.folder = true;
        out.import = importable(&root, &known);
        out.export = exportable(&root);
        let exported = self.ports.service.export(project)?;
        out.documents = exported.documents;
        out.agent_documents = exported.agent_documents;
        Ok(out)
    }
}

/// The files of the import that exist, each marked if a document came from its path.
fn importable(root: &Path, known: &[Instruction]) -> Vec<ImportableOut> {
    candidates(root)
        .into_iter()
        .map(|(path, bytes)| ImportableOut {
            imported: known
                .iter()
                .any(|one| one.source_path.as_deref() == Some(path.as_str())),
            path,
            bytes,
        })
        .collect()
}

/// The names of the export with what is found under them.
fn exportable(root: &Path) -> Vec<ExportableOut> {
    INSTRUCTION_EXPORT_FILES
        .iter()
        .map(|file| {
            let target = export_target(root, file);
            ExportableOut {
                file,
                exists: target == Target::File,
                blocked: target == Target::Blocked,
            }
        })
        .collect()
}

/// The input of `instructions.import`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportInput {
    /// Id of the project.
    pub project: u64,
    /// The file, relative to the project folder.
    pub path: String,
}

/// The answer of `instructions.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportOut {
    /// The version of this answer.
    pub schema: u32,
    /// The document that the import made: a proposal, never approved text.
    pub instruction: InstructionOut,
    /// Whether something that looks like a secret was masked.
    pub redacted: bool,
}

/// Imports a file of the project folder as a proposal.
pub struct InstructionsImport {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsImport {
    type Input = ImportInput;
    type Output = ImportOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_IMPORT,
        (INSTRUCTIONS_IMPORT_TITLE, INSTRUCTIONS_IMPORT_DESCRIPTION),
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<ImportOut, CodedError> {
        let input = request.input;
        let project = self.ports.project(input.project)?;
        let root = folder_of(&self.ports.project_source(project)?)?;
        let file = read_import(&root, &input.path, INSTRUCTION_IMPORT_MAX)?;
        let written = self.ports.service.import(
            project,
            FileImport {
                title: file.name,
                text: file.text,
                source_path: file.path,
                source_hash: file.hash,
            },
        )?;
        let Saved::Document(instruction) = written.saved else {
            return Err(CodedError::new(
                codeskimr_codes::ErrorCode::UnexpectedInternalError,
            ));
        };
        Ok(ImportOut {
            schema: INSTRUCTIONS_SCHEMA,
            instruction: InstructionOut::of(&instruction, true, 0),
            redacted: written.redacted,
        })
    }
}

/// The input of `instructions.export`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportInput {
    /// Id of the project.
    pub project: u64,
    /// The file to write: one of the fixed names, at the root of the project folder.
    pub file: String,
    /// Whether a file that exists may be replaced. Without it the answer says that it exists and
    /// nothing is written.
    #[serde(default)]
    pub replace: bool,
}

/// The answer of `instructions.export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportOut {
    /// The version of this answer.
    pub schema: u32,
    /// The name of the file.
    pub file: &'static str,
    /// Whether the file was written.
    pub written: bool,
    /// Whether the file exists and was left alone, because it was not to be replaced.
    pub exists: bool,
    /// How many documents the file holds (or would hold).
    pub documents: u32,
    /// The size of the text in bytes.
    pub bytes: usize,
}

/// Writes the approved instructions for all agents into a file of the project folder.
pub struct InstructionsExport {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsExport {
    type Input = ExportInput;
    type Output = ExportOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_EXPORT,
        (INSTRUCTIONS_EXPORT_TITLE, INSTRUCTIONS_EXPORT_DESCRIPTION),
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<ExportOut, CodedError> {
        let input = request.input;
        let project: ProjectId = self.ports.project(input.project)?;
        let name = super::instructions_files::export_name(&input.file)?;
        let root = folder_of(&self.ports.project_source(project)?)?;
        let exported = self.ports.service.export(project)?;
        if exported.documents == 0 {
            return Err(CodedError::new(ErrorCode::InstructionExportEmpty));
        }
        let wrote = write_export(&root, name, (&exported.text, input.replace))?;
        Ok(ExportOut {
            schema: INSTRUCTIONS_SCHEMA,
            file: name,
            written: wrote == Wrote::Written,
            exists: wrote == Wrote::Exists,
            documents: exported.documents,
            bytes: exported.text.len(),
        })
    }
}
