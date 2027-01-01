//! The commands of the reviews (ADR 0291): `review.create`, `review.list`, `review.get`,
//! `review.set_state` and `review.delete`. A review is what a person has looked at in a change;
//! reading needs the right to read, changing it the right to annotate. The author of a review is
//! kept but never part of an answer.

use std::sync::Arc;

use codeskimr_application::compare::{CompareInput, ListWindow, ScanComparer, ScanDiffs};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AnnotationStore, Clock, CodeIndex, ContentDigest, FileHashes, NewReview, ProjectRepository,
    ReviewObjections, ReviewStore, ScanEntry, SourceAtCommit, SourceRoots, SymbolStates,
    UsageIndex, WorkStore,
};
use codeskimr_application::registry::Registry;
use codeskimr_application::review::environment::{
    EnvironmentReads, changed_environments, environment_of,
};
use codeskimr_application::review::levels_cache::LevelsCache;
use codeskimr_application::review::objection::{ObjectionView, set_state_clearing, views};
use codeskimr_application::review::start::{collect, file_items};
use codeskimr_application::review::{ReviewReads, ReviewView, Tick, view};
use codeskimr_application::work_copy::CopyLimits;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AnnotationTarget, Author, ContentHash, ItemState, ItemTarget, Permission, ProjectId,
    QualifiedName, RelativePath, Review, ReviewId, ReviewItem, ReviewName, ReviewNote, SnapshotId,
    SymbolKind, WorkId,
};
use serde::{Deserialize, Serialize};

use crate::project_command::project_command;
use crate::work_changes::newest_state;
use crate::work_diffs::{WorkHistoryDiffs, history_of};

use crate::consts::{
    REVIEW_CREATE, REVIEW_CREATE_DESCRIPTION, REVIEW_CREATE_TITLE, REVIEW_DELETE,
    REVIEW_DELETE_DESCRIPTION, REVIEW_DELETE_TITLE, REVIEW_GET, REVIEW_GET_DESCRIPTION,
    REVIEW_GET_TITLE, REVIEW_ITEM_FILE, REVIEW_ITEM_SYMBOL, REVIEW_LIST, REVIEW_LIST_DESCRIPTION,
    REVIEW_LIST_TITLE, REVIEW_SET_STATE, REVIEW_SET_STATE_DESCRIPTION, REVIEW_SET_STATE_TITLE,
};

/// The ports of the commands of the reviews.
pub struct ReviewPorts {
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// The newest snapshot of a project.
    pub index: Arc<dyn CodeIndex>,
    /// The reviews.
    pub store: Arc<dyn ReviewStore>,
    /// The annotations, for the critical marks that the levels depend on.
    pub annotations: Arc<dyn AnnotationStore>,
    /// The symbols of a snapshot.
    pub states: Arc<dyn SymbolStates>,
    /// The files of a snapshot.
    pub files: Arc<dyn FileHashes>,
    /// The hashing of the baselines.
    pub digest: Arc<dyn ContentDigest>,
    /// The comparison a review starts from.
    pub comparer: Arc<dyn ScanDiffs>,
    /// The same comparison, for a review that follows a work (its states are chosen from).
    pub scans: Arc<ScanComparer>,
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// Who makes the changes (the person at this computer).
    pub author: Author,
    /// Where the code of a project is on this machine.
    pub roots: Arc<dyn SourceRoots>,
    /// The lines of a file of a clone at a commit.
    pub at_commit: Arc<dyn SourceAtCommit>,
    /// The first page of the comparison a review is made from: its size and the usages read per
    /// symbol (`compare.max_symbols`, `compare.max_usages`).
    pub window: ListWindow,
    /// The levels `review.levels` read last, one set per review.
    pub levels: LevelsCache,
    /// The objections to the items (ADR 0315).
    pub objections: Arc<dyn ReviewObjections>,
    /// The limits of the text to copy for an agent (`work.copy_*`).
    pub copy: CopyLimits,
    /// The works, for a review that follows one (ADR 0315).
    pub works: Arc<dyn WorkStore>,
    /// The references of a snapshot, for "environment changed" (ADR 0315).
    pub usages: Arc<dyn UsageIndex>,
    /// How many steps of callees count for "environment changed" (`work.env_depth`).
    pub env_depth: u32,
}

