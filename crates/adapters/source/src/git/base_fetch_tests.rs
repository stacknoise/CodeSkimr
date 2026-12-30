//! Tests of the reference that the fetch of a base asks for (ADR 0305; tests only).

use codeskimr_application::compare::{BaseKind, BaseRequest};

use codeskimr_application::cancel::CancelToken;

use super::base_refspec;

fn spec(kind: BaseKind, name: &str) -> Option<String> {
    base_refspec(&BaseRequest::parse(kind, name).unwrap())
}

#[test]
fn a_tag_a_branch_and_a_full_hash_land_in_the_namespace_of_the_base() {
    assert_eq!(
        spec(BaseKind::Tag, "v1.0").unwrap(),
        "+refs/tags/v1.0:refs/codeskimr/base/tags/v1.0"
    );
    assert_eq!(
        spec(BaseKind::Branch, "feature/x").unwrap(),
        "+refs/heads/feature/x:refs/codeskimr/base/heads/feature/x"
    );
    let hash = "AB".repeat(20);
    let lower = hash.to_ascii_lowercase();
    assert_eq!(
        spec(BaseKind::Commit, &hash).unwrap(),
        format!("+{lower}:refs/codeskimr/base/commits/{lower}")
    );
}

#[test]
fn the_start_of_a_hash_cannot_be_fetched() {
    assert_eq!(spec(BaseKind::Commit, "abc1234"), None);
}

#[test]
fn the_target_is_always_below_the_namespace_of_the_base() {
    for name in ["main", "a/b/c", "v1", "x.y"] {
        for kind in [BaseKind::Tag, BaseKind::Branch] {
            let text = spec(kind, name).unwrap();
            let target = text.split(':').nth(1).unwrap();
            assert!(target.starts_with("refs/codeskimr/base/"), "{text}");
            assert!(!target.contains(".."), "{text}");
        }
    }
}

#[test]
fn a_hostile_name_never_forms_a_refspec() {
    for name in [
        "a:b", "*", "a*", "-f", "a b", "../x", "a..b", "x^", "x~1", "a\\b", "@{u}", "a?",
    ] {
        for kind in [BaseKind::Tag, BaseKind::Branch] {
            let parsed = BaseRequest::parse(kind, name);
            assert!(
                parsed.map_or(true, |request| base_refspec(&request).is_none()),
                "{name:?} formed a refspec"
            );
        }
    }
}

#[test]
fn every_cache_takes_the_same_turn_for_one_clone() {
    let clone = std::path::Path::new("shared-clone-folder");
    assert!(std::ptr::eq(
        super::super::turn_of(clone),
        super::super::turn_of(clone)
    ));
}

#[test]
fn a_fetch_waits_for_the_turn_of_another_and_a_cancel_ends_the_wait() {
    let clone = std::path::Path::new("busy-clone-folder");
    let other = super::super::turn_of(clone).lock().unwrap();
    let cancel = CancelToken::new();
    cancel.cancel();
    let refused = crate::git::CloneLock::take_turn(super::super::turn_of(clone), &cancel);
    assert!(refused.is_err(), "the turn was taken twice");
    drop(other);
    let free = crate::git::CloneLock::take_turn(super::super::turn_of(clone), &cancel);
    assert!(free.is_ok(), "the turn is free again");
}

#[test]
fn the_lock_file_keeps_another_process_out_and_lies_next_to_the_clone() {
    let root = tempfile::tempdir().unwrap();
    let clone = root.path().join("clone-of-two-processes");
    let cancel = CancelToken::new();
    let other = super::super::file_lock::take_file(&clone, &cancel).unwrap();
    let lock_file = super::super::file_lock::lock_file_of(&clone);
    assert_eq!(lock_file.parent(), clone.parent());
    assert!(
        !clone.exists(),
        "the lock file does not make the clone folder"
    );
    // The second holder is a second open file, as the second process would have it.
    cancel.cancel();
    let refused = crate::git::CloneLock::take_turns(&clone, &cancel);
    assert!(refused.is_err(), "the lock file was taken twice");
    drop(other);
    let free = crate::git::CloneLock::take_turns(&clone, &cancel);
    assert!(free.is_ok(), "the lock file is free again");
}

#[test]
fn the_fetch_of_a_base_keeps_the_settings_of_every_clone_and_adds_a_connect_timeout() {
    for setting in crate::consts::CLONE_CONFIG_OVERRIDES {
        assert!(crate::consts::BASE_FETCH_CONFIG_OVERRIDES.contains(&setting));
    }
    assert!(
        crate::consts::BASE_FETCH_CONFIG_OVERRIDES
            .iter()
            .any(|setting| setting.starts_with("gitoxide.http.connectTimeout="))
    );
}
