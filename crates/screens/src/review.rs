//! The commands of the reviews (ADR 0291): `review.create`, `review.list`, `review.get`,
//! `review.set_state` and `review.delete`. A review is what a person has looked at in a change;
//! reading needs the right to read, changing it the right to annotate. The author of a review is
//! kept but never part of an answer.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{CompareInput, ScanDiffs};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, CodeIndex, ContentDigest, FileHashes, NewReview, ProjectRepository, ReviewStore,
    SymbolStates,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Registry, Request};
use codeskimr_application::review::start::{collect, file_items};
use codeskimr_application::review::{ReviewReads, ReviewView, Tick, set_state, view};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AnnotationTarget, Author, ItemState, ItemTarget, Permission, ProjectId, QualifiedName,
    RelativePath, Review, ReviewId, ReviewItem, ReviewName, ReviewNote, SnapshotId, SymbolKind,
};
use serde::{Deserialize, Serialize};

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
    /// The symbols of a snapshot.
    pub states: Arc<dyn SymbolStates>,
    /// The files of a snapshot.
    pub files: Arc<dyn FileHashes>,
    /// The hashing of the baselines.
    pub digest: Arc<dyn ContentDigest>,
    /// The comparison a review starts from.
    pub comparer: Arc<dyn ScanDiffs>,
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// Who makes the changes (the person at this computer).
    pub author: Author,
    /// How many entries of a list the comparison gives per page when a review is made.
    pub page: usize,
}

impl ReviewPorts {
    fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let project = ProjectId::new(id);
        self.projects.project(project)?;
        Ok(project)
    }

    fn newest(&self, project: ProjectId) -> Result<SnapshotId, CodedError> {
        self.index
            .latest_snapshot(project)?
            .map(|snapshot| snapshot.id)
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))
    }

    fn reads(&self) -> ReviewReads<'_> {
        ReviewReads {
            states: self.states.as_ref(),
            digest: self.digest.as_ref(),
            files: self.files.as_ref(),
        }
    }

    fn viewed(&self, project: ProjectId, id: ReviewId) -> Result<ReviewView, CodedError> {
        let snapshot = self.newest(project)?;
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
    }
}

fn answer_of(viewed: &ReviewView, with_items: bool) -> ReviewAnswer {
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
    let invalid = || CodedError::new(ErrorCode::RequestInvalid);
    match (&input.path, &input.kind, &input.name) {
        (Some(path), None, None) => RelativePath::new(path)
            .map(ItemTarget::File)
            .map_err(|_| invalid()),
        (None, Some(kind), Some(name)) => Ok(ItemTarget::Symbol(AnnotationTarget {
            kind: kind.parse::<SymbolKind>().map_err(|_| invalid())?,
            name: QualifiedName::new(name).map_err(|_| invalid())?,
            parameters: input.parameters.clone(),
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
    let compare = CompareInput {
        project: input.project,
        base: input.base,
        target: input.target,
        more_targets: input.more_targets.clone(),
        only_in_between: false,
        only_from: None,
        name: None,
        cause: None,
        kind: None,
        public_only: false,
        only_open: false,
        sort: None,
    };
    let mut started = collect(ports.comparer.as_ref(), &compare.request(true)?, ports.page)?;
    started.items.extend(file_items(&input.files)?);
    let made = ports.store.create_review(&NewReview {
        project,
        name,
        scope: started.scope,
        author: ports.author.clone(),
        items: started.items,
        now: ports.clock.now(),
    })?;
    Ok(answer_of(&ports.viewed(project, made.review.id)?, true))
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
    let item = set_state(
        ports.reads(),
        ports.store.as_ref(),
        ports.newest(project)?,
        Tick {
            project,
            review: ReviewId::new(input.review),
            target: target_of(input)?,
            state,
            note,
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

/// Defines a command of the reviews: its id and keys, whether it only reads, the permission and
/// the body that gets the ports, the project and the input.
macro_rules! review_command {
    (
        $name:ident, $input:ty, $output:ty,
        ($id:expr, $title:expr, $description:expr, $read_only:expr, $permission:expr),
        |$ports:ident, $project:ident, $in:ident| $body:expr
    ) => {
        /// A command of the reviews (ADR 0291).
        pub struct $name {
            /// The ports of the command.
            pub ports: Arc<ReviewPorts>,
        }

        impl Command for $name {
            type Input = $input;
            type Output = $output;

            const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
                id: CommandId::new($id),
                title_key: $title,
                description_key: $description,
                shortcut: None,
                read_only: $read_only,
                permission: $permission,
            };

            fn execute(&self, request: Request<'_, Self>) -> Result<$output, CodedError> {
                access::require(request.principal, $permission)?;
                let $ports = &self.ports;
                let $in = &request.input;
                let $project = $ports.project($in.project)?;
                $body
            }
        }
    };
}

review_command!(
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

review_command!(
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
    |ports, project, input| ports
        .viewed(project, ReviewId::new(input.review))
        .map(|one| answer_of(&one, true))
);

review_command!(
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

review_command!(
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

review_command!(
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
pub fn register_review(registry: &mut Registry, ports: ReviewPorts) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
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
        registry.register(ReviewDelete { ports }),
    ];
    added
        .into_iter()
        .try_for_each(|result| result.map_err(CodedError::caused_by))
}