impl ReviewPorts {
    pub(crate) fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let project = ProjectId::new(id);
        self.projects.project(project)?;
        Ok(project)
    }

    pub(crate) fn newest(&self, project: ProjectId) -> Result<SnapshotId, CodedError> {
        self.index
            .latest_snapshot(project)?
            .map(|snapshot| snapshot.id)
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))
    }

    pub(crate) fn reads(&self) -> ReviewReads<'_> {
        ReviewReads {
            states: self.states.as_ref(),
            digest: self.digest.as_ref(),
            files: self.files.as_ref(),
        }
    }

    /// What the hash over the callees of an item is read from.
    pub(crate) fn environment_reads(&self) -> EnvironmentReads<'_> {
        EnvironmentReads {
            code: self.index.as_ref(),
            usages: self.usages.as_ref(),
            states: self.states.as_ref(),
            digest: self.digest.as_ref(),
            depth: self.env_depth,
        }
    }

    /// What objecting and ticking read and write: the reads, the reviews, the objections.
    pub(crate) fn object_ports(
        &self,
    ) -> (ReviewReads<'_>, &dyn ReviewStore, &dyn ReviewObjections) {
        (self.reads(), self.store.as_ref(), self.objections.as_ref())
    }

    /// The work that a review follows (ADR 0315), `None` for any other review.
    pub(crate) fn followed_work(
        &self,
        project: ProjectId,
        review: ReviewId,
    ) -> Result<Option<WorkId>, CodedError> {
        let found = self
            .store
            .reviews(project)?
            .into_iter()
            .find(|one| one.id == review)
            .ok_or_else(|| CodedError::new(ErrorCode::ReviewNotFound))?;
        Ok(followed_by(&found))
    }

    /// The snapshot the items of a review are compared with: the newest state of the work for a
    /// review that follows a work (ADR 0315), the newest snapshot of the project otherwise.
    pub(crate) fn snapshot_for(
        &self,
        project: ProjectId,
        review: ReviewId,
    ) -> Result<SnapshotId, CodedError> {
        match self.followed_work(project, review)? {
            Some(work) => {
                let kept = self.works.work(project, work)?;
                let scans = self.works.work_scans(project, work)?;
                newest_state(&scans, kept.fork_commit.as_ref())
                    .ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))
            }
            None => self.newest(project),
        }
    }

    /// The scans a review is made from: the states of its work for a review that follows a work,
    /// the history of the project otherwise.
    pub(crate) fn scans_of(
        &self,
        project: ProjectId,
        followed: Option<WorkId>,
    ) -> Result<Vec<ScanEntry>, CodedError> {
        match followed {
            Some(work) => self.works.work_scans(project, work),
            None => self.index.scan_history(project),
        }
    }

    /// The states of the work that a review follows, empty for any other review.
    pub(crate) fn work_states_of(
        &self,
        project: ProjectId,
        review: ReviewId,
    ) -> Result<Vec<ScanEntry>, CodedError> {
        let scans = self
            .followed_work(project, review)?
            .map(|work| self.works.work_scans(project, work))
            .transpose()?;
        Ok(scans.unwrap_or_default())
    }

    /// The comparison a review is made from: one over the states of its work for a review that
    /// follows a work, the comparison of the project otherwise.
    pub(crate) fn diffs_for(
        &self,
        project: ProjectId,
        followed: Option<WorkId>,
    ) -> Result<Arc<dyn ScanDiffs>, CodedError> {
        let Some(work) = followed else {
            return Ok(self.comparer.clone());
        };
        let kept = self.works.work(project, work)?;
        let history = history_of(
            self.works.work_scans(project, work)?,
            kept.fork_commit.as_ref(),
        );
        Ok(Arc::new(WorkHistoryDiffs {
            comparer: self.scans.clone(),
            works: self.works.clone(),
            project,
            work,
            history,
        }))
    }

    /// The objections of a review with whether each item changed since.
    pub(crate) fn objection_views(
        &self,
        project: ProjectId,
        review: ReviewId,
    ) -> Result<Vec<ObjectionView>, CodedError> {
        views(
            self.reads(),
            self.objections.as_ref(),
            (project, review),
            self.snapshot_for(project, review)?,
        )
    }

    pub(crate) fn viewed(
        &self,
        project: ProjectId,
        id: ReviewId,
    ) -> Result<ReviewView, CodedError> {
        let snapshot = self.snapshot_for(project, id)?;
        view(self.reads(), self.store.as_ref(), (project, id), snapshot)
    }
}

/// The input of `review.list`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewsInput {
    /// Id of the project.
    pub project: u64,
}

/// The input of `review.get` and `review.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
}

