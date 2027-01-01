//! The `ReviewStore` port: reviews of a change and what a person did with their items (ADR 0291).
//! Nothing here belongs to a snapshot, so scans and the retention of snapshots leave it alone.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    FileHashes, ItemChange, NewReview, ReviewCounts, ReviewDetail, ReviewObjections, ReviewStore,
    ScopeChange,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AnnotationTarget, Author, ContentHash, ItemState, ItemTarget, Loc, Objection, ObjectionReason,
    ProjectId, QualifiedName, RelativePath, Review, ReviewId, ReviewItem, ReviewName, ReviewNote,
    ReviewScope, ReviewWork, Seen, SnapshotId, SymbolBaseline, Timestamp, WorkId,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::codec::{Cols, column_int, id_from, label_from, small_from};
use crate::consts::{ITEM_KIND_FILE, ITEM_KIND_SYMBOL, NAME_SEPARATOR, TARGET_IDS_SEPARATOR};
use crate::error::{StorageError, StorageResult};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// The columns of the target of an item.
struct TargetColumns {
    item_kind: &'static str,
    kind: String,
    name: String,
    parameters: String,
}

impl TargetColumns {
    fn of(target: &ItemTarget) -> Self {
        match target {
            ItemTarget::Symbol(symbol) => Self {
                item_kind: ITEM_KIND_SYMBOL,
                kind: symbol.kind.label().to_owned(),
                name: symbol.name.as_str().to_owned(),
                parameters: symbol.parameters.join(&NAME_SEPARATOR.to_string()),
            },
            ItemTarget::File(path) => Self {
                item_kind: ITEM_KIND_FILE,
                kind: String::new(),
                name: path.as_str().to_owned(),
                parameters: String::new(),
            },
        }
    }

    /// Takes the four columns of a target from a row.
    fn read(cols: &Cols<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            item_kind: if cols.take::<String>()? == ITEM_KIND_FILE {
                ITEM_KIND_FILE
            } else {
                ITEM_KIND_SYMBOL
            },
            kind: cols.take()?,
            name: cols.take()?,
            parameters: cols.take()?,
        })
    }

    fn target(&self) -> StorageResult<ItemTarget> {
        if self.item_kind == ITEM_KIND_FILE {
            return Ok(ItemTarget::File(RelativePath::new(&self.name)?));
        }
        let parameters = if self.parameters.is_empty() {
            Vec::new()
        } else {
            self.parameters
                .split(NAME_SEPARATOR)
                .map(str::to_owned)
                .collect()
        };
        Ok(ItemTarget::Symbol(AnnotationTarget {
            kind: label_from(&self.kind)?,
            name: QualifiedName::new(&self.name)?,
            parameters,
        }))
    }
}

/// The hashes columns of what the person saw: content, signature, lines, complexity.
type SeenColumns = (Option<String>, Option<String>, Option<i64>, Option<i64>);

fn seen_columns(seen: Option<&Seen>) -> SeenColumns {
    match seen {
        None => (None, None, None, None),
        Some(Seen::File(hash)) => (Some(hash.as_str().to_owned()), None, None, None),
        Some(Seen::Symbol(baseline)) => (
            Some(baseline.content_hash.as_str().to_owned()),
            Some(baseline.signature_hash.as_str().to_owned()),
            Some(i64::from(baseline.loc.0)),
            Some(i64::from(baseline.cc)),
        ),
    }
}

fn seen_of(columns: SeenColumns) -> StorageResult<Option<Seen>> {
    match columns {
        (Some(content), Some(signature), Some(loc), Some(cc)) => {
            Ok(Some(Seen::Symbol(SymbolBaseline {
                content_hash: ContentHash::new(content)?,
                signature_hash: ContentHash::new(signature)?,
                loc: Loc(small_from(loc)?),
                cc: small_from(cc)?,
            })))
        }
        (Some(content), None, ..) => Ok(Some(Seen::File(ContentHash::new(content)?))),
        _ => Ok(None),
    }
}

