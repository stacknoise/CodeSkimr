//! The layer editor commands through the same path the server takes (ADR 0065).

use std::fs;
use std::num::NonZeroU32;

use codeskimr_codes::Coded;
use codeskimr_domain::{Project, ProjectId};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use super::tests::Fixture;
use crate::source_arg::classify;

const PROJECT_FILE: &str = ".codeskimr.toml";

/// A scanned project whose project file holds `text`, and the path of that file.
fn scanned_with_file(text: &str) -> (Fixture, u64, std::path::PathBuf) {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let path = fixture.root.path().join("app").join(PROJECT_FILE);
    fs::write(&path, text).unwrap();
    (fixture, project, path)
}

fn demo_layer() -> Value {
    json!([{ "name": "calculation", "namespaces": ["Demo"] }])
}

#[test]
fn the_namespaces_of_the_scan_are_offered_without_a_layer() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["scanned"], true);
    assert_eq!(shown["layers"], json!([]));
    assert_eq!(
        shown["namespaces"],
        json!([{ "name": "Demo", "types": 1, "layer": null }])
    );
}

#[test]
fn saved_layers_reach_the_file_and_apply_with_the_next_scan() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let input = json!({ "project": project, "layers": demo_layer() });
    assert_eq!(
        fixture.call("layers.set", input),
        Ok(json!({ "layers": 1 }))
    );
    let file = fs::read_to_string(fixture.root.path().join("app").join(PROJECT_FILE)).unwrap();
    assert!(file.contains("[[layers]]") && file.contains("calculation"));
    fixture
        .call("projects.rescan", json!({ "project": project }))
        .unwrap();
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["layers"], demo_layer());
    assert_eq!(shown["namespaces"][0]["layer"], "calculation");
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    assert_eq!(outline["layers"][0]["name"], "calculation");
}

#[test]
fn the_level_of_a_layer_is_written_and_shown_again() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let layers = json!([
        { "name": "calculation", "namespaces": ["Demo"], "level": 2 },
        { "name": "web", "namespaces": ["Web"], "level": "side" },
        { "name": "plain", "namespaces": ["Plain"] }
    ]);
    let input = json!({ "project": project, "layers": layers });
    assert_eq!(
        fixture.call("layers.set", input),
        Ok(json!({ "layers": 3 }))
    );
    let file = fs::read_to_string(fixture.root.path().join("app").join(PROJECT_FILE)).unwrap();
    assert!(file.contains("level = 2") && file.contains("level = \"side\""));
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["layers"], layers);
}

#[test]
fn a_layer_level_of_zero_is_refused_and_the_file_stays() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let layers = json!([{ "name": "calculation", "namespaces": ["Demo"], "level": 0 }]);
    let input = json!({ "project": project, "layers": layers });
    assert_eq!(fixture.call("layers.set", input), Err("CFG-101"));
    assert!(!fixture.root.path().join("app").join(PROJECT_FILE).exists());
}

#[test]
fn invalid_layers_leave_the_file_alone() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let twice = json!([
        { "name": "a", "namespaces": ["Demo"] },
        { "name": "a", "namespaces": ["Other"] },
    ]);
    let shared = json!([
        { "name": "a", "namespaces": ["Demo"] },
        { "name": "b", "namespaces": ["Other", "Demo"] },
    ]);
    for layers in [twice, shared, json!([{ "name": "a", "namespaces": [] }])] {
        let input = json!({ "project": project, "layers": layers });
        assert_eq!(fixture.call("layers.set", input), Err("CFG-101"));
    }
    assert!(!fixture.root.path().join("app").join(PROJECT_FILE).exists());
}

#[test]
fn a_file_that_is_not_toml_is_not_touched() {
    let (fixture, project, path) = scanned_with_file("[broken");
    let input = json!({ "project": project, "layers": demo_layer() });
    assert_eq!(fixture.call("layers.set", input), Err("CFG-102"));
    assert_eq!(fs::read_to_string(path).unwrap(), "[broken");
}

#[test]
fn a_git_project_writes_its_local_project_file() {
    let fixture = Fixture::installed(None);
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    let spec = classify("https://example.org/team/repo.git", None).unwrap();
    let project = Project {
        id: ProjectId::new(1),
        name: spec.name,
        source: spec.source,
        layers: Vec::new(),
    };
    store.save_project(&project).unwrap();
    let shown = fixture.call("layers.get", json!({ "project": 1 })).unwrap();
    assert_eq!(shown["scanned"], false);
    let input = json!({ "project": 1, "layers": demo_layer() });
    fixture.call("layers.set", input).unwrap();
    let local = fixture
        .locations
        .data_dir
        .join("project-files/1")
        .join(PROJECT_FILE);
    assert!(fs::read_to_string(local).unwrap().contains("[[layers]]"));
    let again = fixture.call("layers.get", json!({ "project": 1 })).unwrap();
    assert_eq!(again["layers"].as_array().unwrap().len(), 1);
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    assert_eq!(
        fixture.call("layers.get", json!({ "project": 99 })),
        Err("PRJ-201")
    );
}

