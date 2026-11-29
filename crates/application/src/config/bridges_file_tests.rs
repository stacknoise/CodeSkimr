//! Writing bridge rules into a project file.

use super::with_bridges;
use crate::config::{
    BridgeKind, BridgeRule, BridgeSide, Bridges, Config, ConfigLayer, LayerSource,
};

fn side(symbol: &str) -> BridgeSide {
    BridgeSide {
        symbols: vec![symbol.to_owned()],
        ..BridgeSide::default()
    }
}

fn rule(name: &str) -> BridgeRule {
    BridgeRule {
        name: name.to_owned(),
        kind: BridgeKind::Route,
        contract: "GET /orders".to_owned(),
        provider: side("Api.Orders.*"),
        consumer: side("web.orders.*"),
        reason: Some("the shop reads orders".to_owned()),
    }
}

fn read(text: &str) -> Bridges {
    let layer = ConfigLayer::parse(LayerSource::Project, text).unwrap();
    Config::resolve(&[layer]).unwrap().bridges
}

#[test]
fn rules_are_written_at_the_end_and_read_back() {
    let text = "# mine\n[keys]\nmax_files = 100\n";
    let written = with_bridges(text, Some(50), &[rule("orders")]).unwrap();
    assert!(written.starts_with("# mine\n[keys]\nmax_files = 100"));
    let bridges = read(&written);
    assert_eq!(bridges.max_links, 50);
    assert_eq!(bridges.rule, vec![rule("orders")]);
}

#[test]
fn old_bridges_are_replaced_and_other_tables_stay() {
    let first = with_bridges(
        "[[layers]]\nname = \"x\"\nnamespaces = [\"X\"]\n",
        None,
        &[rule("a")],
    )
    .unwrap();
    let second = with_bridges(&first, None, &[rule("b"), rule("c")]).unwrap();
    assert!(second.contains("[[layers]]"));
    let names: Vec<_> = read(&second).rule.into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["b", "c"]);
    let none = with_bridges(&second, None, &[]).unwrap();
    assert!(!none.contains("bridges"));
    assert!(none.contains("[[layers]]"));
}

#[test]
fn invalid_rules_and_files_that_are_no_toml_are_refused() {
    assert!(with_bridges("", None, &[rule("a"), rule("a")]).is_err());
    let mut open = rule("open");
    open.consumer = BridgeSide::default();
    assert!(with_bridges("", None, &[open]).is_err());
    assert!(with_bridges("[keys", None, &[]).is_err());
}
