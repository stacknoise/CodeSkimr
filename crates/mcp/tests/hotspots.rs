//! `get_hotspots` against fake ports (ADR 0194).

#[cfg(test)]
mod common;

use codeskimr_domain::Principal;
use codeskimr_mcp::HotspotsArgs;
use common::tools;

#[cfg(test)]
fn args() -> HotspotsArgs {
    HotspotsArgs {
        project: None,
        window: None,
        limit: Some(3),
        offset: None,
    }
}

#[test]
fn the_files_are_ranked_by_changes_times_complexity() {
    let answer = tools()
        .get_hotspots(&Principal::local_owner(), &args())
        .unwrap();
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 3);
    assert_eq!(files[0]["path"], "src/Order.cs");
    assert_eq!(files[0]["rank"], 1);
    assert_eq!(files[1]["path"], "src/Cart.cs");
    assert_eq!(files[2]["path"], "src/Invoice.cs");
    assert_eq!(files[2]["rank"], 3);
}

#[test]
fn the_trend_compares_with_the_start_of_the_window() {
    let answer = tools()
        .get_hotspots(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["files"][0]["trend"], "worse");
    assert_eq!(answer["files"][1]["trend"], "same");
    assert!(answer["files"][2]["trend"].is_null());
}

#[test]
fn the_answer_says_how_many_scans_it_rests_on() {
    let answer = tools()
        .get_hotspots(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["scans"], 10);
    assert_eq!(answer["enough"], true);
    assert_eq!(answer["change_limit"], 2);
    assert_eq!(answer["total"], 3);
}

#[test]
fn the_files_are_read_in_pages_and_keep_their_rank() {
    let page = HotspotsArgs {
        limit: Some(1),
        offset: Some(1),
        ..args()
    };
    let answer = tools()
        .get_hotspots(&Principal::local_owner(), &page)
        .unwrap();
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["rank"], 2);
    assert_eq!(answer["next_offset"], 2);
}
