//! The editor key as a credential (ADR 0261, decision 3): where it is accepted, where it is not,
//! and what each wrong case answers.
#![cfg(test)]

mod common;

use std::sync::atomic::Ordering;

use codeskimr_application::ports::EditorKeyStore;
use codeskimr_server::CommandApi;
use common::editors::{
    Editors, FlaggedProof, FlaggedSource, FlaggedToken, FlaggedWrite, paired_key, start,
};
use common::{Call, Reply, TOKEN};

const EDITOR_READ: &str = "/api/v1/commands/test.editor_read";

async fn call(editors: &Editors, path: &str, credential: &str) -> Reply {
    Call::post(path)
        .token(credential)
        .json("null")
        .send(&editors.server)
        .await
}

fn expect(reply: &Reply, status: u16, code: &str) {
    assert_eq!(reply.status, status, "{}", reply.body);
    assert_eq!(reply.code(), code, "{}", reply.body);
}

#[tokio::test]
async fn a_right_key_runs_a_command_with_the_flag() {
    let editors = start().await;
    let key = paired_key(&editors);
    let reply = call(&editors, EDITOR_READ, &key).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.json(), "structure");
    // The input reaches the command.
    let other = Call::post("/api/v1/commands/test.editor_other")
        .token(&key)
        .json("\"hello\"")
        .send(&editors.server)
        .await;
    assert_eq!(other.json(), "hello");
}

#[tokio::test]
async fn every_command_with_the_flag_needs_a_key_or_the_installation_token() {
    let editors = start().await;
    let key = paired_key(&editors);
    for (id, body) in [("test.editor_read", "null"), ("test.editor_other", "\"x\"")] {
        let path = format!("/api/v1/commands/{id}");
        let send = |credential: Option<&str>| {
            let call = Call::post(&path).json(body);
            match credential {
                Some(credential) => call.token(credential),
                None => call,
            }
            .send(&editors.server)
        };
        assert_eq!(send(Some(&key)).await.status, 200, "{id} with a key");
        assert_eq!(send(Some(TOKEN)).await.status, 200, "{id} with the token");
        expect(&send(None).await, 401, "API-401");
        expect(&send(Some("csk_wrong")).await, 401, "API-401");
        let wrong = format!("cske_{}", "0".repeat(64));
        expect(&send(Some(&wrong)).await, 401, "API-401");
    }
}

#[tokio::test]
async fn a_malformed_key_is_api_401_like_a_wrong_one() {
    let editors = start().await;
    let _ = paired_key(&editors);
    for text in [
        "cske_",
        "cske_abc",
        &format!("cske_{}", "A".repeat(64)),
        &format!("cske_{}", "a".repeat(65)),
        &format!("cske_{}", "g".repeat(64)),
    ] {
        expect(&call(&editors, EDITOR_READ, text).await, 401, "API-401");
    }
}

#[tokio::test]
async fn a_revoked_key_stops_with_the_next_request() {
    let editors = start().await;
    let key = paired_key(&editors);
    assert_eq!(call(&editors, EDITOR_READ, &key).await.status, 200);
    let id = editors.store.list().unwrap()[0].id;
    editors.store.revoke(id, editors.clock_now()).unwrap();
    expect(&call(&editors, EDITOR_READ, &key).await, 401, "API-401");
    // The installation token is not affected.
    assert_eq!(call(&editors, EDITOR_READ, TOKEN).await.status, 200);
}

#[tokio::test]
async fn a_right_key_on_any_other_command_is_api_201_like_an_unknown_command() {
    let editors = start().await;
    let key = paired_key(&editors);
    let others = [
        "test.plain_read",
        "test.source",
        "test.change",
        "editors.list",
        "editors.pairing_start",
        "editors.revoke",
        "test.does_not_exist",
    ];
    for id in others {
        let reply = call(&editors, &format!("/api/v1/commands/{id}"), &key).await;
        expect(&reply, 404, "API-201");
    }
    assert_eq!(editors.changes.load(Ordering::SeqCst), 0, "nothing ran");
}

