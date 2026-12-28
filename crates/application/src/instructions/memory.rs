//! A store of instructions in memory, for the tests of this crate and of the crates that use it
//! (`test-doubles`). It keeps the rules of the real store: the revision check, the limits, the
//! replacement of a proposal of the same author and the outdated proposals. It keeps the
//! documents of every project apart.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AgentWrite, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionStatus, InstructionVisibility, NewInstruction, Placement, Project, ProjectId,
    ProjectName, ProjectSource, Proposal, ProposalId, RelativePath,
};

use crate::error::CodedError;
use crate::ports::{
    Changed, DecidedInstruction, Decision, DecisionResult, InstructionCreation,
    InstructionSettings, InstructionStore, ProposalPut, Replacement, StoreLimits, TextRedactor,
};
use crate::ports::{GroupList, ProjectGroup, ProjectGroups, SubFolders, SubProjectRequest};

#[derive(Default)]
struct State {
    documents: Vec<Instruction>,
    proposals: Vec<Proposal>,
    decisions: Vec<(ProjectId, DecidedInstruction)>,
    settings: HashMap<ProjectId, AgentWrite>,
    last_id: u64,
    last_proposal: u64,
}

/// The store and the setting in memory.
#[derive(Default)]
pub struct MemoryInstructions {
    state: Mutex<State>,
}

/// Every text of a document or a proposal as one string.
fn text_of(content: &InstructionContent, author: &str) -> String {
    [
        content.title.as_str(),
        content.body.as_str(),
        content.reason.as_deref().unwrap_or_default(),
        author,
    ]
    .concat()
}

fn failure(code: ErrorCode) -> CodedError {
    CodedError::new(code)
}

impl MemoryInstructions {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Every stored text, documents and proposals, as one string: for the tests that look for a
    /// text that must be nowhere.
    #[must_use]
    pub fn everything_stored(&self) -> String {
        let state = self.state();
        let documents = state
            .documents
            .iter()
            .map(|found| text_of(&found.content, &found.author_name));
        let proposals = state
            .proposals
            .iter()
            .map(|found| text_of(&found.content, &found.author_name));
        documents.chain(proposals).collect()
    }
}

impl State {
    /// A document that is itself a proposal becomes approved.
    fn approve_document(&mut self, decision: &Decision) -> Result<Changed, CodedError> {
        let found = self.document(decision.id)?;
        check_document(found, decision)?;
        let title = found.content.title.clone();
        found.status = InstructionStatus::Approved;
        found.approved_by.clone_from(&decision.approved_by);
        found.approval_recorded = true;
        found.updated = decision.now;
        found.revision += 1;
        let instruction = found.clone();
        self.note(decision, title, DecisionResult::Approved);
        Ok(Changed {
            instruction,
            outdated: 0,
        })
    }

    /// A proposal for a document that has approved text: its text replaces the approved one.
    fn approve_proposal(
        &mut self,
        decision: &Decision,
        proposal: ProposalId,
    ) -> Result<Changed, CodedError> {
        self.document(decision.id)?;
        let chosen = decided(self, decision, proposal)?;
        self.note(
            decision,
            chosen.content.title.clone(),
            DecisionResult::Approved,
        );
        let found = self.document(decision.id)?;
        found.content = chosen.content;
        found.visibility = InstructionVisibility::Project;
        found.status = InstructionStatus::Approved;
        found.origin = InstructionOrigin::Agent;
        found.author_name = chosen.author_name;
        found.approved_by.clone_from(&decision.approved_by);
        found.approval_recorded = true;
        found.updated = decision.now;
        found.revision += 1;
        let instruction = found.clone();
        let outdated = self.outdate(decision.id, 1);
        Ok(Changed {
            instruction,
            outdated,
        })
    }

    /// Notes a decision of a person; the real store keeps the newest ones only.
    fn note(&mut self, decision: &Decision, title: String, result: DecisionResult) {
        self.decisions.push((
            decision.project,
            DecidedInstruction {
                title,
                result,
                at: decision.now,
            },
        ));
    }

    fn document(&mut self, id: InstructionId) -> Result<&mut Instruction, CodedError> {
        self.documents
            .iter_mut()
            .find(|found| found.id == id)
            .ok_or_else(|| failure(ErrorCode::InstructionNotFound))
    }

    fn position(&self, id: InstructionId) -> Result<usize, CodedError> {
        self.documents
            .iter()
            .position(|found| found.id == id)
            .ok_or_else(|| failure(ErrorCode::InstructionNotFound))
    }

    fn agent_documents_full(&self, new: &NewInstruction, limits: &StoreLimits) -> bool {
        if new.origin != InstructionOrigin::Agent {
            return false;
        }
        let by_agents = |found: &&Instruction| found.origin == InstructionOrigin::Agent;
        let all = self.documents.iter().filter(by_agents).count();
        let own = self
            .documents
            .iter()
            .filter(by_agents)
            .filter(|found| found.author_name == new.author_name)
            .count();
        all >= limits.agent_documents as usize || own >= limits.agent_documents_per_author as usize
    }

