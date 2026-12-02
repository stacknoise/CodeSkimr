//! The instructions for agents on the running app (ADR 0153, package 1): what only a person may
//! do is refused without the proof of the UI, a write without that proof is an agent's, and a
//! secret in a text is stored and logged nowhere.

use serde_json::{Value, json};

use crate::consts::URL_SCHEME;
use crate::mcp_http_tests::{rpc, send};
use crate::security_http_tests::{bearer, command_request, status};
use crate::security_tests::{
    CREDENTIAL_CANARY, assert_answers_clean, command, contains, files, folders, run,
};

/// The headers of a call from the UI of the same origin.
fn proof(url: &str, token: &str) -> Vec<String> {
    let address = url.trim_start_matches(URL_SCHEME);
    vec![
        bearer(token),
        format!("Origin: {URL_SCHEME}{address}"),
        "Sec-Fetch-Site: same-origin".to_owned(),
    ]
}

fn write_body(text: &str) -> Value {
    json!({
        "project": 1,
        "title": "Rule",
        "body": text,
        "scope": { "kind": "project" },
        "visibility": "project"
    })
}

/// What only a person decides, with the token but without the proof of the UI.
fn refused_without_proof(url: &str, token: &str) -> Vec<String> {
    let decide = json!({ "project": 1, "id": 1, "revision": 1 });
    let calls = [
        ("instructions.approve", decide.clone()),
        ("instructions.reject", decide.clone()),
        ("instructions.delete", json!({ "project": 1, "id": 1 })),
        (
            "instructions.settings_set",
            json!({ "project": 1, "agent_write": "direct" }),
        ),
    ];
    let cross_site = [
        bearer(token),
        "Sec-Fetch-Site: cross-site".to_owned(),
        format!("Origin: {URL_SCHEME}{}", url.trim_start_matches(URL_SCHEME)),
    ];
    let mut answers = Vec::new();
    for (id, body) in &calls {
        for headers in [vec![bearer(token)], cross_site.to_vec(), Vec::new()] {
            let answer = command_request(url, id, &headers, body);
            assert!(
                [401, 403].contains(&status(&answer)),
                "{id}, {headers:?}: {answer}"
            );
            answers.push(answer);
        }
    }
    answers
}

/// The reads of the instructions need the token like the commands that serve source text.
fn reads_need_the_token(url: &str, token: &str) {
    let calls = [
        ("instructions.list", json!({ "project": 1 })),
        ("instructions.get", json!({ "project": 1, "id": 1 })),
        ("instructions.settings_get", json!({ "project": 1 })),
    ];
    for (id, body) in &calls {
        for headers in [Vec::new(), vec![bearer("csk_wrong")]] {
            let answer = command_request(url, id, &headers, body);
            assert_eq!(status(&answer), 401, "{id}: {answer}");
            assert!(answer.contains("API-401"), "{id}");
        }
        let answer = command_request(url, id, &[bearer(token)], body);
        assert_ne!(status(&answer), 401, "{id}: {answer}");
    }
}

/// A call of an agent over MCP with the canary in its text, with the log at `params_full`.
fn agent_over_mcp(url: &str, token: &str) -> Vec<String> {
    let level = json!({ "level": "params_full" });
    let set = command_request(url, "mcp_log.settings_set", &proof(url, token), &level);
    assert_eq!(status(&set), 200, "{set}");
    let call = json!({
        "name": "write_instruction",
        "arguments": {
            "project": 1,
            "title": format!("key {CREDENTIAL_CANARY}"),
            "body": format!("token {CREDENTIAL_CANARY}"),
            "reason": CREDENTIAL_CANARY,
            "scope": { "kind": "folder", "name": CREDENTIAL_CANARY },
            "visibility": "own"
        }
    });
    let reply = send(
        url,
        ("POST", "/mcp"),
        Some(token),
        Some(&rpc(1, "tools/call", &call)),
    )
    .1;
    vec![
        reply,
        command(url, Some(token), "mcp_log.list", &json!({})),
        command(url, Some(token), "mcp_log.export", &json!({})),
    ]
}

fn traffic(source: String) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
    move |url, token| {
        let mut answers = vec![command(
            url,
            Some(token),
            "projects.add",
            &json!({ "source": source }),
        )];
        answers.extend(refused_without_proof(url, token));
        reads_need_the_token(url, token);
        let set = json!({ "project": 1, "agent_write": "proposal" });
        let allowed = command_request(url, "instructions.settings_set", &proof(url, token), &set);
        assert_eq!(status(&allowed), 200, "{allowed}");
        // Without the proof the write is the write of an agent, whatever the body claims.
        let secret = format!("use {CREDENTIAL_CANARY} to log in");
        let plain = [bearer(token)];
        let written = command_request(url, "instructions.write", &plain, &write_body(&secret));
        assert_eq!(status(&written), 200, "{written}");
        assert!(written.contains("\"origin\":\"agent\""), "{written}");
        assert!(written.contains("\"status\":\"proposed\""), "{written}");
        assert!(written.contains("\"redacted\":true"), "{written}");
        let mut forged = write_body("text");
        forged["origin"] = json!("person");
        let refused = command_request(url, "instructions.write", &plain, &forged);
        assert_ne!(status(&refused), 200, "{refused}");
        let by_person = command_request(
            url,
            "instructions.write",
            &proof(url, token),
            &write_body("Use tabs."),
        );
        assert!(by_person.contains("\"origin\":\"person\""), "{by_person}");
        answers.extend([allowed, written, refused, by_person]);
        answers.push(command_request(
            url,
            "instructions.list",
            &plain,
            &json!({ "project": 1 }),
        ));
        answers.extend(agent_over_mcp(url, token));
        answers
    }
}

#[test]
fn the_instructions_keep_the_rules_of_the_proof_and_hold_no_secret() {
    let folders = folders();
    let outcome = run(&folders, traffic(folders.project.display().to_string()));
    assert!(outcome.answers.iter().any(|a| a.contains("API-402")));
    assert_answers_clean(&outcome.answers, &[CREDENTIAL_CANARY, &outcome.token]);
    for (path, bytes) in files(folders.data.path()) {
        assert!(
            !contains(&bytes, CREDENTIAL_CANARY),
            "secret in {}",
            path.display()
        );
    }
}
