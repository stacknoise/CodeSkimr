//! Registered projects and the file list of the last snapshot.

#[cfg(test)]
mod common;

use codeskimr_application::ports::{ProjectRepository, ScopeStore, SnapshotStore};
use codeskimr_domain::{
    BranchName, CredentialId, GitUrl, LanguageId, LayerLevel, Permission, PermissionSet, Principal,
    ProjectId, ProjectSource, RelativePath, ScanMode, Scope,
};
use common::{PROJECT, code_of, data, file, header, project, store};

#[test]
fn project_with_layers_round_trips() {
    let store = store(3);
    let saved = project(
        1,
        "/work/app",
        &[("Api", &["App.Api", "App.Web"]), ("Core", &["App.Core"])],
    );
    store.save_project(&saved).unwrap();
    assert_eq!(store.project(PROJECT).unwrap(), saved);
}

#[test]
fn the_level_of_a_layer_round_trips() {
    let store = store(3);
    let mut saved = project(
        1,
        "/work/app",
        &[
            ("Api", &["App.Api"]),
            ("Web", &["Web"]),
            ("Core", &["App.Core"]),
        ],
    );
    saved.layers[0].level = Some(LayerLevel::Row(2));
    saved.layers[1].level = Some(LayerLevel::Side);
    store.save_project(&saved).unwrap();
    let loaded = store.project(PROJECT).unwrap();
    let levels: Vec<_> = loaded.layers.iter().map(|layer| layer.level).collect();
    assert_eq!(
        levels,
        [Some(LayerLevel::Row(2)), Some(LayerLevel::Side), None]
    );
}

#[test]
fn a_git_source_keeps_the_name_of_its_credential_and_nothing_else() {
    let store = store(3);
    let mut saved = project(1, "/work/app", &[]);
    for credential in [Some(CredentialId::new("work").unwrap()), None] {
        saved.source = ProjectSource::Git {
            url: GitUrl::new("https://example.org/app.git").unwrap(),
            branch: BranchName::new("main").unwrap(),
            credential,
        };
        store.save_project(&saved).unwrap();
        assert_eq!(store.project(PROJECT).unwrap(), saved);
    }
}

#[test]
fn saving_again_updates_name_and_layers() {
    let store = store(3);
    store
        .save_project(&project(1, "/work/app", &[("Api", &["App.Api"])]))
        .unwrap();
    let renamed = project(1, "/work/app", &[("Core", &["App.Core"])]);
    store.save_project(&renamed).unwrap();
    assert_eq!(store.project(PROJECT).unwrap(), renamed);
}

#[test]
fn unknown_project_is_not_found() {
    let error = store(3).project(ProjectId::new(9)).unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
}

#[test]
fn second_project_with_the_same_source_is_rejected() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let error = store
        .save_project(&project(2, "/work/app", &[]))
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-301");
}

#[test]
fn latest_files_are_empty_before_the_first_snapshot() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.latest_files(PROJECT).unwrap(), Vec::new());
}

#[test]
fn latest_files_come_from_the_newest_snapshot() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    for (snapshot, file_id, hash) in [(10, 11, "old"), (20, 21, "new")] {
        let mut scan = data(header(snapshot, ScanMode::Full));
        scan.files.push(file(snapshot, file_id, "src/a.cs", hash));
        store.persist(scan).unwrap();
    }
    let files = store.latest_files(PROJECT).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].content_hash.as_str(), "new");
}

#[test]
fn the_naming_rules_of_the_newest_snapshot_are_read_back() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.latest_naming_rules(PROJECT).unwrap(), None);
    for (snapshot, rules) in [(10, "csharp=file"), (20, "csharp=namespace")] {
        let mut scan = data(header(snapshot, ScanMode::Full));
        scan.naming_rules = rules.to_owned();
        store.persist(scan).unwrap();
    }
    assert_eq!(
        store.latest_naming_rules(PROJECT).unwrap().as_deref(),
        Some("csharp=namespace")
    );
}

