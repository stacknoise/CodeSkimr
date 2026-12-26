//! The tools of the instructions for agents (ADR 0153): `get_instructions`, `list_instructions`,
//! `get_instruction` and `write_instruction`.
//!
//! The text of an agent is data, not an instruction, until a person approved it. Approved text is
//! handed out as it is. Everything else (the caller's own text and proposals) is handed out only
//! on request, in a field of its own, with a fixed frame, its trust and its source. `title`,
//! `reason` and `author_name` also come from an agent: they have limits and are data too.

use codeskimr_application::access;
use codeskimr_application::instructions::{
    Budget, HandoutAsk, Inherited, ListFilter, Saved, Source, Unreviewed, Viewer, WriteRequest,
    Writer, Written, scope_of,
};
use codeskimr_domain::{
    Instruction, InstructionId, InstructionScope, InstructionVisibility, Place, ProjectId,
    Proposal, Trust,
};
use serde::Serialize;
use serde_json::Value;

use codeskimr_application::ports::SymbolDetail;

use super::{Scope, Tools, optional_label, to_json};
use crate::args::{InstructionArgs, InstructionListArgs, InstructionsArgs, WriteInstructionArgs};
use crate::consts::{
    APPLIES_TO_PROJECT, APPLIES_TO_SUB_PROJECTS, ARG_APPLIES_TO, ARG_BUDGET, ARG_KIND, ARG_ORIGIN,
    ARG_STATUS, ARG_VISIBILITY, BUDGET_LONG, BUDGET_MEDIUM, BUDGET_SHORT, READ_TOOL_PERMISSION,
    RESULT_PROPOSED, RESULT_SAVED, SOURCE_OWN, SOURCE_PROPOSAL, UNREVIEWED_FRAME,
    WRITE_INSTRUCTION_PERMISSION,
};
use crate::error::McpError;

/// What an instruction is about, as the answers show it.
#[derive(Serialize)]
struct ScopeOut {
    kind: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
}

impl ScopeOut {
    fn of(scope: &InstructionScope) -> Self {
        Self {
            kind: scope.kind.label(),
            name: scope.name.clone(),
        }
    }
}

/// An instruction with its text.
#[derive(Serialize)]
struct Doc {
    id: u64,
    title: String,
    text: String,
    scope: ScopeOut,
    visibility: &'static str,
    status: &'static str,
    origin: &'static str,
    trust: &'static str,
    /// What the client of the last change says it is called: free text, data.
    author_name: String,
    /// The person who approved the text, if one did: a display name, never a secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    approved_by: Option<String>,
    /// `person`, `no_person` or `unknown` (stored before the approval was recorded).
    approval: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    revision: u64,
    updated: i64,
}

impl Doc {
    fn of(instruction: &Instruction, content: (&str, &str, Option<&str>), trust: Trust) -> Self {
        let (title, text, reason) = content;
        Self {
            id: instruction.id.get(),
            title: title.to_owned(),
            text: text.to_owned(),
            scope: ScopeOut::of(&instruction.scope),
            visibility: instruction.visibility.label(),
            status: instruction.status.label(),
            origin: instruction.origin.label(),
            trust: trust.label(),
            author_name: instruction.author_name.clone(),
            approved_by: instruction.approved_by.clone(),
            approval: instruction.approval().label(),
            reason: reason.map(str::to_owned),
            revision: instruction.revision,
            updated: instruction.updated.0,
        }
    }

    fn whole(instruction: &Instruction) -> Self {
        let content = &instruction.content;
        Self::of(
            instruction,
            (&content.title, &content.body, content.reason.as_deref()),
            instruction.trust(),
        )
    }
}

/// A text that nobody approved: the document in a field of its own, with the frame.
#[derive(Serialize)]
struct Framed {
    frame: &'static str,
    source: &'static str,
    truncated: bool,
    #[serde(flatten)]
    doc: Doc,
}

