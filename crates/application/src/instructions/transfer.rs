//! Import and export of files (ADR 0153, package 4). The files themselves are the business of the
//! caller (it checks the paths and reads and writes them); this part decides what an imported text
//! becomes and what an exported text holds.
//!
//! - **An import is always a proposal.** Whatever the file says, the document is `proposed`, its
//!   origin is `imported`, and it passes the same checks and the redaction as any text.
//! - **An export holds approved text for all agents and nothing else.** A proposal, a text that
//!   is `own` and a text that nobody approved never reach a file that other tools read as
//!   instructions.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Instruction, InstructionContent, InstructionOrigin, InstructionScope, InstructionStatus,
    InstructionVisibility, NewInstruction, ProjectId,
};

use super::{InstructionService, ListFilter, Saved, Viewer, Written};
use crate::consts::{
    INSTRUCTION_EXPORT_BLANK, INSTRUCTION_EXPORT_BREAK, INSTRUCTION_EXPORT_CONTROL_REPLACEMENT,
    INSTRUCTION_EXPORT_HEADER, INSTRUCTION_EXPORT_HEADING, INSTRUCTION_EXPORT_SCOPE_JOIN,
    INSTRUCTION_EXPORT_SCOPE_LABEL, INSTRUCTION_IMPORT_AUTHOR,
};
use crate::error::CodedError;
use crate::ports::InstructionCreation;

/// A file that a person asked to import, after the caller has read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileImport {
    /// The title the document gets: the name of the file.
    pub title: String,
    /// The text of the file.
    pub text: String,
    /// The path of the file inside the project folder.
    pub source_path: String,
    /// A hash of the bytes that were read.
    pub source_hash: String,
}

/// The text of an export and how many documents it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exported {
    /// The Markdown text of the file.
    pub text: String,
    /// How many approved documents it holds.
    pub documents: u32,
    /// How many of them no person approved: an agent text that `direct` let pass, and any text
    /// stored before `approved_by` existed. A person who wrote or approved a text is recorded in
    /// `approved_by`, so these are the texts to warn about.
    pub unreviewed_documents: u32,
}

impl InstructionService {
    /// Stores the text of a file as a proposal for a new document of the project.
    ///
    /// # Errors
    /// `INS-103` for an empty file, `INS-102` for a text over the limit, `INS-501` if the project
    /// holds the most documents or proposals that are allowed.
    pub fn import(&self, project: ProjectId, file: FileImport) -> Result<Written, CodedError> {
        if file.text.trim().is_empty() || file.title.trim().is_empty() {
            return Err(CodedError::new(ErrorCode::InstructionInvalid));
        }
        if file.text.len() > self.limits.body
            || file.title.chars().count() > self.limits.title
            || file.source_path.chars().count() > self.limits.scope_name
        {
            return Err(CodedError::new(ErrorCode::InstructionTextTooLarge));
        }
        let content = InstructionContent {
            title: self.redactor.redact(&file.title),
            body: self.redactor.redact(&file.text),
            reason: None,
        };
        let redacted = content.title != file.title || content.body != file.text;
        let creation = InstructionCreation {
            new: NewInstruction {
                project,
                content,
                scope: InstructionScope::project(),
                visibility: InstructionVisibility::Project,
                status: InstructionStatus::Proposed,
                origin: InstructionOrigin::Imported,
                author_name: INSTRUCTION_IMPORT_AUTHOR.to_owned(),
                source_path: Some(self.redactor.redact(&file.source_path)),
                source_hash: Some(file.source_hash),
                approved_by: None,
            },
            now: self.clock.now(),
            limits: self.limits.store(),
        };
        let instruction = self.store.create_instruction(&creation)?;
        Ok(Written {
            saved: Saved::Document(instruction),
            redacted,
            outdated: 0,
        })
    }

    /// The text of the export: the approved documents for all agents, nothing else.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn export(&self, project: ProjectId) -> Result<Exported, CodedError> {
        let filter = ListFilter {
            status: Some(InstructionStatus::Approved),
            ..ListFilter::default()
        };
        let found: Vec<Instruction> = self
            .list(project, Viewer::Person, filter)?
            .into_iter()
            .filter(|one| one.visibility == InstructionVisibility::Project)
            .collect();
        let mut text = String::from(INSTRUCTION_EXPORT_HEADER);
        text.push_str(INSTRUCTION_EXPORT_BREAK);
        for one in &found {
            text.push_str(INSTRUCTION_EXPORT_BREAK);
            text.push_str(&section(one));
        }
        let unreviewed = found.iter().filter(|one| !one.approved_by_person()).count();
        Ok(Exported {
            text: self.redactor.redact(&text),
            documents: u32::try_from(found.len()).unwrap_or(u32::MAX),
            unreviewed_documents: u32::try_from(unreviewed).unwrap_or(u32::MAX),
        })
    }
}

/// One document as a section: a heading, the scope and the text.
fn section(one: &Instruction) -> String {
    let title: String = one
        .content
        .title
        .chars()
        .map(|letter| {
            if letter.is_control() {
                INSTRUCTION_EXPORT_CONTROL_REPLACEMENT
            } else {
                letter
            }
        })
        .collect();
    let scope = [one.scope.kind.label(), one.scope.name.as_str()]
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(INSTRUCTION_EXPORT_SCOPE_JOIN);
    [
        format!("{INSTRUCTION_EXPORT_HEADING}{title}"),
        format!("{INSTRUCTION_EXPORT_SCOPE_LABEL}{scope}"),
        one.content.body.trim_end().to_owned(),
        String::new(),
    ]
    .join(INSTRUCTION_EXPORT_BLANK)
}