/// One row of `review_item` as the columns hold it.
struct ItemRow {
    target: TargetColumns,
    state: String,
    freshness: String,
    seen: SeenColumns,
    checked_at: Option<i64>,
    author: Option<String>,
    note: Option<String>,
    env: Option<String>,
}

fn item_row(row: &Row<'_>) -> rusqlite::Result<ItemRow> {
    let cols = Cols::new(row);
    Ok(ItemRow {
        target: TargetColumns::read(&cols)?,
        state: cols.take()?,
        freshness: cols.take()?,
        seen: (cols.take()?, cols.take()?, cols.take()?, cols.take()?),
        checked_at: cols.take()?,
        author: cols.take()?,
        note: cols.take()?,
        env: cols.take()?,
    })
}

fn item_of(row: ItemRow) -> StorageResult<ReviewItem> {
    Ok(ReviewItem {
        target: row.target.target()?,
        state: label_from(&row.state)?,
        freshness: label_from(&row.freshness)?,
        seen: seen_of(row.seen)?,
        env: row.env.map(ContentHash::new).transpose()?,
        checked_at: row.checked_at.map(Timestamp),
        author: row.author.map(Author::new).transpose()?,
        note: row.note.map(ReviewNote::new).transpose()?,
    })
}

/// One row of `review` as the columns hold it.
struct ReviewRow {
    id: i64,
    project: i64,
    name: String,
    base: i64,
    targets: String,
    labels: (Option<String>, Option<String>),
    author: String,
    created: i64,
    updated: i64,
    work: (Option<i64>, i64),
}

fn review_row(row: &Row<'_>) -> rusqlite::Result<ReviewRow> {
    let cols = Cols::new(row);
    Ok(ReviewRow {
        id: cols.take()?,
        project: cols.take()?,
        name: cols.take()?,
        base: cols.take()?,
        targets: cols.take()?,
        labels: (cols.take()?, cols.take()?),
        author: cols.take()?,
        created: cols.take()?,
        updated: cols.take()?,
        work: (cols.take()?, cols.take()?),
    })
}

fn review_of(row: ReviewRow) -> StorageResult<Review> {
    let targets = row
        .targets
        .split(TARGET_IDS_SEPARATOR)
        .map(|text| text.parse::<i64>().map_err(|_| StorageError::OutOfRange))
        .map(|id| Ok(SnapshotId::new(id_from(id?)?)))
        .collect::<StorageResult<Vec<_>>>()?;
    Ok(Review {
        id: ReviewId::new(id_from(row.id)?),
        project: ProjectId::new(id_from(row.project)?),
        name: ReviewName::new(row.name)?,
        scope: ReviewScope {
            base: SnapshotId::new(id_from(row.base)?),
            targets,
            base_label: row.labels.0,
            target_label: row.labels.1,
        },
        author: Author::new(row.author)?,
        work: work_of(row.work)?,
        created: Timestamp(row.created),
        updated: Timestamp(row.updated),
    })
}

fn work_of(columns: (Option<i64>, i64)) -> StorageResult<Option<ReviewWork>> {
    columns
        .0
        .map(|id| {
            Ok(ReviewWork {
                work: WorkId::new(id_from(id)?),
                follows: columns.1 != 0,
            })
        })
        .transpose()
}

fn find_review(conn: &Connection, project: ProjectId, id: ReviewId) -> StorageResult<Review> {
    let row = conn
        .query_row(
            sql::REVIEW_BY_ID,
            params![column_int(project.get())?, column_int(id.get())?],
            review_row,
        )
        .optional()?
        .ok_or(StorageError::ReviewRule(ErrorCode::ReviewNotFound))?;
    review_of(row)
}

fn items_of(conn: &Connection, id: ReviewId) -> StorageResult<Vec<ReviewItem>> {
    let mut statement = conn.prepare_cached(sql::REVIEW_ITEMS)?;
    let rows = statement
        .query_map(params![column_int(id.get())?], item_row)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(item_of).collect()
}

