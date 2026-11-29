//! The sign-in commands through the same path the server takes. The flow itself is tested in
//! `login_jobs` against a scripted platform; here the input is checked before anything is sent.

use serde_json::{Value, json};

use super::tests::Fixture;

fn start(fixture: &Fixture, input: Value) -> Result<Value, &'static str> {
    fixture.call("credentials.login_start", input)
}

fn input(id: &str, client_id: &str, host: &Value) -> Value {
    json!({ "id": id, "provider": "gitlab", "client_id": client_id, "host": host })
}

#[test]
fn a_start_with_a_bad_input_is_refused_before_any_request() {
    let fixture = Fixture::installed(None);
    let refused = [
        input("installation-token", "app", &json!(null)),
        input("work.refresh", "app", &json!(null)),
        input("", "app", &json!(null)),
        input("work", "  ", &json!(null)),
        input("work", "app", &json!("http://127.0.0.1:9")),
        input("work", "app", &json!("ftp://git.example.com")),
        json!({ "id": "work", "provider": "bitbucket", "client_id": "app" }),
    ];
    for bad in refused {
        assert_eq!(start(&fixture, bad.clone()), Err("API-101"), "{bad}");
    }
    assert_eq!(
        fixture.call("credentials.login_list", Value::Null),
        Ok(json!([]))
    );
}

#[test]
fn an_unreachable_platform_ends_in_the_sign_in_error_and_leaves_no_row() {
    let fixture = Fixture::installed(None);
    // Nothing listens on the discard port; the host is HTTPS, so it passes the check.
    let down = start(
        &fixture,
        input("work", "app", &json!("https://127.0.0.1:9")),
    );
    assert_eq!(down, Err("NET-601"));
    assert_eq!(
        fixture.call("credentials.login_list", Value::Null),
        Ok(json!([]))
    );
}

#[test]
fn cancelling_a_name_that_has_no_sign_in_is_not_an_error() {
    let fixture = Fixture::installed(None);
    let gone = fixture.call("credentials.login_cancel", json!({ "id": "work" }));
    assert_eq!(gone, Ok(json!({ "id": "work" })));
    let reserved = fixture.call(
        "credentials.login_cancel",
        json!({ "id": "installation-token" }),
    );
    assert_eq!(reserved, Err("API-101"));
}
