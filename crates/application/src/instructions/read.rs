//! Reading instructions (ADR 0153): the lists for people, and what an agent is handed.
//!
//! An agent is handed approved text by default. Unreviewed text, the `own` text and proposals of
//! the caller, comes only when it asks for it, each document in a field of its own with its
//! trust and its source, and never beyond a fixed number of bytes in all.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Instruction, InstructionContent, InstructionId, InstructionOrigin, InstructionStatus,
    InstructionVisibility, Place, ProjectId, Proposal, ScopeKind, Trust,
};

use super::{InstructionService, Viewer, is_public};
use crate::consts::{INHERITED_SHARE, SCOPE_RANK_FOLDER, SCOPE_RANK_PROJECT};
use crate::error::CodedError;

/// What the list narrows to; a field that is `None` does not narrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListFilter {
    /// Only documents with this status.
    pub status: Option<InstructionStatus>,
    /// Only documents with this origin.
    pub origin: Option<InstructionOrigin>,
    /// Only documents about this kind of place.
    pub scope: Option<ScopeKind>,
}

/// A document and the open proposals the viewer may see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The document.
    pub instruction: Instruction,
    /// Its open proposals.
    pub proposals: Vec<Proposal>,
}

/// What an agent asks to be handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandoutAsk {
    /// Most bytes of approved text.
    pub budget: usize,
    /// Most documents of approved text.
    pub limit: usize,
    /// Whether to add the unreviewed text of the caller.
    pub include_unreviewed: bool,
}

/// Where unreviewed text comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A document that the caller wrote as `own`.
    Own,
    /// A proposal of the caller, for a new document or for an existing one.
    Proposal,
}

/// A text that nobody approved, cut to the room that is left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreviewed {
    /// The document the text belongs to.
    pub instruction: Instruction,
    /// The texts, the body cut at a character boundary.
    pub content: InstructionContent,
    /// How far it can be trusted.
    pub trust: Trust,
    /// Where it comes from.
    pub source: Source,
    /// Whether the body was cut.
    pub truncated: bool,
}

/// What an agent is handed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Handed {
    /// Approved text for this place, the most specific first.
    pub approved: Vec<Instruction>,
    /// How many approved documents cover the place.
    pub approved_total: usize,
    /// Whether approved text was left out for the budget or the limit.
    pub approved_cut: bool,
    /// Unreviewed text, only if asked for.
    pub unreviewed: Vec<Unreviewed>,
    /// How many unreviewed texts did not fit the room.
    pub unreviewed_omitted: usize,
    /// What the project inherits from its main project, if it has one (ADR 0269).
    pub inherited: Inherited,
}

/// Approved text of a main project that a sub project is handed along with its own.
///
/// Only the documents for the whole project (scope `project`) are inherited: a main project has
/// no symbols, modules or scan of its own, and its folders are not those of a sub project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inherited {
    /// The main project the text comes from; `None` if the project has no main project.
    pub from: Option<ProjectId>,
    /// The approved documents, as far as the room reaches.
    pub approved: Vec<Instruction>,
    /// How many approved documents the main project has for all its sub projects.
    pub total: usize,
    /// Whether approved text was left out for the room.
    pub cut: bool,
}

/// What a person sees for a place of the project (the explorer panel, ADR 0153 package 5).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForPlace {
    /// Approved text for all agents that covers the place, and the own text of the person, the
    /// most specific scope first.
    pub documents: Vec<Instruction>,
    /// How many proposals wait that would cover the place: new documents that are proposals, and
    /// open proposals for a covering document. They are only counted, never shown as cards.
    pub proposals: usize,
}

/// How specific a scope is: the lower the number, the closer to the place.
const fn rank(kind: ScopeKind) -> u8 {
    match kind {
        ScopeKind::Symbol => 0,
        ScopeKind::Module => 1,
        ScopeKind::Folder => SCOPE_RANK_FOLDER,
        ScopeKind::Project => SCOPE_RANK_PROJECT,
    }
}

impl InstructionService {
    /// The name under which an agent is known: what its client claims, cut and redacted.
    #[must_use]
    pub fn agent_name(&self, claimed: &str) -> String {
        self.author(&super::Writer::Agent(claimed.to_owned()))
    }

    /// The document if the viewer may see it.
    ///
    /// # Errors
    /// `INS-201` if there is no such document, or the viewer may not see it: the answer is the
    /// same, so running through ids reads nothing (ADR 0044).
    pub fn visible(
        &self,
        project: ProjectId,
        viewer: Viewer<'_>,
        id: InstructionId,
    ) -> Result<Instruction, CodedError> {
        self.store
            .list_instructions(project)?
            .into_iter()
            .find(|found| found.id == id && viewer.sees(found))
            .ok_or_else(|| CodedError::new(ErrorCode::InstructionNotFound))
    }

