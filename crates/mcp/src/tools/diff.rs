//! `impact_of_diff`: what the difference between two scans of the project hits (ADR 0097).

use codeskimr_application::compare::{
    BaseKind, ComparisonAnswer, ComparisonRequest, FilterWanted, ListWindow, MetricsAnswer,
    MetricsWanted, ScanComparison, change_filter, metrics_request, resolve_base,
};
use codeskimr_codes::i18n::COMPARE_DIRECT_ONLY_NOTE;
use codeskimr_domain::{Principal, ProjectId, SnapshotId};
use serde_json::Value;

use super::{PageWindow, Tools, to_json, truncation_notice};
use crate::args::DiffArgs;
use crate::consts::{
    METRICS_KEY, NEXT_OFFSET_KEY, NOTICE_KEY, PARAM_SINCE, SINCE_PREFIX_BRANCH,
    SINCE_PREFIX_COMMIT, SINCE_PREFIX_TAG,
};
use crate::error::McpError;

/// The `offset` of the next page, if a list goes on beyond the window.
fn next_page(comparison: &ScanComparison, window: PageWindow) -> Option<usize> {
    let totals = [
        comparison.added.total,
        comparison.removed.total,
        comparison.changed.total,
        comparison.moved.total,
        comparison
            .impact
            .as_ref()
            .map_or(0, |impact| impact.symbols.total),
    ];
    totals
        .into_iter()
        .find_map(|total| window.next_offset(total))
}

/// Adds `next_offset` and, where a list or the usages of a symbol are cut or the page is not the
/// first, the notice `MCP-501` to the answer.
fn page_marks(
    object: &mut serde_json::Map<String, Value>,
    comparison: &ScanComparison,
    window: PageWindow,
) {
    let next = next_page(comparison, window);
    if let Some(next) = next {
        object.insert(NEXT_OFFSET_KEY.to_owned(), Value::from(next));
    }
    if next.is_some() || window.offset > 0 || window.clamped || comparison.is_cut() {
        let limit = u32::try_from(window.limit).unwrap_or(u32::MAX);
        if let Ok(notice) = to_json(&truncation_notice(limit, None)) {
            object.insert(NOTICE_KEY.to_owned(), notice);
        }
    }
}

/// Reads `branch:main`, `tag:v1.0` or `commit:3fa9c21` (ADR 0263).
fn parse_since(text: &str) -> Result<(BaseKind, &str), McpError> {
    [
        (SINCE_PREFIX_TAG, BaseKind::Tag),
        (SINCE_PREFIX_COMMIT, BaseKind::Commit),
        (SINCE_PREFIX_BRANCH, BaseKind::Branch),
    ]
    .into_iter()
    .find_map(|(prefix, kind)| text.strip_prefix(prefix).map(|name| (kind, name)))
    .ok_or_else(|| McpError::ArgumentsInvalid(PARAM_SINCE.to_owned()))
}

impl Tools {
    /// The snapshot the comparison starts from: `base`, or the one `since` names. A name that no
    /// retained scan read is `CMP-403`, never another comparison.
    fn base_snapshot(
        &self,
        project: ProjectId,
        args: &DiffArgs,
    ) -> Result<Option<SnapshotId>, McpError> {
        let Some(since) = args.since.as_deref() else {
            return Ok(args.base.map(SnapshotId::new));
        };
        if args.base.is_some() {
            return Err(McpError::ArgumentsInvalid(PARAM_SINCE.to_owned()));
        }
        let found = resolve_base(self.index(), project, parse_since(since)?)?;
        Ok(Some(SnapshotId::new(found.snapshot)))
    }

    /// The comparison of two retained scans of the project with the direct usages of every removed
    /// symbol and of every symbol whose signature or visibility changed (ADR 0097). Without
    /// `base` and `target` it compares the newest scan with the one before it. It reads the
    /// stored scans, so a change in the files that no scan has seen is not in it.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` for the project, `CMP-201` if a scan is
    /// not retained or there is only one scan, `CMP-101` if the base is not older than the target,
    /// `CMP-301` if the scans used other naming rules, or the code of a failing port.
    pub fn impact_of_diff(
        &self,
        principal: &Principal,
        args: &DiffArgs,
    ) -> Result<Value, McpError> {
        let (project, window) =
            self.paged_project(*principal, (args.project, args.offset, args.limit))?;
        let base = self.base_snapshot(project.id, args)?;
        let comparison = self.scan_diffs().compare(&ComparisonRequest {
            project: project.id,
            base,
            target: args.target.map(SnapshotId::new),
            more_targets: args.more_snapshots(),
            with_impact: true,
            filter: change_filter(FilterWanted {
                name: args.name.as_deref(),
                cause: args.cause.as_deref(),
                kind: args.kind.as_deref(),
                public_only: args.public_only == Some(true),
                only_open: args.only_open == Some(true),
            })?,
            window: Some(ListWindow {
                offset: window.offset,
                limit: window.limit,
                usages: u32::try_from(window.limit).unwrap_or(u32::MAX),
            }),
            sort: None,
        })?;
        let mut answer = to_json(&ComparisonAnswer::new(
            &comparison,
            Some(self.text(COMPARE_DIRECT_ONLY_NOTE)),
        ))?;
        if let Some(object) = answer.as_object_mut() {
            if args.metrics == Some(true) {
                let metrics = self.metric_changes(project.id, (base, args))?;
                object.insert(METRICS_KEY.to_owned(), metrics);
            }
            page_marks(object, &comparison, window);
        }
        Ok(answer)
    }

    /// The metric changes between the same two scans, as `scans.metrics` answers them (ADR 0114).
    fn metric_changes(
        &self,
        project: ProjectId,
        (base, args): (Option<SnapshotId>, &DiffArgs),
    ) -> Result<Value, McpError> {
        let request = metrics_request(
            project,
            (base, args.target.map(SnapshotId::new)),
            MetricsWanted {
                level: args.metrics_level.as_deref(),
                only: &[],
                include_tests: args.include_tests == Some(true),
                ..MetricsWanted::default()
            },
        )?;
        let found = self.scan_diffs().compare_metrics(&request)?;
        to_json(&MetricsAnswer::new(&found))
    }
}