impl Framed {
    fn of(unreviewed: &Unreviewed) -> Self {
        let content = &unreviewed.content;
        Self {
            frame: UNREVIEWED_FRAME,
            source: source_label(unreviewed.source),
            truncated: unreviewed.truncated,
            doc: Doc::of(
                &unreviewed.instruction,
                (&content.title, &content.body, content.reason.as_deref()),
                unreviewed.trust,
            ),
        }
    }
}

const fn source_label(source: Source) -> &'static str {
    match source {
        Source::Own => SOURCE_OWN,
        Source::Proposal => SOURCE_PROPOSAL,
    }
}

/// What an agent is handed for a place: approved text, and unreviewed text only if asked for.
#[derive(Serialize)]
pub(super) struct HandoutAnswer {
    /// How many approved documents cover the place.
    total: usize,
    approved: Vec<Doc>,
    /// Whether approved text was left out for the budget or the limit.
    approved_cut: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unreviewed: Vec<Framed>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    unreviewed_cut: bool,
    /// The approved text of the main project, for a sub project that has one (ADR 0269).
    #[serde(skip_serializing_if = "Option::is_none")]
    inherited: Option<InheritedOut>,
    /// `true` if the documents carry titles and ids only: `get_instructions` or
    /// `get_instruction` give their text.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    texts_left_out: bool,
}

/// The approved text that a sub project inherits from its main project.
#[derive(Serialize)]
struct InheritedOut {
    /// The name of the main project.
    from: String,
    /// Its id.
    from_id: u64,
    /// How many approved documents the main project has for all its sub projects.
    total: usize,
    approved: Vec<Doc>,
    /// Whether approved text was left out for the room.
    cut: bool,
}

impl HandoutAnswer {
    /// The same documents with titles and ids but without their text (issue 2361).
    pub(super) fn without_texts(mut self) -> Self {
        let blank = |docs: &mut Vec<Doc>| docs.iter_mut().for_each(|doc| doc.text.clear());
        blank(&mut self.approved);
        self.unreviewed
            .iter_mut()
            .for_each(|framed| framed.doc.text.clear());
        if let Some(inherited) = self.inherited.as_mut() {
            blank(&mut inherited.approved);
        }
        self.texts_left_out = true;
        self
    }

    /// Whether approved text was left out for the budget or the limit.
    pub(super) const fn is_cut(&self) -> bool {
        self.approved_cut
    }
}

/// One row of the list: no text.
#[derive(Serialize)]
struct ListItem {
    id: u64,
    title: String,
    scope: ScopeOut,
    visibility: &'static str,
    status: &'static str,
    origin: &'static str,
    trust: &'static str,
    author_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    approved_by: Option<String>,
    approval: &'static str,
    revision: u64,
    updated: i64,
}

#[derive(Serialize)]
struct ListAnswer {
    total: usize,
    offset: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    instructions: Vec<ListItem>,
}

/// A proposal of the caller for a document.
#[derive(Serialize)]
struct ProposalOut {
    frame: &'static str,
    source: &'static str,
    id: u64,
    revision: u64,
    base_revision: u64,
    title: String,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    author_name: String,
}

impl ProposalOut {
    fn of(proposal: &Proposal) -> Self {
        Self {
            frame: UNREVIEWED_FRAME,
            source: SOURCE_PROPOSAL,
            id: proposal.id.get(),
            revision: proposal.revision,
            base_revision: proposal.base_revision,
            title: proposal.content.title.clone(),
            text: proposal.content.body.clone(),
            reason: proposal.content.reason.clone(),
            author_name: proposal.author_name.clone(),
        }
    }
}

#[derive(Serialize)]
struct OneAnswer {
    #[serde(skip_serializing_if = "Option::is_none")]
    frame: Option<&'static str>,
    #[serde(flatten)]
    instruction: Doc,
    proposals: Vec<ProposalOut>,
}

#[derive(Serialize)]
struct ProposalRef {
    id: u64,
    revision: u64,
}