/// The input of `review.create`: the scope as for `scans.impact`, and the files without symbols.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateInput {
    /// Id of the project.
    pub project: u64,
    /// The name, unique within the project.
    pub name: String,
    /// Snapshot id of the older scan; the scan before the target if left out.
    #[serde(default)]
    pub base: Option<u64>,
    /// Snapshot id of the newer scan; the newest scan if left out.
    #[serde(default)]
    pub target: Option<u64>,
    /// More snapshots that form one target together with `target` (ADR 0278).
    #[serde(default)]
    pub more_targets: Vec<u64>,
    /// Paths of changed files without symbols (a workflow, a setting, a lock file).
    #[serde(default)]
    pub files: Vec<String>,
}

/// The input of `review.set_state`: the item is a symbol (`kind`, `name`, `parameters`) or a file
/// (`path`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetStateInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
    /// The new state: `open`, `checked` or `later`.
    pub state: String,
    /// The kind of the symbol, such as `method`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// The parameter types of the symbol, in order; tells overloads apart.
    #[serde(default)]
    pub parameters: Vec<String>,
    /// The path of the file.
    #[serde(default)]
    pub path: Option<String>,
    /// A remark, one line.
    #[serde(default)]
    pub note: Option<String>,
}

/// How far a review is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgressOut {
    /// All items.
    pub total: usize,
    /// Items that are checked and have not changed again.
    pub checked: usize,
    /// Items put off.
    pub later: usize,
    /// Items that changed again or are gone since they were checked.
    pub changed_again: usize,
}

/// One item of a review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemOut {
    /// `symbol` or `file`.
    pub item: &'static str,
    /// The kind of the symbol; `None` for a file.
    pub kind: Option<&'static str>,
    /// The qualified name of the symbol, or the path of the file.
    pub name: String,
    /// The parameter types of the symbol; empty for a file.
    pub parameters: Vec<String>,
    /// `open`, `checked` or `later`.
    pub state: &'static str,
    /// `current`, `content`, `signature`, `both` or `gone`.
    pub freshness: &'static str,
    /// When the person checked it, in seconds since the epoch.
    pub checked_at: Option<i64>,
    /// The remark of the person.
    pub note: Option<String>,
    /// The objection to the item; only `review.get` fills it.
    pub objection: Option<ObjectionOut>,
    /// A checked item whose own state is unchanged, but whose direct callee changed since the
    /// check (ADR 0315); only `review.get` fills it.
    pub environment_changed: bool,
}

/// The objection to an item (ADR 0315).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ObjectionOut {
    /// `wrong`, `unwanted`, `missing_test`, `unclear` or `other`.
    pub kind: &'static str,
    /// What the person typed.
    pub reason: String,
    /// Whether the symbol or file changed since the person objected.
    pub improved: bool,
}

/// A review without its items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewOut {
    /// Id of the review.
    pub id: u64,
    /// Its name.
    pub name: String,
    /// The base snapshot.
    pub base: u64,
    /// The target snapshots, the newest last.
    pub targets: Vec<u64>,
    /// When it was made, in seconds since the epoch.
    pub created: i64,
    /// When it was changed last.
    pub updated: i64,
    /// The work it belongs to and whether it follows it (ADR 0315).
    pub work: Option<WorkLinkOut>,
}

/// The work a review belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkLinkOut {
    /// Id of the work.
    pub id: u64,
    /// Whether the review always compares with the newest state of the work.
    pub follows: bool,
}

/// A review with how far it is and, for `review.get`, its items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewAnswer {
    /// The review.
    #[serde(flatten)]
    pub review: ReviewOut,
    /// How far it is.
    pub progress: ProgressOut,
    /// The snapshot the items were compared with; `None` in a list.
    pub compared_with: Option<u64>,
    /// The items in the order of the review; empty in a list.
    pub items: Vec<ItemOut>,
}

/// The answer of `review.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewListAnswer {
    /// The reviews, newest first.
    pub reviews: Vec<ReviewAnswer>,
}

/// What `review.set_state` and `review.delete` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewDone {
    /// The review.
    pub review: u64,
    /// The item, for `review.set_state`.
    pub item: Option<ItemOut>,
}

fn review_out(review: &Review) -> ReviewOut {
    ReviewOut {
        id: review.id.get(),
        name: review.name.as_str().to_owned(),
        base: review.scope.base.get(),
        targets: review.scope.targets.iter().map(|id| id.get()).collect(),
        created: review.created.0,
        updated: review.updated.0,
        work: review.work.map(|work| WorkLinkOut {
            id: work.work.get(),
            follows: work.follows,
        }),
    }
}

