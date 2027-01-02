//! The pieces of work that an agent does and their states (ADR 0315).
#![cfg(test)]

#[cfg(test)]
mod common;

use codeskimr_application::ports::{SnapshotStore, WorkStore};
use codeskimr_domain::{
    CommitHash, ScanMode, SnapshotId, TaskSource, Timestamp, WorkId, WorkKind, WorkName, WorkPhase,
    WorkTask,
};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, code_of, data, header, project};
use rusqlite::Connection;

const NOW: Timestamp = Timestamp(1_000);
const FORK: &str = "1111111111111111111111111111111111111111";

fn store_with(db: &TempDb, ids: &[u64]) -> ProjectDb {
    let store = ProjectDb::open(&db.0, std::num::NonZeroU32::new(9).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    for id in ids {
        store.persist(data(header(*id, ScanMode::Full))).unwrap();
    }
    store
}

fn name(text: &str) -> WorkName {
    WorkName::new(text).unwrap()
}

fn follow(store: &ProjectDb, text: &str) -> WorkId {
    store
        .follow_work(PROJECT, WorkKind::Branch, &name(text), NOW)
        .unwrap()
        .id
}

fn count(db: &TempDb, sql: &str) -> i64 {
    Connection::open(&db.0)
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_branch_is_followed_once_and_starts_in_the_phase_work() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let first = follow(&store, "claude/example-one");
    let again = follow(&store, "claude/example-one");
    assert_eq!(first, again);
    let work = store.work(PROJECT, first).unwrap();
    assert_eq!(work.phase, WorkPhase::Work);
    assert_eq!(work.kind, WorkKind::Branch);
    assert_eq!(store.works(PROJECT).unwrap().len(), 1);
    let folder = store
        .follow_work(PROJECT, WorkKind::Folder, &name("claude/example-one"), NOW)
        .unwrap();
    assert_ne!(
        folder.id, first,
        "a folder of the same name is another work"
    );
}

#[test]
fn the_phase_the_fork_point_and_the_task_are_stored() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let id = follow(&store, "claude/example-two");
    store
        .set_phase(PROJECT, id, WorkPhase::Done, Timestamp(2_000))
        .unwrap();
    let work = store.work(PROJECT, id).unwrap();
    assert_eq!(
        (work.phase, work.ended, work.updated),
        (WorkPhase::Done, Some(Timestamp(2_000)), Timestamp(2_000))
    );
    store
        .set_phase(PROJECT, id, WorkPhase::Review, Timestamp(3_000))
        .unwrap();
    assert_eq!(store.work(PROJECT, id).unwrap().ended, None);
    let task = WorkTask::new("Do the example", 100).unwrap();
    store
        .set_task(PROJECT, id, Some((&task, TaskSource::File)), NOW)
        .unwrap();
    let stored = store.work(PROJECT, id).unwrap().task.unwrap();
    assert_eq!(
        (stored.0.as_str(), stored.1),
        ("Do the example", TaskSource::File)
    );
    store.set_task(PROJECT, id, None, NOW).unwrap();
    assert!(store.work(PROJECT, id).unwrap().task.is_none());
}

#[test]
fn an_unknown_work_is_wrk_201() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let missing = WorkId::new(99);
    let error = store.work(PROJECT, missing).unwrap_err();
    assert_eq!(code_of(&error), "WRK-201");
    let error = store
        .set_phase(PROJECT, missing, WorkPhase::Done, NOW)
        .unwrap_err();
    assert_eq!(code_of(&error), "WRK-201");
}

#[test]
fn a_work_state_is_no_part_of_the_history_and_not_in_the_list_of_scans() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20, 30]);
    let id = follow(&store, "claude/example-three");
    store
        .mark_work_state(PROJECT, SnapshotId::new(30), id)
        .unwrap();
    let newest = store.latest_snapshot(PROJECT).unwrap().unwrap().id.get();
    assert_eq!(newest, 20);
    let listed: Vec<u64> = store
        .scan_history(PROJECT)
        .unwrap()
        .iter()
        .map(|row| row.snapshot.get())
        .collect();
    assert_eq!(listed, vec![20, 10]);
}

#[test]
fn the_retention_of_base_scans_does_not_count_work_states() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20, 30, 40, 50]);
    let id = follow(&store, "claude/example-four");
    for state in [10, 20] {
        store
            .mark_work_state(PROJECT, SnapshotId::new(state), id)
            .unwrap();
    }
    Connection::open(&db.0)
        .unwrap()
        .execute(
            "UPDATE snapshots SET base_only = 1 WHERE id IN (30, 40)",
            [],
        )
        .unwrap();
    store.expire_base_snapshots(PROJECT, 1).unwrap();
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM snapshots WHERE work_id IS NOT NULL AND expired = 1"
        ),
        0,
        "the work states are not base scans of the retention"
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM snapshots WHERE id = 30 AND expired = 1"
        ),
        1
    );
}

