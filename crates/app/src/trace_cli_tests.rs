//! `codeskimr trace` over the demo project (ADR 0311): the file with the trace is read, the
//! frames are mapped onto the newest snapshot and a file that cannot be read is refused.

use codeskimr_cli::{QueryAction, QueryTarget, TraceQuery};
use codeskimr_codes::ErrorCode;

use crate::query_cli_tests::World;

const TRACE: &str = "System.Exception: boom\n   at Demo.Target.Do(Int32 x) in /build/src/Target.cs:line 6\n   at System.Linq.Enumerable.First[T](IEnumerable`1 source)\n   at Demo.Nowhere.Missing()\n";

fn trace(file: &str, scan: Option<u64>, json: bool) -> QueryAction {
    QueryAction::Trace(TraceQuery {
        target: QueryTarget {
            project: None,
            json,
        },
        file: file.to_owned(),
        scan,
        language: None,
    })
}

fn trace_file(world: &World) -> String {
    let path = world.folder.join("trace.txt");
    std::fs::write(&path, TRACE).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn a_trace_file_is_mapped_in_json_and_text() {
    let world = World::new();
    let file = trace_file(&world);
    let answer = world.json(&trace(&file, None, true));
    assert_eq!(answer["language"], "csharp");
    let frames = answer["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0]["status"], "sure");
    assert_eq!(frames[0]["symbol"]["name"], "Demo.Target.Do");
    assert_eq!(frames[1]["status"], "outside");
    assert_eq!(frames[2]["status"], "not_found");
    let text = world.run(&trace(&file, None, false), "en").unwrap();
    assert!(text.contains("Stack trace (csharp), 3 frames"), "{text}");
    assert!(
        text.contains("0: sure: Demo.Target.Do (Target.cs, lines 5-8)"),
        "{text}"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_refused_with_its_code() {
    let world = World::new();
    let missing = world.folder.join("nothing.txt");
    let action = trace(&missing.to_string_lossy(), None, true);
    assert_eq!(
        world.run(&action, "en").err().unwrap().code(),
        ErrorCode::StackTraceInputUnreadable
    );
}

#[test]
fn a_scan_number_that_does_not_exist_is_refused() {
    let world = World::new();
    let file = trace_file(&world);
    let action = trace(&file, Some(9999), true);
    assert_eq!(
        world.run(&action, "en").err().unwrap().code(),
        ErrorCode::ToolArgumentsInvalid
    );
}

#[test]
fn a_file_over_the_limit_is_read_only_up_to_it_and_the_answer_says_it_was_cut() {
    let world = World::new();
    let filler = format!("{}\n", "x".repeat(2_000));
    let text = format!("{TRACE}{}", filler.repeat(140));
    assert!(text.len() > codeskimr_domain::MAX_TRACE_BYTES);
    let path = world.folder.join("long-trace.txt");
    std::fs::write(&path, text).unwrap();
    let answer = world.json(&trace(&path.to_string_lossy(), None, true));
    assert_eq!(answer["cut"], true);
    assert_eq!(answer["frames"].as_array().unwrap().len(), 3);
}
