//! `get_review` (ADR 0291): what is left to look at in a review of a change, or the reviews of a
//! project. The author of a review is never part of an answer (ADR 0263).

use codeskimr_domain::{
    Freshness, ItemState, ItemTarget, Principal, Progress, Review, ReviewId, ReviewItem,
};
use serde::Serialize;
use serde_json::Value;

use super::{PageWindow, SnapshotInfo, Tools, to_json};
use crate::args::ReviewArgs;
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct ReviewLine {
    id: u64,
    name: String,
    total: usize,
    checked: usize,
    later: usize,
    changed_again: usize,
}

#[derive(Serialize)]
struct ItemLine {
    /// The kind of a symbol; a file has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<&'static str>,
    /// The qualified name of a symbol, or the path of a file.
    name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    parameters: Vec<String>,
    state: &'static str,
    freshness: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// The review that the items belong to; none for the list of reviews.
    #[serde(skip_serializing_if = "Option::is_none")]
    review: Option<ReviewLine>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reviews: Vec<ReviewLine>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    items: Vec<ItemLine>,
    /// The `offset` of the next page; nothing if the last entry is listed.
    next_offset: Option<usize>,
    notice: Option<CodeReport>,
}

fn line_of(review: &Review, progress: Progress) -> ReviewLine {
    ReviewLine {
        id: review.id.get(),
        name: review.name.as_str().to_owned(),
        total: progress.total,
        checked: progress.checked,
        later: progress.later,
        changed_again: progress.changed_again,
    }
}

/// Whether the person still has to look at the item: it was not checked, or it changed since.
fn is_left(item: &ReviewItem) -> bool {
    item.state != ItemState::Checked || item.freshness != Freshness::Current
}

fn item_line(item: &ReviewItem) -> ItemLine {
    let (kind, name, parameters) = match &item.target {
        ItemTarget::Symbol(symbol) => (
            Some(symbol.kind.label()),
            symbol.name.as_str().to_owned(),
            symbol.parameters.clone(),
        ),
        ItemTarget::File(path) => (None, path.as_str().to_owned(), Vec::new()),
    };
    ItemLine {
        kind,
        name,
        parameters,
        state: item.state.label(),
        freshness: item.freshness.label(),
        note: item.note.as_ref().map(|note| note.as_str().to_owned()),
    }
}

impl Tools {
    /// Lists the items of a review that are still to look at, in the order of the
    /// review, or the reviews of the project with their progress.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project,
    /// `RVW-201` for a review the project does not have, or the code of a failing port.
    pub fn get_review(&self, principal: &Principal, args: &ReviewArgs) -> Result<Value, McpError> {
        let (scope, window) =
            self.paged_scope(*principal, (args.project, args.offset, args.limit))?;
        let project = scope.project.id;
        let snapshot = scope.snapshot.id;
        let mut answer = Answer {
            snapshot: scope.info.clone(),
            review: None,
            reviews: Vec::new(),
            items: Vec::new(),
            next_offset: None,
            notice: None,
        };
        let total = match args.review {
            Some(id) => {
                let viewed = self
                    .work_plans
                    .reviews
                    .view((project, ReviewId::new(id)), snapshot)?;
                let left: Vec<&ReviewItem> = viewed
                    .detail
                    .items
                    .iter()
                    .filter(|item| is_left(item))
                    .collect();
                answer.review = Some(line_of(&viewed.detail.review, viewed.progress));
                answer.items = window.take(&left).map(|item| item_line(item)).collect();
                left.len()
            }
            None => self.review_lines(project, snapshot, window, &mut answer)?,
        };
        answer.next_offset = window.next_offset(total);
        answer.notice = window.notice(answer.next_offset, Some(total));
        to_json(&answer)
    }

    fn review_lines(
        &self,
        project: codeskimr_domain::ProjectId,
        snapshot: codeskimr_domain::SnapshotId,
        window: PageWindow,
        answer: &mut Answer,
    ) -> Result<usize, McpError> {
        let reviews = self.work_plans.reviews.store.reviews(project)?;
        for review in window.take(&reviews) {
            let viewed = self
                .work_plans
                .reviews
                .view((project, review.id), snapshot)?;
            answer.reviews.push(line_of(review, viewed.progress));
        }
        Ok(reviews.len())
    }
}