#[test]
fn only_the_newest_states_of_a_work_are_kept() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20, 30, 40]);
    let id = follow(&store, "claude/example-five");
    let other = follow(&store, "claude/example-six");
    for (state, owner) in [(10, id), (20, id), (30, id), (40, other)] {
        store
            .mark_work_state(PROJECT, SnapshotId::new(state), owner)
            .unwrap();
    }
    let hidden = store.expire_work_states(PROJECT, id, 2).unwrap();
    assert_eq!(hidden, 1);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM snapshots WHERE expired = 1 AND id = 10"
        ),
        1
    );
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM snapshots WHERE expired = 1"),
        1
    );
}

#[test]
fn the_states_of_an_ended_work_run_out_after_their_time() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20]);
    let id = follow(&store, "claude/example-seven");
    for state in [10, 20] {
        store
            .mark_work_state(PROJECT, SnapshotId::new(state), id)
            .unwrap();
    }
    store
        .set_phase(PROJECT, id, WorkPhase::Done, Timestamp(5_000))
        .unwrap();
    assert_eq!(
        store
            .expire_ended_work_states(PROJECT, Timestamp(4_000))
            .unwrap(),
        0
    );
    assert_eq!(
        store
            .expire_ended_work_states(PROJECT, Timestamp(6_000))
            .unwrap(),
        2
    );
}

#[test]
fn a_state_cannot_be_taken_from_another_work_and_must_exist() {
    let db = TempDb::new();
    let store = store_with(&db, &[10]);
    let first = follow(&store, "claude/example-eight");
    let second = follow(&store, "claude/example-nine");
    store
        .mark_work_state(PROJECT, SnapshotId::new(10), first)
        .unwrap();
    for (snapshot, work) in [(10, second), (99, first)] {
        let error = store
            .mark_work_state(PROJECT, SnapshotId::new(snapshot), work)
            .unwrap_err();
        assert_eq!(code_of(&error), "CMP-201");
    }
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM snapshots WHERE work_id = 1"),
        1
    );
}

#[test]
fn expired_work_states_are_swept_and_the_work_stays() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20]);
    let id = follow(&store, "claude/example-ten");
    for state in [10, 20] {
        store
            .mark_work_state(PROJECT, SnapshotId::new(state), id)
            .unwrap();
    }
    assert_eq!(store.expire_work_states(PROJECT, id, 1).unwrap(), 1);
    store
        .sweep_expired(PROJECT, &std::sync::atomic::AtomicBool::new(false))
        .unwrap();
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM snapshots WHERE work_id IS NOT NULL"
        ),
        1
    );
    assert_eq!(count(&db, "SELECT COUNT(*) FROM agent_work"), 1);
}

#[test]
fn a_project_with_work_and_states_can_still_be_deleted_from_its_file() {
    let db = TempDb::new();
    let store = store_with(&db, &[10]);
    let id = follow(&store, "claude/example-eleven");
    store
        .mark_work_state(PROJECT, SnapshotId::new(10), id)
        .unwrap();
    let conn = Connection::open(&db.0).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON; DELETE FROM projects;")
        .unwrap();
    drop(conn);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM agent_work"), 0);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM snapshots"), 0);
}

fn persist_at(store: &ProjectDb, id: u64, commit: &str) {
    let mut snapshot = header(id, ScanMode::Full);
    snapshot.commit = Some(CommitHash::new(commit).unwrap());
    store.persist(data(snapshot)).unwrap();
}

#[test]
fn the_fork_state_stays_when_the_newest_states_are_counted() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    for (id, commit) in [(10, "aaa111"), (20, "bbb222"), (30, "ccc333")] {
        persist_at(&store, id, commit);
    }
    let id = follow(&store, "claude/example-twelve");
    store
        .set_fork_commit(PROJECT, id, &CommitHash::new("aaa111").unwrap(), NOW)
        .unwrap();
    for state in [10, 20, 30] {
        store
            .mark_work_state(PROJECT, SnapshotId::new(state), id)
            .unwrap();
    }
    assert_eq!(store.expire_work_states(PROJECT, id, 1).unwrap(), 1);
    let listed: Vec<u64> = store
        .work_scans(PROJECT, id)
        .unwrap()
        .iter()
        .map(|entry| entry.snapshot.get())
        .collect();
    assert_eq!(listed, [30, 10], "the newest state and the fork state");
}