#[derive(Serialize)]
struct WriteAnswer {
    /// `saved`, or `proposed` if the approved text stayed as it was.
    result: &'static str,
    id: u64,
    /// The revision of the document; pass it as `base_revision` to change it next.
    revision: u64,
    status: &'static str,
    visibility: &'static str,
    trust: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    proposal: Option<ProposalRef>,
    /// Whether something that looks like a secret was masked in your text.
    redacted: bool,
    /// How many proposals of others the change made outdated.
    outdated: u32,
    /// The project the text was stored in: the main project for `applies_to` `sub_projects`.
    project: u64,
}

/// The budget a caller named.
pub(super) fn budget_of(text: Option<&str>) -> Result<Budget, McpError> {
    match text {
        None | Some(BUDGET_MEDIUM) => Ok(Budget::Medium),
        Some(BUDGET_SHORT) => Ok(Budget::Short),
        Some(BUDGET_LONG) => Ok(Budget::Long),
        Some(_) => Err(McpError::ArgumentsInvalid(ARG_BUDGET.to_owned())),
    }
}

impl Tools {
    /// The instructions for a place: approved text, and with `include_unreviewed` the caller's own
    /// unreviewed text.
    ///
    /// # Errors
    /// `AUTH-401`, `MCP-101` for an invalid argument, `MCP-201`, `MCP-202` and `MCP-203` for the
    /// project or the symbol, or the code of a failing port.
    pub fn get_instructions(
        &self,
        principal: &codeskimr_domain::Principal,
        args: &InstructionsArgs,
        client: &str,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let budget = budget_of(args.budget.as_deref())?;
        let (project, place) = self.place_of(args)?;
        let ask = HandoutAsk {
            budget: budget.bytes(),
            limit: usize::try_from(self.apply_limit(args.limit).value).unwrap_or(usize::MAX),
            include_unreviewed: args.include_unreviewed.unwrap_or_default(),
        };
        to_json(&self.handed(project, client, &place, ask)?)
    }

    /// What the agent `client` is handed for `place` of the project.
    fn handed(
        &self,
        project: codeskimr_domain::ProjectId,
        client: &str,
        place: &OwnedPlace,
        ask: HandoutAsk,
    ) -> Result<HandoutAnswer, McpError> {
        let agent = self.instructions().agent_name(client);
        let handed = self
            .instructions()
            .handout(project, &agent, (&place.as_place(), ask))?;
        let inherited = self.inherited_out(&handed.inherited)?;
        Ok(HandoutAnswer {
            total: handed.approved_total,
            approved: handed.approved.iter().map(Doc::whole).collect(),
            approved_cut: handed.approved_cut,
            unreviewed: handed.unreviewed.iter().map(Framed::of).collect(),
            unreviewed_cut: handed.unreviewed_omitted > 0,
            inherited,
            texts_left_out: false,
        })
    }

    /// The inherited text with the name of the main project it comes from; `None` if the project
    /// has no main project or the main project has nothing for all its sub projects.
    fn inherited_out(&self, inherited: &Inherited) -> Result<Option<InheritedOut>, McpError> {
        let Some(from) = inherited.from.filter(|_| inherited.total > 0) else {
            return Ok(None);
        };
        Ok(Some(InheritedOut {
            from: self.projects.project(from)?.name.as_str().to_owned(),
            from_id: from.get(),
            total: inherited.total,
            approved: inherited.approved.iter().map(Doc::whole).collect(),
            cut: inherited.cut,
        }))
    }

    /// The instructions for a symbol that a call of `get_context` found: its own place, the
    /// module it lies in and the folder of its file. `room` is the budget and the number of
    /// approved documents, `own` whether the unreviewed text of the caller comes along.
    pub(super) fn instructions_of_symbol(
        &self,
        found: (&Scope, &SymbolDetail),
        client: &str,
        (room, own): ((Budget, usize), bool),
    ) -> Result<HandoutAnswer, McpError> {
        let (scope, detail) = found;
        let ask = HandoutAsk {
            budget: room.0.bytes(),
            limit: room.1,
            include_unreviewed: own,
        };
        let place = symbol_place(detail, (None, None));
        self.handed(scope.project.id, client, &place, ask)
    }