#[tokio::test]
async fn a_wrong_key_on_any_command_is_api_401_whatever_the_command() {
    let editors = start().await;
    let wrong = format!("cske_{}", "1".repeat(64));
    for id in [
        "test.plain_read",
        "test.change",
        "editors.list",
        "test.nope",
    ] {
        let reply = call(&editors, &format!("/api/v1/commands/{id}"), &wrong).await;
        expect(&reply, 401, "API-401");
    }
}

#[tokio::test]
async fn the_key_is_no_credential_on_the_other_surfaces() {
    let editors = start().await;
    let key = paired_key(&editors);
    let bearer = |call: Call<'static>| call.token(&key);
    let surfaces = [
        bearer(Call::get("/api/v1/commands")),
        bearer(Call::get("/api/v1/events"))
            .header("Upgrade", "websocket")
            .header("Connection", "Upgrade")
            .header("Sec-WebSocket-Version", "13")
            .header("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ=="),
        bearer(Call::post("/mcp")).json("{}"),
        bearer(Call::post("/api/v1/session/launch-code")).json("null"),
        bearer(Call::get("/api/v1/session/launch-code")),
        bearer(Call::post("/api/v1/session/exchange")).json("{}"),
        bearer(Call::post("/api/v1/level2/confirm-window")).json("{}"),
        bearer(Call::get("/api/v1/ui-config")),
        bearer(Call::post("/api/v1/commands/test.editor_read/extra")).json("null"),
        bearer(Call::get("/api/v1/commands/test.editor_read")),
    ];
    for surface in surfaces {
        let reply = surface.send(&editors.server).await;
        expect(&reply, 401, "API-401");
    }
}

#[tokio::test]
async fn a_server_without_editor_keys_refuses_every_key() {
    use common::{owner, start_with};
    let plain = start_with(owner(), None, std::time::Duration::from_secs(60)).await;
    let key = format!("cske_{}", "2".repeat(64));
    let reply = Call::post("/api/v1/commands/test.echo")
        .token(&key)
        .json("\"x\"")
        .send(&plain)
        .await;
    expect(&reply, 401, "API-401");
}

#[tokio::test]
async fn the_last_use_is_noted_at_most_once_a_minute() {
    let editors = start().await;
    let key = paired_key(&editors);
    let id = editors.store.list().unwrap()[0].id.0;
    assert_eq!(editors.store.last_used(id), None);
    for _ in 0..5 {
        assert_eq!(call(&editors, EDITOR_READ, &key).await.status, 200);
    }
    assert_eq!(editors.store.touches.load(Ordering::SeqCst), 1);
    let first = editors.store.last_used(id).unwrap();
    editors.clock.advance(59);
    call(&editors, EDITOR_READ, &key).await;
    assert_eq!(editors.store.touches.load(Ordering::SeqCst), 1);
    editors.clock.advance(2);
    call(&editors, EDITOR_READ, &key).await;
    assert_eq!(editors.store.touches.load(Ordering::SeqCst), 2);
    assert_eq!(editors.store.last_used(id), Some(first + 61));
}

#[tokio::test]
async fn a_flagged_command_must_only_read_and_ask_for_nothing_else() {
    let mut api = CommandApi::new(std::sync::Arc::new({
        let mut registry = codeskimr_application::registry::Registry::new();
        registry.register(FlaggedWrite).unwrap();
        registry.register(FlaggedSource).unwrap();
        registry.register(FlaggedProof).unwrap();
        registry.register(FlaggedToken).unwrap();
        registry
    }));
    assert!(api.expose::<FlaggedWrite>().is_err(), "a write command");
    assert!(api.expose::<FlaggedSource>().is_err(), "a source command");
    assert!(api.expose::<FlaggedProof>().is_err(), "a command of the UI");
    assert!(
        api.expose::<FlaggedToken>().is_err(),
        "a command with a token"
    );
}

#[tokio::test]
async fn a_key_in_the_catalog_is_a_digest_and_the_key_is_not_in_it() {
    let editors = start().await;
    let key = paired_key(&editors);
    let held = editors.store.everything();
    assert!(!held.contains(&key));
    assert!(!held.contains(key.trim_start_matches("cske_")));
}