    fn proposed_by(&self, author: Option<&str>) -> usize {
        let named = |name: &str| author.is_none_or(|author| author == name);
        self.documents
            .iter()
            .filter(|found| {
                found.status == InstructionStatus::Proposed && named(&found.author_name)
            })
            .count()
            + self
                .proposals
                .iter()
                .filter(|found| named(&found.author_name))
                .count()
    }

    fn room_for_proposal(&self, limits: &StoreLimits, author: &str) -> Result<(), CodedError> {
        let full = self.proposed_by(None) >= limits.proposals_per_project as usize
            || self.proposed_by(Some(author)) >= limits.proposals_per_author as usize;
        if full {
            Err(failure(ErrorCode::InstructionTooMany))
        } else {
            Ok(())
        }
    }

    fn outdate(&mut self, id: InstructionId, keep: usize) -> u32 {
        let before = self.proposals.len();
        self.proposals.retain(|found| found.instruction != id);
        u32::try_from(before - self.proposals.len())
            .unwrap_or(u32::MAX)
            .saturating_sub(u32::try_from(keep).unwrap_or(u32::MAX))
    }
}

impl InstructionStore for MemoryInstructions {
    fn create_instruction(
        &self,
        creation: &InstructionCreation,
    ) -> Result<Instruction, CodedError> {
        let mut state = self.state();
        let new = &creation.new;
        if state.documents.len() >= creation.limits.documents as usize
            || state.agent_documents_full(new, &creation.limits)
        {
            return Err(failure(ErrorCode::InstructionTooMany));
        }
        if new.status == InstructionStatus::Proposed {
            state.room_for_proposal(&creation.limits, &new.author_name)?;
        }
        state.last_id += 1;
        let found = Instruction {
            id: InstructionId::new(state.last_id),
            project: new.project,
            content: new.content.clone(),
            scope: new.scope.clone(),
            visibility: new.visibility,
            status: new.status,
            origin: new.origin,
            author_name: new.author_name.clone(),
            source_path: new.source_path.clone(),
            source_hash: new.source_hash.clone(),
            approved_by: new.approved_by.clone(),
            approval_recorded: true,
            created: creation.now,
            updated: creation.now,
            revision: 1,
        };
        state.documents.push(found.clone());
        Ok(found)
    }

    fn replace_instruction(&self, replacement: &Replacement) -> Result<Changed, CodedError> {
        let mut state = self.state();
        let found = state.document(replacement.id)?;
        if found.revision != replacement.base_revision {
            return Err(failure(ErrorCode::InstructionConflict));
        }
        found.content = replacement.content.clone();
        found.visibility = replacement.visibility;
        found.status = replacement.status;
        found.origin = replacement.origin;
        found.author_name.clone_from(&replacement.author_name);
        found.approved_by.clone_from(&replacement.approved_by);
        found.approval_recorded = true;
        found.updated = replacement.now;
        found.revision += 1;
        if let Some(scope) = &replacement.scope {
            found.scope = scope.clone();
        }
        let instruction = found.clone();
        let outdated = state.outdate(replacement.id, 0);
        Ok(Changed {
            instruction,
            outdated,
        })
    }

    fn put_proposal(&self, put: &ProposalPut) -> Result<Proposal, CodedError> {
        let mut state = self.state();
        let new = &put.new;
        if state.document(new.instruction)?.revision != new.base_revision {
            return Err(failure(ErrorCode::InstructionConflict));
        }
        let older = state.proposals.iter_mut().find(|found| {
            found.instruction == new.instruction && found.author_name == new.author_name
        });
        if let Some(found) = older {
            found.content = new.content.clone();
            found.base_revision = new.base_revision;
            found.revision += 1;
            return Ok(found.clone());
        }
        state.room_for_proposal(&put.limits, &new.author_name)?;
        state.last_proposal += 1;
        let found = Proposal {
            id: ProposalId::new(state.last_proposal),
            instruction: new.instruction,
            content: new.content.clone(),
            author_name: new.author_name.clone(),
            created: put.now,
            revision: 1,
            base_revision: new.base_revision,
        };
        state.proposals.push(found.clone());
        Ok(found)
    }

    fn approve(&self, decision: &Decision) -> Result<Changed, CodedError> {
        let mut state = self.state();
        match decision.proposal {
            Some(proposal) => state.approve_proposal(decision, proposal),
            None => state.approve_document(decision),
        }
    }

    fn reject(&self, decision: &Decision) -> Result<(), CodedError> {
        let mut state = self.state();
        let at = state.position(decision.id)?;
        if let Some(proposal) = decision.proposal {
            let chosen = decided(&state, decision, proposal)?;
            state.proposals.retain(|found| found.id != chosen.id);
            state.note(decision, chosen.content.title, DecisionResult::Rejected);
        } else {
            let found = state.document(decision.id)?;
            check_document(found, decision)?;
            let title = found.content.title.clone();
            state.documents.remove(at);
            state.note(decision, title, DecisionResult::Rejected);
        }
        Ok(())
    }