/// The reviews of a project, newest first.
fn list_reviews(conn: &Connection, project: ProjectId) -> StorageResult<Vec<Review>> {
    let mut statement = conn.prepare_cached(sql::REVIEWS)?;
    let rows = statement
        .query_map(params![column_int(project.get())?], review_row)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(review_of).collect()
}

/// A count column as a number.
fn count_from(value: i64) -> StorageResult<usize> {
    usize::try_from(id_from(value)?).map_err(|_| StorageError::OutOfRange)
}

/// One row of the count of the items of a review, as the columns hold it.
struct CountRow {
    review: i64,
    total: i64,
    checked: i64,
}

/// The counts of the items of every review of the project, read without the items.
fn count_items(conn: &Connection, project: ProjectId) -> StorageResult<Vec<ReviewCounts>> {
    let mut statement = conn.prepare_cached(sql::REVIEW_COUNTS)?;
    let rows = statement
        .query_map(params![column_int(project.get())?], |row| {
            let cols = Cols::new(row);
            Ok(CountRow {
                review: cols.take()?,
                total: cols.take()?,
                checked: cols.take()?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|row| {
            Ok(ReviewCounts {
                review: ReviewId::new(id_from(row.review)?),
                total: count_from(row.total)?,
                checked: count_from(row.checked)?,
            })
        })
        .collect()
}

fn detail_of(conn: &Connection, project: ProjectId, id: ReviewId) -> StorageResult<ReviewDetail> {
    Ok(ReviewDetail {
        review: find_review(conn, project, id)?,
        items: items_of(conn, id)?,
    })
}

/// Fails with `RVW-101` unless the scope has a target and every target is newer than the base.
///
/// The states of a work are not in the order of their numbers: the fork point is scanned after the
/// first tip, so its snapshot is the newer one. For a review of a work (`of_work`) the targets must
/// only differ from the base; the order of the states is the business of the comparison.
fn require_scope(scope: &ReviewScope, of_work: bool) -> StorageResult<()> {
    let fits = |target: &SnapshotId| {
        if of_work {
            target.get() != scope.base.get()
        } else {
            target.get() > scope.base.get()
        }
    };
    if scope.targets.is_empty() || !scope.targets.iter().all(fits) {
        return Err(StorageError::ReviewRule(ErrorCode::ReviewScopeInvalid));
    }
    Ok(())
}

/// The target snapshots of a scope as the column holds them.
fn target_ids(scope: &ReviewScope) -> String {
    scope
        .targets
        .iter()
        .map(|snapshot| snapshot.get().to_string())
        .collect::<Vec<_>>()
        .join(&TARGET_IDS_SEPARATOR.to_string())
}

fn insert_review(conn: &Connection, new: &NewReview) -> StorageResult<ReviewId> {
    require_scope(&new.scope, new.work.is_some())?;
    let project = column_int(new.project.get())?;
    let taken: i64 = conn.query_row(
        sql::REVIEW_NAME_TAKEN,
        params![project, new.name.as_str()],
        |row| row.get(0),
    )?;
    if taken > 0 {
        return Err(StorageError::ReviewRule(ErrorCode::ReviewNameTaken));
    }
    let targets = target_ids(&new.scope);
    conn.execute(
        sql::REVIEW_INSERT,
        params![
            project,
            new.name.as_str(),
            column_int(new.scope.base.get())?,
            targets,
            new.scope.base_label,
            new.scope.target_label,
            new.author.as_str(),
            new.now.0,
            new.work
                .map(|work| column_int(work.work.get()))
                .transpose()?,
            new.work.is_some_and(|work| work.follows),
        ],
    )?;
    Ok(ReviewId::new(id_from(conn.last_insert_rowid())?))
}

fn insert_items(conn: &Connection, id: ReviewId, items: &[ItemTarget]) -> StorageResult<()> {
    let mut statement = conn.prepare_cached(sql::REVIEW_ITEM_INSERT)?;
    for target in items {
        let columns = TargetColumns::of(target);
        statement.execute(params![
            column_int(id.get())?,
            columns.item_kind,
            columns.kind,
            columns.name,
            columns.parameters,
        ])?;
    }
    Ok(())
}

/// Fails with `RVW-202` unless a statement changed a row of the item.
fn found_item(changed: usize) -> StorageResult<()> {
    if changed == 0 {
        return Err(StorageError::ReviewRule(ErrorCode::ReviewItemNotFound));
    }
    Ok(())
}

/// Marks a review as changed.
fn touch(conn: &Connection, id: ReviewId, now: Timestamp) -> StorageResult<()> {
    conn.execute(sql::REVIEW_TOUCH, params![now.0, column_int(id.get())?])?;
    Ok(())
}

fn set_item(conn: &Connection, id: ReviewId, change: &ItemChange) -> StorageResult<()> {
    let columns = TargetColumns::of(&change.target);
    let (content, signature, loc, cc) = seen_columns(change.seen.as_ref());
    let changed = conn.execute(
        sql::REVIEW_ITEM_SET,
        params![
            change.state.label(),
            change.freshness.label(),
            content,
            signature,
            loc,
            cc,
            (change.state == ItemState::Checked).then_some(change.now.0),
            change.author.as_ref().map(Author::as_str),
            change.note.as_ref().map(ReviewNote::as_str),
            change.env.as_ref().map(ContentHash::as_str),
            column_int(id.get())?,
            columns.item_kind,
            columns.kind,
            columns.name,
            columns.parameters,
        ],
    )?;
    found_item(changed)?;
    if change.state == ItemState::Checked {
        conn.execute(
            sql::REVIEW_OBJECTION_DELETE,
            params![
                column_int(id.get())?,
                columns.item_kind,
                columns.kind,
                columns.name,
                columns.parameters,
            ],
        )?;
    }
    touch(conn, id, change.now)
}

impl ReviewStore for ProjectDb {
    fn create_review(&self, new: &NewReview) -> Result<ReviewDetail, CodedError> {
        self.write(|tx| {
            load_project(tx, new.project)?;
            let id = insert_review(tx, new)?;
            insert_items(tx, id, &new.items)?;
            detail_of(tx, new.project, id)
        })
        .map_err(CodedError::from)
    }

    fn reviews(&self, project: ProjectId) -> Result<Vec<Review>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            list_reviews(conn, project)
        })
        .map_err(CodedError::from)
    }

    fn review(&self, project: ProjectId, id: ReviewId) -> Result<ReviewDetail, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            detail_of(conn, project, id)
        })
        .map_err(CodedError::from)
    }

    fn review_counts(&self, project: ProjectId) -> Result<Vec<ReviewCounts>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            count_items(conn, project)
        })
        .map_err(CodedError::from)
    }

    fn change_item(
        &self,
        project: ProjectId,
        id: ReviewId,
        change: &ItemChange,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_review(tx, project, id)?;
            set_item(tx, id, change)
        })
        .map_err(CodedError::from)
    }

    fn change_scope(
        &self,
        project: ProjectId,
        id: ReviewId,
        change: &ScopeChange,
    ) -> Result<ReviewDetail, CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let found = find_review(tx, project, id)?;
            require_scope(&change.scope, found.work.is_some())?;
            tx.execute(
                sql::REVIEW_SCOPE_SET,
                params![
                    column_int(change.scope.base.get())?,
                    target_ids(&change.scope),
                    change.scope.base_label,
                    change.scope.target_label,
                    change.now.0,
                    column_int(id.get())?,
                ],
            )?;
            insert_items(tx, id, &change.items)?;
            detail_of(tx, project, id)
        })
        .map_err(CodedError::from)
    }

    fn delete_review(&self, project: ProjectId, id: ReviewId) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_review(tx, project, id)?;
            tx.execute(
                sql::REVIEW_DELETE,
                params![column_int(project.get())?, column_int(id.get())?],
            )?;
            Ok(())
        })
        .map_err(CodedError::from)
    }
}

