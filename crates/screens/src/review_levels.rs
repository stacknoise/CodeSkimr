//! `review.levels` (ADR 0291, stage 2): the level of attention and the reasons of the symbols of a
//! review, for the overview by level and the working mode. The levels are not stored with the
//! items: they are read afresh from the comparison of the scope of the review, so they show the
//! hot files and the open usages of now.

use std::sync::Arc;

use codeskimr_application::compare::{CompareInput, RiskReasonOut};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::AnnotationFilter;
use codeskimr_application::registry::Registry;
use codeskimr_application::review::levels_cache::LevelsKey;
use codeskimr_application::review::start::{Leveled, levels};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{AnnotationKind, ItemTarget, Permission, ProjectId, ReviewId, ReviewScope};
use serde::Serialize;

use crate::consts::{REVIEW_LEVELS, REVIEW_LEVELS_DESCRIPTION, REVIEW_LEVELS_TITLE};
use crate::project_command::project_command;
use crate::review::{ReviewInput, ReviewPorts, followed_by};

/// The level of one symbol of a review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LevelOut {
    /// The kind of the symbol.
    pub kind: &'static str,
    /// The qualified name.
    pub name: String,
    /// The parameter types, which tell overloads apart.
    pub parameters: Vec<String>,
    /// `high`, `medium` or `routine`.
    pub level: &'static str,
    /// Whether the usages were read where they matter; if not, the level may be too low.
    pub usages_read: bool,
    /// The reasons, hard before soft.
    pub reasons: Vec<RiskReasonOut>,
}

/// The answer of `review.levels`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LevelsAnswer {
    /// Id of the review.
    pub review: u64,
    /// The symbols the comparison of the scope lists now, with their levels. A symbol of the
    /// review that is not here is not listed by the comparison any more.
    pub levels: Vec<LevelOut>,
}

fn level_out(one: &Leveled) -> Option<LevelOut> {
    let ItemTarget::Symbol(symbol) = &one.target else {
        return None;
    };
    Some(LevelOut {
        kind: symbol.kind.label(),
        name: symbol.name.as_str().to_owned(),
        parameters: symbol.parameters.clone(),
        level: one.level.label(),
        usages_read: one.usages_read,
        reasons: one.reasons.iter().map(RiskReasonOut::from).collect(),
    })
}

/// The comparison that made the review: the base and the targets of its scope.
fn compare_of(project: ProjectId, scope: &ReviewScope) -> Result<CompareInput, CodedError> {
    let (newest, more) = scope
        .targets
        .split_last()
        .ok_or_else(|| CodedError::new(ErrorCode::RequestInvalid))?;
    Ok(CompareInput::between(
        project.get(),
        (Some(scope.base.get()), Some(newest.get())),
        more.iter().map(|id| id.get()).collect(),
    ))
}

fn read(ports: &ReviewPorts, project: ProjectId, review: u64) -> Result<LevelsAnswer, CodedError> {
    let id = ReviewId::new(review);
    let detail = ports.store.review(project, id)?;
    let followed = followed_by(&detail.review);
    let key = LevelsKey {
        scope: detail.review.scope.clone(),
        snapshots: ports
            .scans_of(project, followed)?
            .iter()
            .map(|entry| entry.snapshot)
            .collect(),
        critical: ports
            .annotations
            .list_annotations(&AnnotationFilter {
                project,
                target: None,
                kind: Some(AnnotationKind::Critical),
            })?
            .into_iter()
            .map(|mark| mark.target)
            .collect(),
    };
    let diffs = ports.diffs_for(project, followed)?;
    let found = ports.levels.get_or_read((project, id), key, || {
        let compare = compare_of(project, &detail.review.scope)?;
        levels(diffs.as_ref(), &compare.request(true)?, ports.window)
    })?;
    Ok(LevelsAnswer {
        review,
        levels: found.iter().filter_map(level_out).collect(),
    })
}

project_command!(
    ReviewPorts,
    ReviewLevels,
    ReviewInput,
    LevelsAnswer,
    (
        REVIEW_LEVELS,
        REVIEW_LEVELS_TITLE,
        REVIEW_LEVELS_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| read(ports, project, input.review)
);

/// Registers `review.levels` next to the other commands of the reviews.
///
/// # Errors
/// A coded error if the registry refuses the command (registered twice).
pub fn register_levels(registry: &mut Registry, ports: Arc<ReviewPorts>) -> Result<(), CodedError> {
    registry
        .register(ReviewLevels { ports })
        .map_err(CodedError::caused_by)
}