fn item_out(item: &ReviewItem) -> ItemOut {
    let (kind, name, parameters, what) = match &item.target {
        ItemTarget::Symbol(symbol) => (
            Some(symbol.kind.label()),
            symbol.name.as_str().to_owned(),
            symbol.parameters.clone(),
            REVIEW_ITEM_SYMBOL,
        ),
        ItemTarget::File(path) => (None, path.as_str().to_owned(), Vec::new(), REVIEW_ITEM_FILE),
    };
    ItemOut {
        item: what,
        kind,
        name,
        parameters,
        state: item.state.label(),
        freshness: item.freshness.label(),
        checked_at: item.checked_at.map(|time| time.0),
        note: item.note.as_ref().map(|note| note.as_str().to_owned()),
        objection: None,
        environment_changed: false,
    }
}

pub(crate) fn answer_of(viewed: &ReviewView, with_items: bool) -> ReviewAnswer {
    let progress = viewed.progress;
    ReviewAnswer {
        review: review_out(&viewed.detail.review),
        progress: ProgressOut {
            total: progress.total,
            checked: progress.checked,
            later: progress.later,
            changed_again: progress.changed_again,
        },
        compared_with: with_items.then(|| viewed.snapshot.get()),
        items: if with_items {
            viewed.detail.items.iter().map(item_out).collect()
        } else {
            Vec::new()
        },
    }
}

/// The item that the input of `review.set_state` names.
fn target_of(input: &SetStateInput) -> Result<ItemTarget, CodedError> {
    item_target(
        input.path.as_deref(),
        input.kind.as_deref(),
        input.name.as_deref(),
        &input.parameters,
    )
}

/// The item named by a path (a file) or by kind and name with the parameter types (a symbol).
///
/// # Errors
/// `API-101` if neither or both are given, or a value is not valid.
pub(crate) fn item_target(
    path: Option<&str>,
    kind: Option<&str>,
    name: Option<&str>,
    parameters: &[String],
) -> Result<ItemTarget, CodedError> {
    let invalid = || CodedError::new(ErrorCode::RequestInvalid);
    match (path, kind, name) {
        (Some(path), None, None) => RelativePath::new(path)
            .map(ItemTarget::File)
            .map_err(|_| invalid()),
        (None, Some(kind), Some(name)) => Ok(ItemTarget::Symbol(AnnotationTarget {
            kind: kind.parse::<SymbolKind>().map_err(|_| invalid())?,
            name: QualifiedName::new(name).map_err(|_| invalid())?,
            parameters: parameters.to_vec(),
        })),
        _ => Err(invalid()),
    }
}

fn create(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &CreateInput,
) -> Result<ReviewAnswer, CodedError> {
    let invalid = |_| CodedError::new(ErrorCode::RequestInvalid);
    let name = ReviewName::new(&input.name).map_err(invalid)?;
    let compare = CompareInput::between(
        input.project,
        (input.base, input.target),
        input.more_targets.clone(),
    );
    let mut started = collect(
        ports.comparer.as_ref(),
        &compare.request(true)?,
        ports.window,
    )?;
    started.items.extend(file_items(&input.files)?);
    let made = ports.store.create_review(&NewReview {
        project,
        name,
        scope: started.scope,
        author: ports.author.clone(),
        work: None,
        items: started.items,
        now: ports.clock.now(),
    })?;
    Ok(answer_of(&ports.viewed(project, made.review.id)?, true))
}

/// The hash over the callees that a checked item keeps; an item that is not checked keeps none.
fn kept_environment(
    ports: &ReviewPorts,
    snapshot: SnapshotId,
    target: &ItemTarget,
    state: ItemState,
) -> Result<Option<ContentHash>, CodedError> {
    if state != ItemState::Checked {
        return Ok(None);
    }
    let found = environment_of(ports.environment_reads(), snapshot, &[target])?;
    Ok(found.into_iter().next().flatten())
}

fn tick(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &SetStateInput,
) -> Result<ReviewDone, CodedError> {
    let invalid = |_| CodedError::new(ErrorCode::RequestInvalid);
    let state = input.state.parse::<ItemState>().map_err(invalid)?;
    let note = input
        .note
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(ReviewNote::new)
        .transpose()
        .map_err(invalid)?;
    let snapshot = ports.snapshot_for(project, ReviewId::new(input.review))?;
    let target = target_of(input)?;
    let env = kept_environment(ports, snapshot, &target, state)?;
    let item = set_state_clearing(
        ports.object_ports(),
        snapshot,
        Tick {
            project,
            review: ReviewId::new(input.review),
            target,
            state,
            note,
            env,
            author: Some(ports.author.clone()),
            now: ports.clock.now(),
        },
    )?;
    Ok(ReviewDone {
        review: input.review,
        item: Some(item_out(&item)),
    })
}

