//! `POST /api/v1/editors/pair` (ADR 0261, decision 4): every step of the order has its own
//! refusal, a code is used once, and wrong codes pause the pairing for the whole installation.
#![cfg(test)]

mod common;

use std::sync::atomic::Ordering;

use codeskimr_application::ports::{EditorKeyStore, PairingState};
use common::editors::{
    Editors, MemoryKeys, START, TestClock, expect, paired_key, start, start_from, start_over,
};
use common::{Call, Reply};

const PATH: &str = "/api/v1/editors/pair";

fn body(code: &str) -> String {
    format!("{{\"code\":\"{code}\",\"name\":\"laptop\",\"kind\":\"vscode\"}}")
}

fn pair_call(code: &str) -> Call<'static> {
    Call::post(PATH).json(&body(code))
}

fn new_code(editors: &Editors) -> String {
    editors.desk.start().unwrap().code.to_string()
}

fn nothing_was_paired(editors: &Editors, reply: &Reply, status: u16, code: &str) {
    expect(reply, status, code);
    assert!(editors.store.list().unwrap().is_empty(), "a key was made");
}

#[tokio::test]
async fn the_right_code_gives_a_key_once_and_the_key_works() {
    let editors = start().await;
    let code = new_code(&editors);
    let reply = pair_call(&code).send(&editors.server).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    let answer = reply.json();
    let key = answer["key"].as_str().unwrap();
    assert!(key.starts_with("cske_"));
    assert_eq!(key.len(), 5 + 64);
    assert!(key[5..].chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    assert_eq!(answer["id"], 1);
    let listed = editors.store.list().unwrap();
    assert_eq!(
        (listed[0].name.as_str(), listed[0].kind.label()),
        ("laptop", "vscode")
    );
    let run = Call::post("/api/v1/commands/test.editor_read")
        .token(key)
        .json("null")
        .send(&editors.server)
        .await;
    assert_eq!(run.status, 200);
    // The code is used up.
    expect(
        &pair_call(&code).send(&editors.server).await,
        401,
        "EDT-401",
    );
    // The lower case of a code is the same code, as typed on a phone.
    let again = new_code(&editors);
    let reply = pair_call(&again.to_ascii_lowercase())
        .send(&editors.server)
        .await;
    assert_eq!(reply.status, 200, "{}", reply.body);
}

#[tokio::test]
async fn a_foreign_host_or_origin_gets_api_402() {
    let editors = start().await;
    let code = new_code(&editors);
    let origin_of = |host: &str| format!("http://{host}");
    let own = origin_of(&editors.server.address.to_string());
    for call in [
        pair_call(&code).host("evil.example"),
        pair_call(&code).header("Origin", &origin_of("evil.example")),
        pair_call(&code).header("Origin", "null"),
        // A page of this server is no editor either: an editor sends no `Sec-Fetch-Site`.
        pair_call(&code)
            .header("Origin", &own)
            .header("Sec-Fetch-Site", "same-origin"),
    ] {
        nothing_was_paired(&editors, &call.send(&editors.server).await, 403, "API-402");
    }
}

#[tokio::test]
async fn sec_fetch_site_may_be_missing_or_none_and_nothing_else() {
    let editors = start().await;
    for site in ["cross-site", "same-site", "same-origin", "bogus", ""] {
        let call = pair_call("AAAAAAAA").header("Sec-Fetch-Site", site);
        expect(&call.send(&editors.server).await, 403, "API-402");
    }
    let code = new_code(&editors);
    let ok = pair_call(&code).header("Sec-Fetch-Site", "none");
    assert_eq!(ok.send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_body_that_is_not_json_gets_api_101_and_a_big_one_api_501() {
    let editors = start().await;
    let code = new_code(&editors);
    for media in [
        "text/plain",
        "application/x-www-form-urlencoded",
        "multipart/form-data",
    ] {
        let call = Call::post(PATH).raw(media, body(&code).as_bytes());
        nothing_was_paired(&editors, &call.send(&editors.server).await, 400, "API-101");
    }
    let big = format!(
        "{{\"code\":\"{code}\",\"name\":\"{}\",\"kind\":\"vscode\"}}",
        "x".repeat(1100)
    );
    let reply = Call::post(PATH).json(&big).send(&editors.server).await;
    nothing_was_paired(&editors, &reply, 413, "API-501");
    // The refused requests did not touch the valid code.
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_peer_that_is_not_127_0_0_1_gets_sec_403() {
    for peer in [
        "[::1]:50000",
        "10.0.0.5:50000",
        "192.168.1.2:1",
        "[::ffff:127.0.0.1]:1",
    ] {
        let editors = start_from(peer).await;
        let code = new_code(&editors);
        let reply = pair_call(&code).send(&editors.server).await;
        nothing_was_paired(&editors, &reply, 403, "SEC-403");
    }
    let editors = start_from("127.0.0.1:50000").await;
    let code = new_code(&editors);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_bad_name_or_kind_gets_api_101_and_does_not_count_as_a_wrong_code() {
    let editors = start().await;
    let code = new_code(&editors);
    let long = "n".repeat(65);
    let bodies = [
        format!("{{\"code\":\"{code}\",\"name\":\"\",\"kind\":\"vscode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"   \",\"kind\":\"vscode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"{long}\",\"kind\":\"vscode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"a\\nb\",\"kind\":\"vscode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"a\\u202eb\",\"kind\":\"vscode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"ok\",\"kind\":\"emacs\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"ok\",\"kind\":\"VSCode\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"ok\"}}"),
        format!("{{\"code\":\"{code}\",\"name\":\"ok\",\"kind\":\"vscode\",\"extra\":1}}"),
        "[]".to_owned(),
        "{".to_owned(),
        String::new(),
    ];
    for text in bodies {
        let reply = Call::post(PATH).json(&text).send(&editors.server).await;
        nothing_was_paired(&editors, &reply, 400, "API-101");
    }
    // 64 characters are fine, and the valid code was never touched.
    let fits = format!(
        "{{\"code\":\"{code}\",\"name\":\"{}\",\"kind\":\"visualstudio\"}}",
        "ä".repeat(64)
    );
    assert_eq!(
        Call::post(PATH)
            .json(&fits)
            .send(&editors.server)
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn two_requests_with_one_code_have_one_winner() {
    let editors = start().await;
    let code = new_code(&editors);
    let replies = futures_join(&editors, &code, 3).await;
    let won = replies.iter().filter(|reply| reply.status == 200).count();
    assert_eq!(won, 1, "{replies:?}");
    for lost in replies.iter().filter(|reply| reply.status != 200) {
        expect(lost, 401, "EDT-401");
    }
    assert_eq!(editors.store.list().unwrap().len(), 1);
}

async fn futures_join(editors: &Editors, code: &str, count: usize) -> Vec<Reply> {
    let mut tasks = Vec::new();
    for _ in 0..count {
        let server = common::Running {
            address: editors.server.address,
            wipes: editors.server.wipes.clone(),
            events: editors.server.events.clone(),
        };
        let code = code.to_owned();
        tasks.push(tokio::spawn(
            async move { pair_call(&code).send(&server).await },
        ));
    }
    let mut replies = Vec::new();
    for task in tasks {
        replies.push(task.await.unwrap());
    }
    replies
}

#[tokio::test]
async fn a_wrong_used_expired_or_voided_code_is_edt_401_and_all_look_alike() {
    let editors = start().await;
    // Wrong, and of a form that cannot be a code.
    new_code(&editors);
    let wrong = pair_call("22222222").send(&editors.server).await;
    expect(&wrong, 401, "EDT-401");
    expect(&pair_call("x").send(&editors.server).await, 401, "EDT-401");
    // Used.
    let used = new_code(&editors);
    assert_eq!(pair_call(&used).send(&editors.server).await.status, 200);
    let used_again = pair_call(&used).send(&editors.server).await;
    assert_eq!(
        (used_again.status, used_again.body.as_str()),
        (401, wrong.body.as_str())
    );
    // Expired: 120 seconds.
    let late = new_code(&editors);
    editors.clock.advance(119);
    let still = new_code(&editors);
    editors.clock.advance(121);
    let expired = pair_call(&still).send(&editors.server).await;
    assert_eq!(
        (expired.status, expired.body.as_str()),
        (401, wrong.body.as_str())
    );
    let _ = late;
    // Voided by a newer code (ten minutes later, so the wrong codes above are out of the window).
    editors.clock.advance(601);
    let old = new_code(&editors);
    let newer = new_code(&editors);
    let voided = pair_call(&old).send(&editors.server).await;
    assert_eq!(
        (voided.status, voided.body.as_str()),
        (401, wrong.body.as_str())
    );
    // The wrong code did not void the valid one.
    assert_eq!(pair_call(&newer).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_code_lives_for_120_seconds() {
    let editors = start().await;
    let code = new_code(&editors);
    editors.clock.advance(119);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
    let second = new_code(&editors);
    editors.clock.advance(120);
    expect(
        &pair_call(&second).send(&editors.server).await,
        401,
        "EDT-401",
    );
}

#[tokio::test]
async fn five_wrong_codes_pause_the_pairing_for_ten_minutes_and_void_the_valid_code() {
    let editors = start().await;
    let code = new_code(&editors);
    for _ in 0..5 {
        expect(
            &pair_call("22222222").send(&editors.server).await,
            401,
            "EDT-401",
        );
    }
    // The valid code is void now, and the answer is the pause, with the time to wait.
    let paused = pair_call(&code).send(&editors.server).await;
    expect(&paused, 429, "EDT-201");
    assert_eq!(paused.header("retry-after"), Some("600"));
    editors.clock.advance(100);
    let later = pair_call(&code).send(&editors.server).await;
    assert_eq!(later.header("retry-after"), Some("500"));
    // Also starting a pairing waits.
    assert!(editors.desk.start().is_err());
    // After the pause a new code works, the old one stays void.
    editors.clock.advance(500);
    expect(
        &pair_call(&code).send(&editors.server).await,
        401,
        "EDT-401",
    );
    let fresh = new_code(&editors);
    assert_eq!(pair_call(&fresh).send(&editors.server).await.status, 200);
    assert_eq!(editors.store.list().unwrap().len(), 1);
}

/// Four codes that are wrong; they do not pause the pairing yet.
async fn four_wrong_codes(editors: &Editors) {
    for _ in 0..4 {
        expect(
            &pair_call("22222222").send(&editors.server).await,
            401,
            "EDT-401",
        );
    }
}

#[tokio::test]
async fn four_wrong_codes_do_not_pause_and_old_ones_fall_out_of_the_window() {
    let editors = start().await;
    four_wrong_codes(&editors).await;
    let code = new_code(&editors);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
    // Four more after ten minutes: the first four are out of the window.
    editors.clock.advance(601);
    four_wrong_codes(&editors).await;
    let code = new_code(&editors);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn the_wrong_codes_are_counted_for_the_installation_not_for_a_caller() {
    let editors = start().await;
    // Different names, kinds and headers: one counter.
    for index in 0..5 {
        let text = format!(
            "{{\"code\":\"22222222\",\"name\":\"editor {index}\",\"kind\":\"{}\"}}",
            if index % 2 == 0 {
                "vscode"
            } else {
                "visualstudio"
            }
        );
        let reply = Call::post(PATH)
            .header("User-Agent", &format!("agent-{index}"))
            .json(&text)
            .send(&editors.server)
            .await;
        expect(&reply, 401, "EDT-401");
    }
    expect(
        &pair_call("22222222").send(&editors.server).await,
        429,
        "EDT-201",
    );
}

#[tokio::test]
async fn a_restart_in_the_pause_does_not_end_it() {
    let store = MemoryKeys::new();
    let clock = TestClock::new();
    let first = start_over(store.clone(), clock.clone(), None).await;
    for _ in 0..5 {
        pair_call("22222222").send(&first.server).await;
    }
    assert_eq!(store.pairing_state().unwrap().paused_until.0, START + 600);
    // A new server over the same catalog: the desk reads the pause.
    let second = start_over(store.clone(), clock.clone(), None).await;
    let reply = pair_call("22222222").send(&second.server).await;
    expect(&reply, 429, "EDT-201");
    assert!(second.desk.start().is_err());
    clock.advance(601);
    let code = new_code(&second);
    assert_eq!(pair_call(&code).send(&second.server).await.status, 200);
}

#[tokio::test]
async fn wrong_codes_cause_a_write_once_a_minute_and_one_when_the_pause_starts() {
    let editors = start().await;
    for _ in 0..4 {
        pair_call("22222222").send(&editors.server).await;
    }
    assert_eq!(
        editors.store.saves.load(Ordering::SeqCst),
        1,
        "four wrong codes, one write"
    );
    editors.clock.advance(61);
    pair_call("22222222").send(&editors.server).await;
    // The fifth wrong code starts the pause: that write is not held back.
    assert_eq!(editors.store.saves.load(Ordering::SeqCst), 2);
    for _ in 0..20 {
        pair_call("22222222").send(&editors.server).await;
    }
    assert_eq!(
        editors.store.saves.load(Ordering::SeqCst),
        2,
        "the pause costs no writes"
    );
    let _ = PairingState::quiet();
}

#[tokio::test]
async fn at_most_sixteen_keys_are_valid() {
    let editors = start().await;
    for _ in 0..16 {
        let _ = paired_key(&editors);
    }
    let start_refused = editors.desk.start().unwrap_err();
    assert_eq!(codeskimr_codes::Coded::code(&start_refused).id(), "EDT-501");
    // A key that is revoked makes room.
    let id = editors.store.list().unwrap()[0].id;
    editors.store.revoke(id, editors.clock_now()).unwrap();
    let code = new_code(&editors);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_pairing_that_meets_the_limit_on_the_route_is_edt_501() {
    let editors = start().await;
    for _ in 0..15 {
        let _ = paired_key(&editors);
    }
    let code = new_code(&editors);
    let _ = paired_key_without_start(&editors);
    expect(
        &pair_call(&code).send(&editors.server).await,
        503,
        "EDT-501",
    );
}

/// The 16th key, made behind the back of a pairing that was started before.
fn paired_key_without_start(editors: &Editors) -> String {
    let mut digest = [0_u8; 32];
    digest[0] = 9;
    editors
        .store
        .add(
            &codeskimr_application::ports::NewEditorKey {
                digest,
                name: "other".to_owned(),
                kind: codeskimr_application::ports::EditorKind::VsCode,
                host: "other".to_owned(),
                created: editors.clock_now(),
            },
            16,
        )
        .unwrap();
    String::new()
}

#[tokio::test]
async fn the_route_is_no_command_and_has_no_get() {
    let editors = start().await;
    let get = Call::get(PATH).send(&editors.server).await;
    assert_eq!(get.status, 405);
    let listed = Call::get("/api/v1/commands").send(&editors.server).await;
    assert!(!listed.body.contains("pair"), "{}", listed.body);
    // Without a desk there is no such route.
    let plain = common::start(common::owner()).await;
    expect(&pair_call("22222222").send(&plain).await, 404, "API-201");
}

#[tokio::test]
async fn a_storage_failure_after_the_right_code_keeps_the_code_valid() {
    let editors = start().await;
    let code = new_code(&editors);
    editors.store.fail_add.store(true, Ordering::SeqCst);
    let reply = pair_call(&code).send(&editors.server).await;
    assert_eq!(reply.status, 500, "{}", reply.body);
    assert_eq!(editors.store.list().unwrap().len(), 0);
    // The storage works again: the same code is still good, once.
    editors.store.fail_add.store(false, Ordering::SeqCst);
    assert_eq!(pair_call(&code).send(&editors.server).await.status, 200);
    expect(
        &pair_call(&code).send(&editors.server).await,
        401,
        "EDT-401",
    );
}

#[tokio::test]
async fn an_expired_code_is_refused_and_a_fresh_one_works_after_a_storage_failure() {
    let editors = start().await;
    let old = new_code(&editors);
    editors.store.fail_add.store(true, Ordering::SeqCst);
    editors.clock.advance(60 * 60);
    // The code has expired, so it is refused, not put back.
    expect(&pair_call(&old).send(&editors.server).await, 401, "EDT-401");
    editors.store.fail_add.store(false, Ordering::SeqCst);
    let fresh = new_code(&editors);
    assert_eq!(pair_call(&fresh).send(&editors.server).await.status, 200);
}

#[tokio::test]
async fn a_slow_write_of_the_pairing_state_does_not_hold_up_other_attempts() {
    let editors = start().await;
    let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
    *editors.store.save_gate.lock().unwrap() = Some(gate.clone());
    // A wrong code makes the desk write its state; the write waits at the gate.
    let slow = {
        let desk = editors.desk.clone();
        std::thread::spawn(move || {
            let _ = desk.pair(codeskimr_server::Pairing {
                code: zeroize::Zeroizing::new("22222222".to_owned()),
                name: "laptop".to_owned(),
                kind: codeskimr_application::ports::EditorKind::VsCode,
            });
        })
    };
    while editors.store.saves.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    // The slow write is going on: another attempt still gets its answer.
    let (sender, receiver) = std::sync::mpsc::channel();
    let desk = editors.desk.clone();
    std::thread::spawn(move || sender.send(desk.start().is_ok()).unwrap());
    let answered = receiver.recv_timeout(std::time::Duration::from_secs(10));
    gate.wait();
    slow.join().unwrap();
    assert_eq!(answered, Ok(true), "the desk was held up by the write");
}

/// A wrong code in the middle of its write must not undo a pause that was written meanwhile.
#[tokio::test]
async fn a_late_write_of_an_older_state_does_not_undo_the_pause() {
    let editors = start().await;
    let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
    *editors.store.save_gate.lock().unwrap() = Some(gate.clone());
    let wrong = |desk: std::sync::Arc<codeskimr_server::PairingDesk>| {
        let _ = desk.pair(codeskimr_server::Pairing {
            code: zeroize::Zeroizing::new("22222222".to_owned()),
            name: "laptop".to_owned(),
            kind: codeskimr_application::ports::EditorKind::VsCode,
        });
    };
    // The first wrong code is written first and waits in the catalog; its state has no pause.
    let older = {
        let desk = editors.desk.clone();
        std::thread::spawn(move || wrong(desk))
    };
    while editors.store.saves.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    *editors.store.save_gate.lock().unwrap() = None;
    // More wrong codes start the pause; its write comes after the slow one.
    let newer = {
        let desk = editors.desk.clone();
        std::thread::spawn(move || {
            while desk.retry_after_seconds() == i64::default() {
                wrong(desk.clone());
            }
        })
    };
    while editors.desk.retry_after_seconds() == i64::default() {
        std::thread::yield_now();
    }
    gate.wait();
    older.join().unwrap();
    newer.join().unwrap();
    let kept = editors.store.pairing_state().unwrap();
    assert!(
        kept.paused_until.0 > START,
        "the catalog lost the pause: {kept:?}"
    );
}

#[tokio::test]
async fn the_debug_text_of_a_code_and_a_key_shows_neither() {
    let editors = start().await;
    let started = editors.desk.start().unwrap();
    let code = started.code.to_string();
    let paired = editors
        .desk
        .pair(codeskimr_server::Pairing {
            code: zeroize::Zeroizing::new(code.clone()),
            name: "laptop".to_owned(),
            kind: codeskimr_application::ports::EditorKind::VsCode,
        })
        .unwrap();
    let key = paired.key.to_string();
    let text = format!("{started:?} {paired:?}");
    assert!(!text.contains(&code) && !text.contains(&key), "{text}");
    assert!(text.contains("Started") && text.contains("Paired"));
    let request = codeskimr_server::Pairing {
        code: zeroize::Zeroizing::new(code.clone()),
        name: "laptop".to_owned(),
        kind: codeskimr_application::ports::EditorKind::VsCode,
    };
    let shown = format!("{request:?}");
    assert!(
        !shown.contains(&code) && shown.contains("Pairing"),
        "{shown}"
    );
}