#[test]
fn a_result_over_the_size_limit_is_refused_and_the_file_stays() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let path = fixture.root.path().join("app").join(PROJECT_FILE);
    let before = format!("# {}\n", "x".repeat(1_048_000));
    fs::write(&path, &before).unwrap();
    let layers = json!([{ "name": "big", "namespaces": ["n".repeat(2_000)] }]);
    let input = json!({ "project": project, "layers": layers });
    assert_eq!(fixture.call("layers.set", input), Err("CFG-101"));
    assert_eq!(fs::read_to_string(path).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn a_link_as_project_file_is_not_read_and_not_replaced() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let target = fixture.root.path().join("elsewhere.toml");
    fs::write(&target, "").unwrap();
    let path = fixture.root.path().join("app").join(PROJECT_FILE);
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let input = json!({ "project": project, "layers": demo_layer() });
    assert_eq!(fixture.call("layers.set", input), Err("CFG-102"));
    assert!(
        fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[cfg(unix)]
#[test]
fn the_mode_of_the_old_file_is_kept() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let path = fixture.root.path().join("app").join(PROJECT_FILE);
    fs::write(&path, "").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let input = json!({ "project": project, "layers": demo_layer() });
    fixture.call("layers.set", input).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_file_that_cannot_be_written_is_cfg_104_and_leaves_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-folder").join(PROJECT_FILE);
    let failure = super::layers::write_project_file(&path, "text").unwrap_err();
    assert_eq!(failure.code().entry().id, "CFG-104");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn edits_of_the_project_file_at_the_same_time_do_not_lose_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".codeskimr.toml");
    std::thread::scope(|scope| {
        for n in 0..8 {
            let path = &path;
            scope.spawn(move || {
                super::layers::update_project_file(path, |text| {
                    Ok((format!("{text}# edit {n}\n"), ()))
                })
                .unwrap();
            });
        }
    });
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 8, "{text}");
}

#[test]
fn layers_of_a_file_that_changed_since_they_were_shown_are_refused() {
    let (fixture, project, path) = scanned_with_file("");
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    fs::write(&path, "# by hand\n").unwrap();
    let input = json!({
        "project": project,
        "layers": demo_layer(),
        "file_version": shown["file_version"],
    });
    assert_eq!(fixture.call("layers.set", input), Err("CFG-106"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "# by hand\n");
}

#[test]
fn layers_shown_come_from_the_file_as_it_is_now_not_from_the_scan() {
    let (fixture, project, _) =
        scanned_with_file("[[layers]]\nname = \"by_hand\"\nnamespaces = [\"Demo\"]\n");
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["layers"][0]["name"], "by_hand");
}

const BASE_CODE: &str =
    "namespace Shop.Base;\n\npublic class Money\n{\n    public int Cents() { return 100; }\n}\n";
const SALES_CODE: &str = "using Shop.Base;\n\nnamespace Shop.Sales;\n\npublic class Till\n{\n    public int Take() { Money money = new Money(); return money.Cents(); }\n}\n";

/// A project with two namespaces, the second of which uses the first, and its id.
fn two_namespaces() -> (Fixture, u64) {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    fs::write(app.join("Money.cs"), BASE_CODE).unwrap();
    fs::write(app.join("Till.cs"), SALES_CODE).unwrap();
    let project = super::tests::added(&fixture);
    (fixture, project)
}

#[test]
fn a_suggestion_puts_the_namespace_that_is_used_in_the_lower_layer() {
    let (fixture, project) = two_namespaces();
    let found = fixture
        .call("layers.suggest", json!({ "project": project }))
        .unwrap();
    assert_eq!(found["layers"][0]["name"], "layer-1");
    assert_eq!(found["layers"][0]["namespaces"], json!(["Shop.Base"]));
    assert_eq!(found["layers"][0]["may_use"], json!([]));
    assert_eq!(found["layers"][1]["namespaces"], json!(["Shop.Sales"]));
    assert_eq!(found["layers"][1]["may_use"], json!(["layer-1"]));
    assert_eq!(found["back_references"], json!([]));
    let text = found["toml"].as_str().unwrap();
    assert!(text.contains("name = \"layer-2\"") && text.contains("may_use = [\"layer-1\"]"));
}

#[test]
fn a_suggestion_stores_nothing() {
    let (fixture, project) = two_namespaces();
    fixture
        .call("layers.suggest", json!({ "project": project }))
        .unwrap();
    let shown = fixture
        .call("layers.get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["layers"], json!([]));
    assert!(!fixture.root.path().join("app").join(PROJECT_FILE).exists());
}

#[test]
fn a_project_without_a_scan_has_nothing_to_suggest() {
    let fixture = Fixture::installed(None);
    fixture.registered(7);
    let found = fixture
        .call("layers.suggest", json!({ "project": 7 }))
        .unwrap();
    assert_eq!(found["layers"], json!([]));
    assert_eq!(found["snapshot"], Value::Null);
}

#[test]
fn layers_written_with_may_use_keep_exactly_that_list() {
    let (fixture, project) = two_namespaces();
    let found = fixture
        .call("layers.suggest", json!({ "project": project }))
        .unwrap();
    let input = json!({ "project": project, "layers": found["layers"] });
    assert_eq!(
        fixture.call("layers.set", input),
        Ok(json!({ "layers": 2 }))
    );
    let file = fs::read_to_string(fixture.root.path().join("app").join(PROJECT_FILE)).unwrap();
    assert!(file.contains("may_use = []") && file.contains("may_use = [\"layer-1\"]"));
}