    /// The documents the viewer may see that match the filter, oldest first.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn list(
        &self,
        project: ProjectId,
        viewer: Viewer<'_>,
        filter: ListFilter,
    ) -> Result<Vec<Instruction>, CodedError> {
        Ok(self
            .store
            .list_instructions(project)?
            .into_iter()
            .filter(|found| viewer.sees(found))
            .filter(|found| filter.status.is_none_or(|status| found.status == status))
            .filter(|found| filter.origin.is_none_or(|origin| found.origin == origin))
            .filter(|found| filter.scope.is_none_or(|kind| found.scope.kind == kind))
            .collect())
    }

    /// One document with the open proposals the viewer may see.
    ///
    /// # Errors
    /// `INS-201` as [`InstructionService::visible`].
    pub fn get(
        &self,
        project: ProjectId,
        viewer: Viewer<'_>,
        id: InstructionId,
    ) -> Result<Shown, CodedError> {
        let instruction = self.visible(project, viewer, id)?;
        let proposals = self
            .store
            .list_proposals(project)?
            .into_iter()
            .filter(|found| found.instruction == id && viewer.sees_proposal(found))
            .collect();
        Ok(Shown {
            instruction,
            proposals,
        })
    }

    /// What a person sees for `place`: the approved text that covers it and the own text of the
    /// person (an `own` text of an agent is not shown), the most specific scope first; proposals
    /// are only counted.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn for_place(&self, project: ProjectId, place: &Place<'_>) -> Result<ForPlace, CodedError> {
        let covering: Vec<Instruction> = self
            .store
            .list_instructions(project)?
            .into_iter()
            .filter(|found| found.scope.covers(place))
            .collect();
        let proposals = self.store.list_proposals(project)?;
        let waiting = covering
            .iter()
            .map(|found| {
                usize::from(found.status == InstructionStatus::Proposed)
                    + proposals
                        .iter()
                        .filter(|proposal| proposal.instruction == found.id)
                        .count()
            })
            .sum();
        let mut documents: Vec<Instruction> = covering
            .into_iter()
            .filter(|found| {
                found.status == InstructionStatus::Approved
                    && (found.visibility == InstructionVisibility::Project
                        || found.origin == InstructionOrigin::Person)
            })
            .collect();
        documents.sort_by_key(|found| (rank(found.scope.kind), found.id));
        Ok(ForPlace {
            documents,
            proposals: waiting,
        })
    }

    /// What `agent` is handed for `place`: approved text, and with `include_unreviewed` its own
    /// unreviewed text.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn handout(
        &self,
        project: ProjectId,
        agent: &str,
        (place, ask): (&Place<'_>, HandoutAsk),
    ) -> Result<Handed, CodedError> {
        let viewer = Viewer::Agent(agent);
        let (inherited, ask) = self.inherit(project, ask)?;
        let mut covering: Vec<Instruction> = self
            .store
            .list_instructions(project)?
            .into_iter()
            .filter(|found| viewer.sees(found) && found.scope.covers(place))
            .collect();
        covering.sort_by_key(|found| (rank(found.scope.kind), found.id));
        let mut handed = approved_part(&covering, &ask);
        handed.inherited = inherited;
        if ask.include_unreviewed {
            let proposals = self.store.list_proposals(project)?;
            let found = unreviewed_part(&covering, &proposals, viewer);
            (handed.unreviewed, handed.unreviewed_omitted) =
                fit_room(found, self.limits.unreviewed);
        }
        Ok(handed)
    }
}

/// Whether a document of a main project is handed to its sub projects: approved text for all
/// agents and the whole project that a person wrote or approved. Text that an agent stored as
/// approved under `direct` before the project had sub projects is not (ADR 0269).
pub(super) fn inheritable(found: &Instruction) -> bool {
    is_public(found) && found.scope.kind == ScopeKind::Project && found.approved_by_person()
}

/// The room of the inherited text: a third of the budget and of the documents, but at least one
/// document if the limit allows two, and never all of them, so the own text keeps one.
fn share_of(ask: &HandoutAsk) -> HandoutAsk {
    HandoutAsk {
        budget: ask.budget / INHERITED_SHARE,
        limit: (ask.limit / INHERITED_SHARE)
            .max(1)
            .min(ask.limit.saturating_sub(1)),
        include_unreviewed: false,
    }
}

impl InstructionService {
    /// Whether `project` is a main project: it has at least one sub project.
    ///
    /// # Errors
    /// A coded failure of the groups.
    pub fn has_sub_projects(&self, project: ProjectId) -> Result<bool, CodedError> {
        match &self.groups {
            Some(groups) => Ok(!groups.sub_projects(project)?.is_empty()),
            None => Ok(false),
        }
    }

    /// The main project of `project`, found only through its placement.
    pub(super) fn main_project_of(
        &self,
        project: ProjectId,
    ) -> Result<Option<ProjectId>, CodedError> {
        match &self.groups {
            Some(groups) => Ok(groups.placement(project)?.and_then(|found| found.parent)),
            None => Ok(None),
        }
    }

