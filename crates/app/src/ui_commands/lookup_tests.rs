//! `search.constants` and `search.similar` through the path the server takes: the answer of the
//! MCP tools, for a project the UI names.

use serde_json::json;

use super::tests::Fixture;

const SNIPPET: &str = "class Sample\n{\n    public int Total(int[] values)\n    {\n        var sum = 0;\n        foreach (var value in values)\n        {\n            if (value > 0)\n            {\n                sum += value;\n            }\n            else\n            {\n                sum -= 1;\n            }\n        }\n        return sum;\n    }\n}\n";

fn added(fixture: &Fixture) -> u64 {
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    scanned["project"].as_u64().unwrap()
}

#[test]
fn the_constants_are_asked_by_name_in_the_project_the_ui_names() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let answer = fixture
        .call(
            "search.constants",
            json!({ "project": project, "query": "calc" }),
        )
        .unwrap();
    assert!(answer["snapshot"]["id"].is_u64(), "{answer}");
    assert!(answer["constants"].is_array(), "{answer}");
    assert_eq!(answer["keys_searched"], true, "{answer}");
    let empty = fixture.call(
        "search.constants",
        json!({ "project": project, "query": " " }),
    );
    assert_eq!(empty, Err("MCP-101"));
    let unknown = fixture.call("search.constants", json!({ "project": 9999, "query": "a" }));
    assert_eq!(unknown, Err("MCP-201"));
}

#[test]
fn similar_code_is_asked_with_a_snippet_and_refuses_both_subjects_or_none() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let answer = fixture
        .call(
            "search.similar",
            json!({ "project": project, "snippet": SNIPPET, "language": "csharp" }),
        )
        .unwrap();
    assert!(answer["matches"].is_array(), "{answer}");
    assert!(answer["min_similarity_percent"].is_u64(), "{answer}");
    let none = fixture.call("search.similar", json!({ "project": project }));
    assert_eq!(none, Err("MCP-101"));
    let both = fixture.call(
        "search.similar",
        json!({ "project": project, "symbol": "1", "snippet": SNIPPET, "language": "csharp" }),
    );
    assert_eq!(both, Err("MCP-101"));
}