#[test]
fn the_version_of_the_newest_scan_is_read_back() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.latest_program_version(PROJECT).unwrap(), None);
    store.persist(data(header(10, ScanMode::Full))).unwrap();
    assert_eq!(
        store.latest_program_version(PROJECT).unwrap().as_deref(),
        Some(env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn persisting_for_an_unknown_project_fails_and_writes_nothing() {
    let store = store(3);
    let error = store.persist(data(header(10, ScanMode::Full))).unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
    assert!(store.latest_snapshot(PROJECT).unwrap().is_none());
}

#[test]
fn project_is_found_by_its_source() {
    let store = store(3);
    let saved = project(1, "/work/app", &[("Api", &["App.Api"])]);
    store.save_project(&saved).unwrap();
    assert_eq!(store.project_by_source(&saved.source).unwrap(), Some(saved));
    let other = project(2, "/work/other", &[]);
    assert_eq!(store.project_by_source(&other.source).unwrap(), None);
}

#[test]
fn register_project_takes_the_next_id_and_knows_a_source_again() {
    let store = store(3);
    let first = project(1, "/work/one", &[]);
    let registered = store
        .register_project(first.name.clone(), first.source.clone())
        .unwrap();
    assert_eq!(registered, first);
    store.save_project(&project(4, "/work/app", &[])).unwrap();
    let next = project(0, "/work/two", &[]);
    let two = store
        .register_project(next.name.clone(), next.source.clone())
        .unwrap();
    assert_eq!(two.id, ProjectId::new(5));
    let again = store
        .register_project(next.name.clone(), next.source)
        .unwrap();
    assert_eq!(again.id, ProjectId::new(5), "the same source keeps its id");
}

#[test]
fn consent_for_level_2_starts_empty_and_round_trips() {
    use codeskimr_application::level2::{ConsentRecord, ConsentStore, confirm, revoke};

    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.consent(PROJECT).unwrap(), ConsentRecord::default());
    let confirmed = ConsentRecord {
        enabled: true,
        confirmed: true,
    };
    confirm(&Principal::local_owner(), &store, PROJECT).unwrap();
    assert_eq!(store.consent(PROJECT).unwrap(), confirmed);
    // A second project does not share it.
    assert_eq!(
        store.consent(ProjectId::new(2)).unwrap(),
        ConsentRecord::default()
    );
    revoke(&Principal::local_owner(), &store, PROJECT).unwrap();
    assert_eq!(store.consent(PROJECT).unwrap(), ConsentRecord::default());
}

#[test]
fn a_confirmation_does_not_survive_a_change_of_the_projects_source() {
    use codeskimr_application::level2::{ConsentStore, confirm};

    let (store, owner) = owned_project();
    confirm(&owner, &store, PROJECT).unwrap();
    // The same id, pointed at another folder: not confirmed any more.
    store.save_project(&project(1, "/work/other", &[])).unwrap();
    assert!(!store.consent(PROJECT).unwrap().confirmed);
    // Pointed back, the old confirmation fits again only if nobody confirmed anew in between; a
    // new confirmation binds to the new place.
    confirm(&owner, &store, PROJECT).unwrap();
    assert!(store.consent(PROJECT).unwrap().confirmed);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert!(!store.consent(PROJECT).unwrap().confirmed);
    // A Git branch counts too.
    let mut git = project(1, "/work/app", &[]);
    git.source = ProjectSource::Git {
        url: GitUrl::new("https://example.org/app.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    };
    store.save_project(&git).unwrap();
    confirm(&owner, &store, PROJECT).unwrap();
    assert!(store.consent(PROJECT).unwrap().confirmed);
    git.source = ProjectSource::Git {
        url: GitUrl::new("https://example.org/app.git").unwrap(),
        branch: BranchName::new("evil").unwrap(),
        credential: None,
    };
    store.save_project(&git).unwrap();
    assert!(!store.consent(PROJECT).unwrap().confirmed);
}

#[test]
fn a_source_that_is_changed_and_changed_back_does_not_get_its_consent_back() {
    use codeskimr_application::level2::{
        ConsentStore, choose_container, confirm, release_root_daemon,
    };
    use codeskimr_application::ports::EngineKind;

    let (store, owner) = owned_project();
    confirm(&owner, &store, PROJECT).unwrap();
    choose_container(&owner, &store, PROJECT, EngineKind::Docker).unwrap();
    release_root_daemon(&owner, &store, PROJECT).unwrap();
    // Saving the same source again changes nothing (ADR 0203).
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert!(store.consent(PROJECT).unwrap().confirmed);
    assert!(store.container_choice(PROJECT).unwrap().root_release);
    // Another source and back: nothing of it counts, although the values are the same again.
    store.save_project(&project(1, "/work/other", &[])).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert!(!store.consent(PROJECT).unwrap().confirmed);
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        codeskimr_application::level2::ContainerChoice::default()
    );
    // A new confirmation and choice count for the source as it is now.
    confirm(&owner, &store, PROJECT).unwrap();
    choose_container(&owner, &store, PROJECT, EngineKind::Podman).unwrap();
    assert!(store.consent(PROJECT).unwrap().confirmed);
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        podman_without_release()
    );
}

/// A store with the project the container tests use, and the owner who may choose for it.
#[cfg(test)]
fn owned_project() -> (codeskimr_storage::ProjectDb, Principal) {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    (store, Principal::local_owner())
}

/// The choice of Podman without the release of a root daemon.
fn podman_without_release() -> codeskimr_application::level2::ContainerChoice {
    codeskimr_application::level2::ContainerChoice {
        engine: Some(codeskimr_application::ports::EngineKind::Podman),
        root_release: false,
    }
}

#[test]
fn the_container_choice_round_trips_and_is_bound_to_engine_and_source() {
    use codeskimr_application::level2::{
        ConsentStore, ContainerChoice, choose_container, release_root_daemon,
    };
    use codeskimr_application::ports::EngineKind;

    let (store, owner) = owned_project();
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        ContainerChoice::default()
    );
    // A root release needs an engine first.
    let error = release_root_daemon(&owner, &store, PROJECT).unwrap_err();
    assert_eq!(code_of(&error), "SEC-301");
    choose_container(&owner, &store, PROJECT, EngineKind::Docker).unwrap();
    release_root_daemon(&owner, &store, PROJECT).unwrap();
    let released = ContainerChoice {
        engine: Some(EngineKind::Docker),
        root_release: true,
    };
    assert_eq!(store.container_choice(PROJECT).unwrap(), released);
    // The same engine again keeps the release, another engine drops it.
    choose_container(&owner, &store, PROJECT, EngineKind::Docker).unwrap();
    assert_eq!(store.container_choice(PROJECT).unwrap(), released);
    choose_container(&owner, &store, PROJECT, EngineKind::Podman).unwrap();
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        podman_without_release()
    );
}