impl FileHashes for ProjectDb {
    fn file_hashes(
        &self,
        snapshot: SnapshotId,
        paths: &[RelativePath],
    ) -> Result<Vec<Option<ContentHash>>, CodedError> {
        self.read(|conn| {
            let snapshot = column_int(snapshot.get())?;
            let mut statement = conn.prepare_cached(sql::FILE_HASH_BY_PATH)?;
            paths
                .iter()
                .map(|path| {
                    let found: Option<String> = statement
                        .query_row(params![snapshot, path.as_str()], |row| row.get(0))
                        .optional()?;
                    found.map(ContentHash::new).transpose().map_err(Into::into)
                })
                .collect()
        })
        .map_err(CodedError::from)
    }
}

/// One row of `review_objection` with the target of its item.
type ObjectionRow = (
    TargetColumns,
    String,
    String,
    SeenColumns,
    Option<String>,
    i64,
);

fn objection_row(row: &Row<'_>) -> rusqlite::Result<ObjectionRow> {
    let cols = Cols::new(row);
    let target = TargetColumns::read(&cols)?;
    let (kind, reason) = (cols.take()?, cols.take()?);
    let seen = (cols.take()?, cols.take()?, cols.take()?, cols.take()?);
    Ok((target, kind, reason, seen, cols.take()?, cols.take()?))
}