    /// What a sub project inherits, as a person sees it: the main project and all its texts for
    /// all sub projects (see [`inheritable`]), the oldest first; `None` without a main project.
    ///
    /// # Errors
    /// A coded failure of the groups or the store.
    pub fn inherited_for_person(
        &self,
        project: ProjectId,
    ) -> Result<Option<(ProjectId, Vec<Instruction>)>, CodedError> {
        let Some(main) = self.main_project_of(project)? else {
            return Ok(None);
        };
        let texts = self
            .store
            .list_instructions(main)?
            .into_iter()
            .filter(inheritable)
            .collect();
        Ok(Some((main, texts)))
    }

    /// The approved text of the main project of `project` for all its sub projects, within a
    /// share of `ask`, and the ask that is left for the text of the project itself.
    ///
    /// The main project is found only through the placement of the project, never by a name
    /// (ADR 0256 point 7); a project without a main project, or a service without the groups,
    /// inherits nothing. Only approved text for all agents is inherited, never an own text or a
    /// proposal of the main project (ADR 0269).
    fn inherit(
        &self,
        project: ProjectId,
        ask: HandoutAsk,
    ) -> Result<(Inherited, HandoutAsk), CodedError> {
        let parent = self.main_project_of(project)?;
        let Some(parent) = parent else {
            return Ok((Inherited::default(), ask));
        };
        let covering: Vec<Instruction> = self
            .store
            .list_instructions(parent)?
            .into_iter()
            .filter(inheritable)
            .collect();
        let share = share_of(&ask);
        let mut handed = approved_part(&covering, &share);
        let used: usize = handed
            .approved
            .iter()
            .map(|found| found.content.body.len())
            .sum();
        let left = HandoutAsk {
            budget: ask.budget.saturating_sub(used),
            limit: ask.limit.saturating_sub(handed.approved.len()),
            ..ask
        };
        let inherited = Inherited {
            from: Some(parent),
            total: handed.approved_total,
            cut: handed.approved_cut,
            approved: std::mem::take(&mut handed.approved),
        };
        Ok((inherited, left))
    }
}

/// The approved documents of the project, as far as the budget and the limit reach.
fn approved_part(covering: &[Instruction], ask: &HandoutAsk) -> Handed {
    let approved: Vec<&Instruction> = covering
        .iter()
        .filter(|found| found.trust() == Trust::Approved)
        .collect();
    let mut used = 0;
    let mut kept = Vec::new();
    for found in &approved {
        used += found.content.body.len();
        if kept.len() >= ask.limit || used > ask.budget {
            break;
        }
        kept.push((*found).clone());
    }
    Handed {
        approved_cut: kept.len() < approved.len(),
        approved_total: approved.len(),
        approved: kept,
        ..Handed::default()
    }
}

/// The own text and the proposals of the viewer that cover the place.
fn unreviewed_part(
    covering: &[Instruction],
    proposals: &[Proposal],
    viewer: Viewer<'_>,
) -> Vec<Unreviewed> {
    let mut found = Vec::new();
    for document in covering {
        let source = match (document.trust(), document.visibility) {
            (Trust::Approved, _) => None,
            (Trust::UnreviewedOwn, _) => Some(Source::Own),
            (Trust::UnreviewedProposal, _) => Some(Source::Proposal),
        };
        if let Some(source) = source {
            found.push(whole(document, document.content.clone(), source));
        }
        found.extend(
            proposals
                .iter()
                .filter(|proposal| {
                    proposal.instruction == document.id && viewer.sees_proposal(proposal)
                })
                .map(|proposal| whole(document, proposal.content.clone(), Source::Proposal)),
        );
    }
    found
}

fn whole(document: &Instruction, content: InstructionContent, source: Source) -> Unreviewed {
    let trust = match source {
        Source::Own => Trust::UnreviewedOwn,
        Source::Proposal => Trust::UnreviewedProposal,
    };
    Unreviewed {
        instruction: document.clone(),
        content,
        trust,
        source,
        truncated: false,
    }
}

/// The unreviewed texts that fit `room` bytes in all; the last one is cut at a character
/// boundary, the rest is counted as omitted.
fn fit_room(found: Vec<Unreviewed>, room: usize) -> (Vec<Unreviewed>, usize) {
    let mut left = room;
    let mut kept = Vec::new();
    let total = found.len();
    for mut item in found {
        if left == 0 {
            break;
        }
        let body = &item.content.body;
        let end = (0..=left.min(body.len()))
            .rev()
            .find(|at| body.is_char_boundary(*at))
            .unwrap_or_default();
        item.truncated = end < body.len();
        item.content.body.truncate(end);
        left -= end;
        kept.push(item);
    }
    let omitted = total - kept.len();
    (kept, omitted)
}
