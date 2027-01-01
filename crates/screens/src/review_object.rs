//! Objecting to an item of a review and the text that sends the objections back to a cloud agent
//! (ADR 0315, package 5): `review.object`, `review.withdraw` and `review.copy`. Objecting and
//! withdrawing need the right to annotate; the text to copy only reads and sends nothing.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_application::review::objection::{Objecting, object, withdraw};
use codeskimr_application::work_copy::{CopyItem, copy_text};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ObjectionKind, ObjectionReason, Permission, ProjectId, ReviewId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    REVIEW_COPY, REVIEW_COPY_DESCRIPTION, REVIEW_COPY_TITLE, REVIEW_OBJECT,
    REVIEW_OBJECT_DESCRIPTION, REVIEW_OBJECT_TITLE, REVIEW_WITHDRAW, REVIEW_WITHDRAW_DESCRIPTION,
    REVIEW_WITHDRAW_TITLE,
};
use crate::project_command::project_command;
use crate::review::{ReviewDone, ReviewInput, ReviewPorts, item_target};

/// The input of `review.object`: the item as for `review.set_state`, the kind of the objection and
/// the reason.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
    /// The kind of the objection: `wrong`, `unwanted`, `missing_test`, `unclear` or `other`.
    pub objection: String,
    /// What the person typed, one line.
    pub reason: String,
    /// The kind of the symbol, such as `method`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// The parameter types of the symbol, in order.
    #[serde(default)]
    pub parameters: Vec<String>,
    /// The path of the file.
    #[serde(default)]
    pub path: Option<String>,
}

/// The input of `review.withdraw`: the item as for `review.set_state`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WithdrawInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
    /// The kind of the symbol, such as `method`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// The parameter types of the symbol, in order.
    #[serde(default)]
    pub parameters: Vec<String>,
    /// The path of the file.
    #[serde(default)]
    pub path: Option<String>,
}

/// The text to copy and how long it is.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct CopyAnswer {
    /// The text, the only thing the interface shows and copies.
    pub text: String,
    /// Its length in characters.
    pub length: usize,
    /// How many objections the review has.
    pub objections: usize,
}

impl std::fmt::Debug for CopyAnswer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(crate::consts::REVIEW_COPY_DEBUG)
            .field(crate::consts::REVIEW_COPY_DEBUG_LENGTH, &self.length)
            .field(
                crate::consts::REVIEW_COPY_DEBUG_OBJECTIONS,
                &self.objections,
            )
            .finish_non_exhaustive()
    }
}

fn invalid<E>(_: E) -> CodedError {
    CodedError::new(ErrorCode::RequestInvalid)
}

fn objecting(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &ObjectInput,
) -> Result<ReviewDone, CodedError> {
    let target = item_target(
        input.path.as_deref(),
        input.kind.as_deref(),
        input.name.as_deref(),
        &input.parameters,
    )?;
    let kind = input.objection.parse::<ObjectionKind>().map_err(invalid)?;
    let reason = ObjectionReason::new(&input.reason).map_err(invalid)?;
    object(
        ports.object_ports(),
        ports.snapshot_for(project, ReviewId::new(input.review))?,
        Objecting {
            project,
            review: ReviewId::new(input.review),
            target,
            kind,
            reason,
            author: Some(ports.author.clone()),
            now: ports.clock.now(),
        },
    )?;
    Ok(ReviewDone {
        review: input.review,
        item: None,
    })
}

fn withdrawing(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &WithdrawInput,
) -> Result<ReviewDone, CodedError> {
    let target = item_target(
        input.path.as_deref(),
        input.kind.as_deref(),
        input.name.as_deref(),
        &input.parameters,
    )?;
    withdraw(
        (ports.store.as_ref(), ports.objections.as_ref()),
        (project, ReviewId::new(input.review)),
        &target,
        ports.clock.now(),
    )?;
    Ok(ReviewDone {
        review: input.review,
        item: None,
    })
}

fn copying(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &ReviewInput,
) -> Result<CopyAnswer, CodedError> {
    let found = ports.objection_views(project, ReviewId::new(input.review))?;
    let items: Vec<CopyItem<'_>> = found
        .iter()
        .map(|view| CopyItem {
            kind: view.objection.kind,
            reason: &view.objection.reason,
            target: &view.target,
        })
        .collect();
    let text = copy_text(&items, &ports.copy);
    Ok(CopyAnswer {
        length: text.chars().count(),
        objections: items.len(),
        text,
    })
}

project_command!(
    ReviewPorts,
    ReviewObject,
    ObjectInput,
    ReviewDone,
    (
        REVIEW_OBJECT,
        REVIEW_OBJECT_TITLE,
        REVIEW_OBJECT_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| objecting(ports, project, input)
);

project_command!(
    ReviewPorts,
    ReviewWithdraw,
    WithdrawInput,
    ReviewDone,
    (
        REVIEW_WITHDRAW,
        REVIEW_WITHDRAW_TITLE,
        REVIEW_WITHDRAW_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| withdrawing(ports, project, input)
);

project_command!(
    ReviewPorts,
    ReviewCopy,
    ReviewInput,
    CopyAnswer,
    (
        REVIEW_COPY,
        REVIEW_COPY_TITLE,
        REVIEW_COPY_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| copying(ports, project, input)
);

/// Registers the three commands next to the other commands of the reviews.
///
/// # Errors
/// A coded error if the registry refuses a command (registered twice).
pub fn register_objections(
    registry: &mut Registry,
    ports: &Arc<ReviewPorts>,
) -> Result<(), CodedError> {
    let added = [
        registry.register(ReviewObject {
            ports: ports.clone(),
        }),
        registry.register(ReviewWithdraw {
            ports: ports.clone(),
        }),
        registry.register(ReviewCopy {
            ports: ports.clone(),
        }),
    ];
    added
        .into_iter()
        .try_for_each(|result| result.map_err(CodedError::caused_by))
}