fn objection_of(row: ObjectionRow) -> StorageResult<(ItemTarget, Objection)> {
    let (target, kind, reason, seen, author, created) = row;
    Ok((
        target.target()?,
        Objection {
            kind: label_from(&kind)?,
            reason: ObjectionReason::new(reason)?,
            seen: seen_of(seen)?,
            author: author.map(Author::new).transpose()?,
            created: Timestamp(created),
        },
    ))
}

/// Writes the objection to an item and opens the item again if it was checked.
fn set_objection(
    conn: &Connection,
    id: ReviewId,
    target: &ItemTarget,
    objection: &Objection,
) -> StorageResult<()> {
    let columns = TargetColumns::of(target);
    let (content, signature, loc, cc) = seen_columns(objection.seen.as_ref());
    let changed = conn.execute(
        sql::REVIEW_OBJECTION_SET,
        params![
            objection.kind.label(),
            objection.reason.as_str(),
            content,
            signature,
            loc,
            cc,
            objection.author.as_ref().map(Author::as_str),
            objection.created.0,
            column_int(id.get())?,
            columns.item_kind,
            columns.kind,
            columns.name,
            columns.parameters,
        ],
    )?;
    found_item(changed)?;
    conn.execute(
        sql::REVIEW_ITEM_REOPEN,
        params![
            column_int(id.get())?,
            columns.item_kind,
            columns.kind,
            columns.name,
            columns.parameters,
        ],
    )?;
    Ok(())
}

impl ReviewObjections for ProjectDb {
    fn object(
        &self,
        project: ProjectId,
        id: ReviewId,
        target: &ItemTarget,
        objection: &Objection,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_review(tx, project, id)?;
            set_objection(tx, id, target, objection)?;
            touch(tx, id, objection.created)
        })
        .map_err(CodedError::from)
    }

    fn withdraw(
        &self,
        project: ProjectId,
        id: ReviewId,
        target: &ItemTarget,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_review(tx, project, id)?;
            let columns = TargetColumns::of(target);
            tx.execute(
                sql::REVIEW_OBJECTION_DELETE,
                params![
                    column_int(id.get())?,
                    columns.item_kind,
                    columns.kind,
                    columns.name,
                    columns.parameters,
                ],
            )?;
            touch(tx, id, now)
        })
        .map_err(CodedError::from)
    }

    fn objections(
        &self,
        project: ProjectId,
        id: ReviewId,
    ) -> Result<Vec<(ItemTarget, Objection)>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            find_review(conn, project, id)?;
            let mut statement = conn.prepare_cached(sql::REVIEW_OBJECTIONS)?;
            let rows = statement
                .query_map(params![column_int(id.get())?], objection_row)?
                .collect::<Result<Vec<_>, _>>()?;
            rows.into_iter().map(objection_of).collect()
        })
        .map_err(CodedError::from)
    }
}