#[test]
fn the_scans_of_a_work_are_not_part_of_the_history_of_the_project() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    persist_at(&store, 10, "aaa111");
    persist_at(&store, 20, "bbb222");
    let id = follow(&store, "claude/example-thirteen");
    let other = follow(&store, "claude/example-fourteen");
    store
        .mark_work_state(PROJECT, SnapshotId::new(10), id)
        .unwrap();
    store
        .mark_work_state(PROJECT, SnapshotId::new(20), other)
        .unwrap();
    assert_eq!(store.work_scans(PROJECT, id).unwrap().len(), 1);
    assert_eq!(store.work_scans(PROJECT, other).unwrap().len(), 1);
    let unknown = store.work_scans(PROJECT, WorkId::new(99)).unwrap_err();
    assert_eq!(code_of(&unknown), "WRK-201");
}

#[test]
fn two_works_that_fork_from_one_commit_share_the_state_of_it() {
    let db = TempDb::new();
    let store = store_with(&db, &[10, 20]);
    let first = follow(&store, "claude/example-eight");
    let second = follow(&store, "claude/example-nine");
    let fork = CommitHash::new(FORK).unwrap();
    for work in [first, second] {
        store.set_fork_commit(PROJECT, work, &fork, NOW).unwrap();
    }
    Connection::open(&db.0)
        .unwrap()
        .execute(
            "UPDATE snapshots SET commit_hash = ?1 WHERE id = 10",
            [FORK],
        )
        .unwrap();
    store
        .mark_work_state(PROJECT, SnapshotId::new(10), first)
        .unwrap();
    let of = |work| -> Vec<u64> {
        store
            .work_scans(PROJECT, work)
            .unwrap()
            .iter()
            .map(|row| row.snapshot.get())
            .collect()
    };
    assert_eq!(of(first), vec![10]);
    assert_eq!(
        of(second),
        vec![10],
        "the second work reads the state of its fork commit"
    );
}

#[test]
fn a_name_is_renewed_only_after_its_work_is_done_and_the_running_work_wins() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let first = follow(&store, "claude/example-one");
    let kind = WorkKind::Branch;
    let again = store
        .renew_work(PROJECT, kind, &name("claude/example-one"), NOW)
        .unwrap();
    assert_eq!(again.id, first, "a running work is not renewed");
    store
        .set_phase(PROJECT, first, WorkPhase::Done, NOW)
        .unwrap();
    let second = store
        .renew_work(PROJECT, kind, &name("claude/example-one"), Timestamp(2_000))
        .unwrap();
    assert_ne!(second.id, first);
    assert_eq!(second.phase, WorkPhase::Work);
    assert_eq!(follow(&store, "claude/example-one"), second.id);
    assert_eq!(store.works(PROJECT).unwrap().len(), 2, "the old one stays");
    store
        .set_phase(PROJECT, second.id, WorkPhase::Dropped, NOW)
        .unwrap();
    assert_eq!(
        follow(&store, "claude/example-one"),
        second.id,
        "the newest"
    );
    let kept = store
        .renew_work(PROJECT, kind, &name("claude/example-one"), NOW)
        .unwrap();
    assert_eq!(kept.id, second.id, "a dropped work is not renewed");
}

#[test]
fn two_running_works_of_one_name_cannot_exist_but_ended_ones_may_repeat() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let first = follow(&store, "claude/example-one");
    let insert = "INSERT INTO agent_work (project_id, kind, name, phase, created, updated) \
        VALUES (1, 'branch', 'claude/example-one', 'work', 1, 1)";
    let conn = Connection::open(&db.0).unwrap();
    assert!(conn.execute(insert, []).is_err(), "a second running work");
    store
        .set_phase(PROJECT, first, WorkPhase::Done, NOW)
        .unwrap();
    conn.execute(insert, []).unwrap();
    conn.execute("UPDATE agent_work SET phase = 'done' WHERE id = 2", [])
        .unwrap();
    conn.execute(insert, []).unwrap();
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM agent_work WHERE name = 'claude/example-one'"
        ),
        3
    );
}

#[test]
fn the_tip_a_work_ended_on_is_stored_and_unknown_for_a_work_that_has_none() {
    let db = TempDb::new();
    let store = store_with(&db, &[]);
    let id = follow(&store, "claude/example-one");
    assert_eq!(store.work(PROJECT, id).unwrap().end_commit, None);
    store
        .set_end_commit(PROJECT, id, &CommitHash::new(FORK).unwrap(), NOW)
        .unwrap();
    let stored = store.work(PROJECT, id).unwrap().end_commit;
    assert_eq!(stored.as_ref().map(CommitHash::as_str), Some(FORK));
    let error = store
        .set_end_commit(
            PROJECT,
            WorkId::new(99),
            &CommitHash::new(FORK).unwrap(),
            NOW,
        )
        .unwrap_err();
    assert_eq!(code_of(&error), "WRK-201");
}