fn list(ports: &ReviewPorts, project: ProjectId) -> Result<ReviewListAnswer, CodedError> {
    let reviews = ports
        .store
        .reviews(project)?
        .iter()
        .map(|review| {
            ports
                .viewed(project, review.id)
                .map(|one| answer_of(&one, false))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ReviewListAnswer { reviews })
}

project_command!(
    ReviewPorts,
    ReviewList,
    ReviewsInput,
    ReviewListAnswer,
    (
        REVIEW_LIST,
        REVIEW_LIST_TITLE,
        REVIEW_LIST_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| list(ports, project)
);

/// A review with its items and the objections to them.
fn got(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &ReviewInput,
) -> Result<ReviewAnswer, CodedError> {
    ports.answered(project, ReviewId::new(input.review))
}

/// The work that a review follows, `None` for any other review.
pub(crate) fn followed_by(review: &Review) -> Option<WorkId> {
    review
        .work
        .as_ref()
        .filter(|work| work.follows)
        .map(|work| work.work)
}

impl ReviewPorts {
    /// A review with its items and the objections to them.
    pub(crate) fn answered(
        &self,
        project: ProjectId,
        id: ReviewId,
    ) -> Result<ReviewAnswer, CodedError> {
        let viewed = self.viewed(project, id)?;
        let mut answer = answer_of(&viewed, true);
        let objections = self.objection_views(project, id)?;
        let snapshot = self.snapshot_for(project, id)?;
        let items = &viewed.detail.items;
        // A failed read only leaves the mark out: the review itself is still answered.
        let environments = changed_environments(self.environment_reads(), snapshot, items)
            .unwrap_or_else(|_| vec![false; items.len()]);
        for ((out, item), changed) in answer
            .items
            .iter_mut()
            .zip(&viewed.detail.items)
            .zip(environments)
        {
            out.environment_changed = changed;
            let found = objections.iter().find(|view| view.target == item.target);
            out.objection = found.map(|view| ObjectionOut {
                kind: view.objection.kind.label(),
                reason: view.objection.reason.as_str().to_owned(),
                improved: view.improved,
            });
        }
        Ok(answer)
    }
}

project_command!(
    ReviewPorts,
    ReviewGet,
    ReviewInput,
    ReviewAnswer,
    (
        REVIEW_GET,
        REVIEW_GET_TITLE,
        REVIEW_GET_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| got(ports, project, input)
);

project_command!(
    ReviewPorts,
    ReviewCreate,
    CreateInput,
    ReviewAnswer,
    (
        REVIEW_CREATE,
        REVIEW_CREATE_TITLE,
        REVIEW_CREATE_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| create(ports, project, input)
);

project_command!(
    ReviewPorts,
    ReviewSetState,
    SetStateInput,
    ReviewDone,
    (
        REVIEW_SET_STATE,
        REVIEW_SET_STATE_TITLE,
        REVIEW_SET_STATE_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| tick(ports, project, input)
);

project_command!(
    ReviewPorts,
    ReviewDelete,
    ReviewInput,
    ReviewDone,
    (
        REVIEW_DELETE,
        REVIEW_DELETE_TITLE,
        REVIEW_DELETE_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| ports
        .store
        .delete_review(project, ReviewId::new(input.review))
        .map(|()| ReviewDone {
            review: input.review,
            item: None
        })
);

/// Registers the commands of the reviews.
///
/// # Errors
///
/// A coded error if the registry refuses a command (registered twice).
pub fn register_review(
    registry: &mut Registry,
    ports: &Arc<ReviewPorts>,
) -> Result<(), CodedError> {
    let added = [
        registry.register(ReviewList {
            ports: ports.clone(),
        }),
        registry.register(ReviewGet {
            ports: ports.clone(),
        }),
        registry.register(ReviewCreate {
            ports: ports.clone(),
        }),
        registry.register(ReviewSetState {
            ports: ports.clone(),
        }),
        registry.register(ReviewDelete {
            ports: ports.clone(),
        }),
    ];
    added
        .into_iter()
        .try_for_each(|result| result.map_err(CodedError::caused_by))
}