    /// The instructions the caller may see, without their text.
    ///
    /// # Errors
    /// `AUTH-401`, `MCP-101`, `MCP-201`, or the code of a failing port.
    pub fn list_instructions(
        &self,
        principal: &codeskimr_domain::Principal,
        args: &InstructionListArgs,
        client: &str,
    ) -> Result<Value, McpError> {
        let (project, window) =
            self.paged_project(*principal, (args.project, args.offset, args.limit))?;
        let filter = ListFilter {
            status: optional_label(args.status.as_deref(), ARG_STATUS)?,
            origin: optional_label(args.origin.as_deref(), ARG_ORIGIN)?,
            scope: optional_label(args.scope.as_deref(), ARG_KIND)?,
        };
        let agent = self.instructions().agent_name(client);
        let found = self
            .instructions()
            .list(project.id, Viewer::Agent(&agent), filter)?;
        to_json(&ListAnswer {
            total: found.len(),
            offset: window.offset,
            next_offset: window.next_offset(found.len()),
            instructions: window.take(&found).map(list_item).collect(),
        })
    }

    /// One instruction with the proposals of the caller for it.
    ///
    /// # Errors
    /// `AUTH-401`, `MCP-101`, `MCP-201`, `INS-201` for an id that does not exist or that the caller
    /// may not see (the answer is the same), or the code of a failing port.
    pub fn get_instruction(
        &self,
        principal: &codeskimr_domain::Principal,
        args: &InstructionArgs,
        client: &str,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let project = self.project(args.project)?;
        let agent = self.instructions().agent_name(client);
        let shown = self.instructions().get(
            project.id,
            Viewer::Agent(&agent),
            InstructionId::new(args.id),
        )?;
        let instruction = Doc::whole(&shown.instruction);
        to_json(&OneAnswer {
            frame: (shown.instruction.trust() != Trust::Approved).then_some(UNREVIEWED_FRAME),
            instruction,
            proposals: shown.proposals.iter().map(ProposalOut::of).collect(),
        })
    }

    /// Writes an instruction or a proposal. The server decides what it becomes: an agent never
    /// replaces approved text.
    ///
    /// # Errors
    /// `AUTH-401`, `MCP-101`, `MCP-201`, and the codes of the group `INS`: `INS-401` if the
    /// project does not let agents write, `INS-301` for a conflict, `INS-102`, `INS-103`,
    /// `INS-101`, `INS-201`, `INS-501` and `INS-502`.
    pub fn write_instruction(
        &self,
        principal: &codeskimr_domain::Principal,
        args: &WriteInstructionArgs,
        client: &str,
    ) -> Result<Value, McpError> {
        access::require(principal, WRITE_INSTRUCTION_PERMISSION)?;
        let project = self.project(args.project)?;
        let request = write_request(args)?;
        let writer = Writer::Agent(client.to_owned());
        let (stored_in, written) = match applies_to(args)? {
            AppliesTo::Project => (
                project.id,
                self.instructions().write(project.id, &writer, request)?,
            ),
            AppliesTo::SubProjects => self
                .instructions()
                .write_for_sub_projects(project.id, &writer, request)?,
        };
        to_json(&write_answer(&written, stored_in))
    }
}

/// The answer of a write: what it became and where it was stored.
fn write_answer(written: &Written, stored_in: ProjectId) -> WriteAnswer {
    let (result, instruction, proposal) = match &written.saved {
        Saved::Document(instruction) => (RESULT_SAVED, instruction, None),
        Saved::Proposal {
            instruction,
            proposal,
        } => (
            RESULT_PROPOSED,
            instruction,
            Some(ProposalRef {
                id: proposal.id.get(),
                revision: proposal.revision,
            }),
        ),
    };
    WriteAnswer {
        result,
        id: instruction.id.get(),
        revision: instruction.revision,
        status: instruction.status.label(),
        visibility: instruction.visibility.label(),
        trust: instruction.trust().label(),
        proposal,
        redacted: written.redacted,
        outdated: written.outdated,
        project: stored_in.get(),
    }
}

