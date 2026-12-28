use codeskimr_application::rules::Violation;
use codeskimr_domain::{Position, QualifiedName, RelativePath, Span};

use super::*;

fn place(path: &str, line: u32, column: u32) -> Place {
    let start = Position { line, column };
    let end = Position {
        line,
        column: column + 4,
    };
    Place {
        path: RelativePath::new(path).unwrap(),
        span: Span::new(start, end).unwrap(),
    }
}

#[test]
fn a_possible_violation_names_its_rule_and_counts_lines_and_columns_from_one() {
    let outcome = Outcome {
        id: "forbid:Shop.Reports>Shop.Checkout".to_owned(),
        kind: RuleKind::Forbid,
        violations: vec![Violation {
            from: QualifiedName::new("Shop.Reports.Run").unwrap(),
            to: QualifiedName::new("Shop.Checkout.Total").unwrap(),
            places: vec![
                place("Reports/Run.cs", 11, 4),
                place("Reports/Run.cs", 20, 0),
            ],
            old: false,
            ring: None,
        }],
    };
    let found = violations_of(&outcome);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rule, "forbid:Shop.Reports>Shop.Checkout");
    assert_eq!(found[0].kind, RULE_KIND_FORBID);
    assert_eq!(found[0].from, "Shop.Reports.Run");
    assert_eq!(found[0].to, "Shop.Checkout.Total");
    let lines: Vec<(u32, u32)> = found[0]
        .places
        .iter()
        .map(|one| (one.line, one.column))
        .collect();
    assert_eq!(lines, [(12, 5), (21, 1)]);
}
