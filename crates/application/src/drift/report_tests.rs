use super::report::verdict;
use super::*;

const DAY: i64 = 86_400;

fn point(day: i64, new: Option<u32>, version: &str, digest: &str) -> DriftPoint {
    DriftPoint {
        created: day * DAY,
        program_version: version.to_owned(),
        layer_violations_new: new,
        layer_violations_old: Some(2),
        module_cycles: Some(1),
        ce_sum: 100,
        rules_digest: Some(digest.to_owned()),
    }
}

fn ask(window_days: Option<u32>, grouping: Grouping, now_day: i64) -> DriftRequest {
    DriftRequest {
        window_days,
        grouping,
        now: now_day * DAY,
    }
}

fn values(report: &DriftReport, figure: Figure) -> Vec<Option<u32>> {
    report
        .series
        .iter()
        .find(|series| series.figure == figure)
        .unwrap()
        .points
        .iter()
        .map(|point| point.value)
        .collect()
}

#[test]
fn a_project_without_points_has_an_empty_report() {
    let report = report_of(&[], &ask(None, Grouping::Scan, 100));
    assert_eq!((report.scans, report.first_at), (0, None));
    assert!(report.markers.is_empty());
    assert!(
        report
            .rows
            .iter()
            .all(|row| row.verdict == Verdict::Unknown)
    );
}

#[test]
fn a_gap_in_the_figures_stays_a_gap_in_the_series() {
    let points = [point(1, Some(4), "1", "a"), point(2, None, "1", "a")];
    let report = report_of(&points, &ask(None, Grouping::Scan, 3));
    assert_eq!(values(&report, Figure::LayerViolationsNew), [Some(4), None]);
}

#[test]
fn the_window_cuts_the_series_but_not_the_comparison_with_older_scans() {
    let points = [
        point(1, Some(10), "1", "a"),
        point(80, Some(7), "1", "a"),
        point(99, Some(5), "1", "a"),
    ];
    let report = report_of(&points, &ask(Some(10), Grouping::Scan, 100));
    assert_eq!(values(&report, Figure::LayerViolationsNew), [Some(5)]);
    let row = &report.rows[0];
    assert_eq!(
        (row.now, row.days_30, row.days_180),
        (Some(5), Some(10), None)
    );
    assert_eq!(row.verdict, Verdict::Better);
}

#[test]
fn a_day_keeps_the_last_scan_of_the_day() {
    let mut late = point(5, Some(9), "1", "a");
    late.created += 3600;
    let points = [
        point(5, Some(3), "1", "a"),
        late,
        point(6, Some(4), "1", "a"),
    ];
    let report = report_of(&points, &ask(None, Grouping::Day, 7));
    assert_eq!(
        values(&report, Figure::LayerViolationsNew),
        [Some(9), Some(4)]
    );
    assert_eq!(report.scans, 3, "the window counts scans, not groups");
}

#[test]
fn a_new_program_version_and_changed_rules_are_marked_at_their_scan() {
    let points = [
        point(1, Some(1), "1", "a"),
        point(2, Some(1), "2", "a"),
        point(3, Some(1), "2", "b"),
    ];
    let report = report_of(&points, &ask(None, Grouping::Scan, 4));
    let kinds: Vec<(i64, MarkerKind)> = report
        .markers
        .iter()
        .map(|marker| (marker.at / DAY, marker.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (2, MarkerKind::ProgramVersion),
            (3, MarkerKind::RulesChanged)
        ]
    );
    assert_eq!(report.markers[0].program_version.as_deref(), Some("2"));
}

#[test]
fn a_scan_without_a_digest_is_no_change_of_the_rules() {
    let mut unknown = point(2, Some(1), "1", "b");
    unknown.rules_digest = None;
    let points = [point(1, Some(1), "1", "a"), unknown];
    assert!(
        report_of(&points, &ask(None, Grouping::Scan, 3))
            .markers
            .is_empty()
    );
}

#[test]
fn a_marker_before_the_window_is_not_shown_but_the_first_scan_of_it_is_compared() {
    let points = [
        point(1, Some(1), "1", "a"),
        point(50, Some(1), "2", "a"),
        point(95, Some(1), "3", "a"),
    ];
    let report = report_of(&points, &ask(Some(10), Grouping::Scan, 100));
    assert_eq!(report.markers.len(), 1);
    assert_eq!(report.markers[0].at / DAY, 95);
}

#[test]
fn the_verdict_is_lower_is_better_with_a_tolerance() {
    assert_eq!(verdict(Some(5), Some(12)), Verdict::Better);
    assert_eq!(verdict(Some(12), Some(5)), Verdict::Worse);
    assert_eq!(verdict(Some(100), Some(104)), Verdict::Same);
    assert_eq!(verdict(Some(0), Some(0)), Verdict::Same);
    assert_eq!(verdict(Some(1), Some(0)), Verdict::Worse);
    assert_eq!(verdict(None, Some(0)), Verdict::Unknown);
}

#[test]
fn the_verdict_falls_back_to_six_months_when_no_scan_is_a_month_old() {
    let points = [point(10, Some(8), "1", "a"), point(95, Some(2), "1", "a")];
    let report = report_of(&points, &ask(None, Grouping::Scan, 100));
    let row = &report.rows[0];
    assert_eq!(row.days_30, Some(8));
    assert_eq!(row.days_180, None);
    assert_eq!(row.verdict, Verdict::Better);
}