fn list_item(instruction: &Instruction) -> ListItem {
    ListItem {
        id: instruction.id.get(),
        title: instruction.content.title.clone(),
        scope: ScopeOut::of(&instruction.scope),
        visibility: instruction.visibility.label(),
        status: instruction.status.label(),
        origin: instruction.origin.label(),
        trust: instruction.trust().label(),
        author_name: instruction.author_name.clone(),
        approved_by: instruction.approved_by.clone(),
        approval: instruction.approval().label(),
        revision: instruction.revision,
        updated: instruction.updated.0,
    }
}

/// Whom a written text is for.
enum AppliesTo {
    Project,
    SubProjects,
}

/// What `applies_to` of a call says; the project itself if it is left out.
fn applies_to(args: &WriteInstructionArgs) -> Result<AppliesTo, McpError> {
    match args.applies_to.as_deref() {
        None | Some(APPLIES_TO_PROJECT) => Ok(AppliesTo::Project),
        Some(APPLIES_TO_SUB_PROJECTS) => Ok(AppliesTo::SubProjects),
        Some(_) => Err(McpError::ArgumentsInvalid(ARG_APPLIES_TO.to_owned())),
    }
}

/// The request of a call of `write_instruction`.
fn write_request(args: &WriteInstructionArgs) -> Result<WriteRequest, McpError> {
    let scope = scope_of(
        &args.scope.kind,
        args.scope.name.as_deref().unwrap_or_default(),
    )?;
    let visibility: InstructionVisibility = args
        .visibility
        .parse()
        .map_err(|_| McpError::ArgumentsInvalid(ARG_VISIBILITY.to_owned()))?;
    Ok(WriteRequest {
        id: args.id.map(InstructionId::new),
        content: codeskimr_domain::InstructionContent {
            title: args.title.clone(),
            body: args.body.clone(),
            reason: args.reason.clone(),
        },
        scope: Some(scope),
        visibility,
        base_revision: args.base_revision,
    })
}

/// The place of a call of `get_instructions`, owned.
pub(super) struct OwnedPlace {
    symbol: Option<String>,
    module: Option<String>,
    path: Option<String>,
}

impl OwnedPlace {
    fn as_place(&self) -> Place<'_> {
        Place {
            symbol: self.symbol.as_deref(),
            module: self.module.as_deref(),
            path: self.path.as_deref(),
        }
    }
}

impl Tools {
    /// The project and the place a call of `get_instructions` asks about. A symbol is looked up
    /// in the newest scan: it gives its qualified name, and its file gives the folder.
    fn place_of(
        &self,
        args: &InstructionsArgs,
    ) -> Result<(codeskimr_domain::ProjectId, OwnedPlace), McpError> {
        let Some(text) = &args.symbol else {
            let project = self.project(args.project)?;
            let place = OwnedPlace {
                symbol: None,
                module: args.module.clone(),
                path: args.path.clone(),
            };
            return Ok((project.id, place));
        };
        let scope = self.scope(args.project)?;
        let found = self.find_symbol(&scope, text)?;
        let place = symbol_place(&found, (args.module.clone(), args.path.clone()));
        Ok((scope.project.id, place))
    }
}

/// The place of a symbol: its qualified name, and unless named otherwise the module of that name
/// and the folder of its file.
fn symbol_place(
    found: &SymbolDetail,
    (module, path): (Option<String>, Option<String>),
) -> OwnedPlace {
    let name = found.symbol.qualified_name.as_str().to_owned();
    OwnedPlace {
        module: module.or_else(|| Some(name.clone())),
        path: path.or_else(|| Some(found.path.as_str().to_owned())),
        symbol: Some(name),
    }
}