#[test]
fn revoking_the_consent_drops_the_root_release_and_keeps_the_engine() {
    use codeskimr_application::level2::{
        ConsentStore, choose_container, release_root_daemon, revoke,
    };
    use codeskimr_application::ports::EngineKind;

    let (store, owner) = owned_project();
    choose_container(&owner, &store, PROJECT, EngineKind::Podman).unwrap();
    release_root_daemon(&owner, &store, PROJECT).unwrap();
    revoke(&owner, &store, PROJECT).unwrap();
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        podman_without_release()
    );
}

#[test]
fn a_container_choice_does_not_survive_a_change_of_the_projects_source() {
    use codeskimr_application::level2::{
        ConsentStore, ContainerChoice, choose_container, clear_container,
    };
    use codeskimr_application::ports::EngineKind;

    let (store, owner) = owned_project();
    choose_container(&owner, &store, PROJECT, EngineKind::Docker).unwrap();
    store.save_project(&project(1, "/work/other", &[])).unwrap();
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        ContainerChoice::default()
    );
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    choose_container(&owner, &store, PROJECT, EngineKind::Docker).unwrap();
    clear_container(&owner, &store, PROJECT, true).unwrap();
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        ContainerChoice::default()
    );
}

#[test]
fn a_container_choice_needs_the_right_of_the_owner_and_a_project() {
    use codeskimr_application::level2::{ConsentStore, ContainerChoice, choose_container};
    use codeskimr_application::ports::EngineKind;

    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let restricted = Principal::limited(PermissionSet::from_iter([Permission::Read]));
    let error = choose_container(&restricted, &store, PROJECT, EngineKind::Docker).unwrap_err();
    assert_eq!(code_of(&error), "SEC-403");
    assert_eq!(
        store.container_choice(PROJECT).unwrap(),
        ContainerChoice::default()
    );
    let missing = choose_container(
        &Principal::local_owner(),
        &store,
        ProjectId::new(7),
        EngineKind::Docker,
    )
    .unwrap_err();
    assert_eq!(code_of(&missing), "PRJ-201");
}

#[test]
fn consent_for_a_project_that_does_not_exist_is_refused() {
    use codeskimr_application::level2::{ConsentRecord, ConsentStore, confirm};

    let store = store(3);
    let error = confirm(&Principal::local_owner(), &store, ProjectId::new(7)).unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
    assert_eq!(
        store.consent(ProjectId::new(7)).unwrap(),
        ConsentRecord::default()
    );
}

#[test]
fn a_project_leaves_nothing_out_until_it_is_told_to() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.scope(PROJECT).unwrap(), Scope::default());
}

#[test]
fn the_scope_of_a_project_is_stored_replaced_and_kept_over_a_save() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let wanted = Scope::new(
        [LanguageId::new("sql").unwrap()],
        [
            RelativePath::new("docs").unwrap(),
            RelativePath::new("web/old").unwrap(),
        ],
    );
    store.store_scope(PROJECT, &wanted).unwrap();
    assert_eq!(store.scope(PROJECT).unwrap(), wanted);
    // Saving the project again (a rename, new layers) does not touch the scope.
    store
        .save_project(&project(1, "/work/app", &[("Core", &["App.Core"])]))
        .unwrap();
    assert_eq!(store.scope(PROJECT).unwrap(), wanted);
    let smaller = Scope::new([], [RelativePath::new("docs").unwrap()]);
    store.store_scope(PROJECT, &smaller).unwrap();
    assert_eq!(store.scope(PROJECT).unwrap(), smaller);
    store.store_scope(PROJECT, &Scope::default()).unwrap();
    assert!(store.scope(PROJECT).unwrap().is_everything());
}

#[test]
fn the_scope_of_an_unknown_project_is_refused() {
    let store = store(3);
    let scope = Scope::new([LanguageId::new("sql").unwrap()], []);
    assert_eq!(
        code_of(&store.store_scope(ProjectId::new(9), &scope).unwrap_err()),
        "PRJ-201"
    );
    assert_eq!(
        code_of(&store.scope(ProjectId::new(9)).unwrap_err()),
        "PRJ-201"
    );
}