    fn list_decisions(&self, project: ProjectId) -> Result<Vec<DecidedInstruction>, CodedError> {
        let state = self.state();
        Ok(state
            .decisions
            .iter()
            .rev()
            .filter(|(of, _)| *of == project)
            .map(|(_, decided)| decided.clone())
            .collect())
    }

    fn delete_instruction(&self, _project: ProjectId, id: InstructionId) -> Result<(), CodedError> {
        let mut state = self.state();
        let at = state.position(id)?;
        state.documents.remove(at);
        state.outdate(id, 0);
        Ok(())
    }

    fn list_instructions(&self, project: ProjectId) -> Result<Vec<Instruction>, CodedError> {
        let state = self.state();
        let of_project = state
            .documents
            .iter()
            .filter(|found| found.project == project);
        Ok(of_project.cloned().collect())
    }

    fn list_proposals(&self, project: ProjectId) -> Result<Vec<Proposal>, CodedError> {
        let state = self.state();
        let in_project = |found: &&Proposal| {
            state
                .documents
                .iter()
                .any(|document| document.id == found.instruction && document.project == project)
        };
        Ok(state.proposals.iter().filter(in_project).cloned().collect())
    }
}

/// A proposed document that the decision names, with the revision the person saw.
fn check_document(found: &Instruction, decision: &Decision) -> Result<(), CodedError> {
    if found.status != InstructionStatus::Proposed {
        return Err(failure(ErrorCode::InstructionNotFound));
    }
    if found.revision != decision.revision {
        return Err(failure(ErrorCode::InstructionConflict));
    }
    Ok(())
}

/// The proposal that the decision names, with the revision the person saw.
fn decided(state: &State, decision: &Decision, id: ProposalId) -> Result<Proposal, CodedError> {
    let found = state
        .proposals
        .iter()
        .find(|found| found.id == id && found.instruction == decision.id)
        .ok_or_else(|| failure(ErrorCode::InstructionNotFound))?;
    if found.revision != decision.revision {
        return Err(failure(ErrorCode::InstructionConflict));
    }
    Ok(found.clone())
}

impl InstructionSettings for MemoryInstructions {
    fn agent_write(&self, project: ProjectId) -> Result<AgentWrite, CodedError> {
        Ok(self
            .state()
            .settings
            .get(&project)
            .copied()
            .unwrap_or(AgentWrite::Off))
    }

    fn set_agent_write(&self, project: ProjectId, value: AgentWrite) -> Result<(), CodedError> {
        self.state().settings.insert(project, value);
        Ok(())
    }
}

/// A redaction that changes nothing, for the tests that do not look at it.
pub struct NoRedaction;

impl TextRedactor for NoRedaction {
    fn redact(&self, text: &str) -> String {
        text.to_owned()
    }
}

/// The placements of one sub project below one main project, for the tests of the inheritance
/// (ADR 0269); every other project has no main project, and nothing can be created.
pub struct PlacedGroups {
    /// The sub project.
    pub sub: ProjectId,
    /// Its main project.
    pub main: ProjectId,
}

impl PlacedGroups {
    /// The folder of the sub project, if it can be built.
    fn folder() -> Option<RelativePath> {
        RelativePath::new(PLACED_FOLDER).ok()
    }

    /// The one sub project with its folder.
    fn placed(&self) -> SubFolders {
        Self::folder()
            .map(|path| vec![(self.sub, path)])
            .unwrap_or_default()
    }
}

impl ProjectGroups for PlacedGroups {
    fn placement(&self, id: ProjectId) -> Result<Option<Placement>, CodedError> {
        let placed = Self::folder().filter(|_| id == self.sub);
        Ok(placed.map(|path| Placement {
            parent: Some(self.main),
            path,
        }))
    }

    fn sub_projects(&self, main: ProjectId) -> Result<SubFolders, CodedError> {
        Ok(if main == self.main {
            self.placed()
        } else {
            Vec::new()
        })
    }

    fn clone_paths(&self, _: &ProjectSource) -> Result<Vec<RelativePath>, CodedError> {
        Ok(self.placed().into_iter().map(|(_, path)| path).collect())
    }

    fn groups(&self) -> Result<GroupList, CodedError> {
        Ok(vec![(self.main, self.placed())])
    }

    fn add_group(
        &self,
        _: ProjectName,
        _: ProjectSource,
        _: &[SubProjectRequest],
    ) -> Result<ProjectGroup, CodedError> {
        Err(failure(ErrorCode::ProjectNotFound))
    }

    fn add_sub_projects(
        &self,
        _: ProjectId,
        _: &[SubProjectRequest],
    ) -> Result<Vec<Project>, CodedError> {
        Err(failure(ErrorCode::ProjectNotFound))
    }
}

/// The folder of the placed sub project below its main project.
const PLACED_FOLDER: &str = "backend";
