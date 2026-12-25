//! `codeskimr similar` and `constants` over a real, scanned project.

use codeskimr_cli::{ConstantsQuery, QueryAction, QueryTarget, SimilarQuery};
use serde_json::Value;

use crate::query_cli_tests::World;

const FUNCTION: &str = "Demo.Target.Do";

fn json_target() -> QueryTarget {
    QueryTarget {
        project: None,
        json: true,
    }
}

fn similar(symbol: Option<&str>, file: Option<String>) -> QueryAction {
    QueryAction::Similar(SimilarQuery {
        language: file.as_ref().map(|_| "csharp".to_owned()),
        symbol: symbol.map(str::to_owned),
        file,
        min_similarity: Some(1),
        limit: None,
        offset: None,
        target: json_target(),
    })
}

#[test]
fn constants_answers_like_its_tool_with_schema_and_staleness() {
    let world = World::new();
    let answer = world.json(&QueryAction::Constants(ConstantsQuery {
        query: "Do".to_owned(),
        limit: None,
        offset: None,
        target: json_target(),
    }));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["stale"], false);
    assert!(answer["constants"].is_array());
    assert_eq!(answer["keys_searched"], true);
}

const SNIPPET: &str = "class Sample\n{\n    public int Total(int[] values)\n    {\n        var sum = 0;\n        foreach (var value in values)\n        {\n            if (value > 0)\n            {\n                sum += value;\n            }\n            else\n            {\n                sum -= 1;\n            }\n        }\n        return sum;\n    }\n}\n";

#[test]
fn similar_compares_the_code_of_a_file_and_says_when_a_symbol_has_no_fingerprints() {
    let world = World::new();
    let file = world.folder.join("Snippet.cs");
    std::fs::write(&file, SNIPPET).unwrap();
    let answer = world.json(&similar(None, Some(file.display().to_string())));
    assert_eq!(answer["schema"], 1);
    assert!(answer["matches"].is_array());
    // The function of the project is too small to have fingerprints.
    let failure = world.run(&similar(Some(FUNCTION), None), "en").unwrap_err();
    assert_eq!(failure.code().id(), "MCP-101");
}

#[test]
fn a_file_that_cannot_be_read_is_an_invalid_argument_with_its_code() {
    let world = World::new();
    let missing = world.folder.join("missing.cs").display().to_string();
    let failure = world.run(&similar(None, Some(missing)), "en").unwrap_err();
    assert_eq!(failure.code().id(), "MCP-101");
    let report: Value = serde_json::from_str(&failure.json()).unwrap();
    assert_eq!(report["error"]["params"]["detail"], "file");
}
