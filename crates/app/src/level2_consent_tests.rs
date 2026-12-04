//! `codeskimr level2 confirm`: who may confirm, what the user is shown, what they must type and
//! that nothing is stored if the project changed while they were asked (ADR 0033, decision 10).

#[cfg(test)]
mod cases {
    use std::cell::RefCell;
    use std::num::NonZeroU32;
    use std::path::Path;

    use codeskimr_application::level2::{self, ConsentRecord, ConsentStore};
    use codeskimr_cli::{GlobalOptions, Level2Action};
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{
        BranchName, FolderPath, GitUrl, Permission, Project, ProjectId, ProjectName, ProjectSource,
    };
    use codeskimr_storage::SqliteStore;
    use tempfile::TempDir;

    use crate::level2_consent::{Done, Purpose, Target, run};
    use crate::locations::Locations;
    use crate::principal;

    const ID: u64 = 4;
    const NAME: &str = "shop";
    const FOLDER: &str = "/work/shop";
    const OTHER_FOLDER: &str = "/work/other";
    const REPOSITORY: &str = "https://example.org/shop.git";
    const BRANCH: &str = "release";

    struct Fixture {
        root: TempDir,
        locations: Locations,
    }

    fn project(source: ProjectSource) -> Project {
        Project {
            id: ProjectId::new(ID),
            name: ProjectName::new(NAME).unwrap(),
            source,
            layers: Vec::new(),
        }
    }

    fn folder(path: &str) -> ProjectSource {
        ProjectSource::Folder(FolderPath::new(path).unwrap())
    }

    fn git(branch: &str) -> ProjectSource {
        ProjectSource::Git {
            url: GitUrl::new(REPOSITORY).unwrap(),
            branch: BranchName::new(branch).unwrap(),
            credential: None,
        }
    }

    impl Fixture {
        fn with(source: ProjectSource) -> Self {
            let root = tempfile::tempdir().unwrap();
            let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages");
            let locations = Locations {
                bases: Vec::new(),
                program_dir: None,
                user_config: None,
                languages_dir: languages,
                data_dir: root.path().join("data"),
            };
            let fixture = Self { root, locations };
            fixture.store().save_project(&project(source)).unwrap();
            fixture
        }

        fn store(&self) -> SqliteStore {
            SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap()
        }

        fn consent(&self) -> ConsentRecord {
            self.store().consent(ProjectId::new(ID)).unwrap()
        }

        fn confirm(
            &self,
            argument: &str,
            ask: &dyn Fn(&Target) -> Result<String, codeskimr_application::error::CodedError>,
        ) -> Result<Done, codeskimr_application::error::CodedError> {
            let action = Level2Action::Confirm {
                project: argument.to_owned(),
                from_ui: false,
            };
            run(&action, &GlobalOptions::default(), &self.locations, ask)
        }
    }

    #[test]
    fn a_client_of_mcp_may_neither_confirm_nor_run_nor_revoke_an_indexer() {
        let fixture = Fixture::with(folder(FOLDER));
        let client = principal::remote_client();
        assert!(!client.holds(Permission::ConfirmIndexer));
        assert!(!client.holds(Permission::RunIndexer));
        assert!(client.holds(Permission::Scan));
        let store = fixture.store();
        let refused = level2::confirm(&client, &store, ProjectId::new(ID)).unwrap_err();
        assert_eq!(refused.code(), ErrorCode::IndexerNotPermitted);
        assert_eq!(fixture.consent(), ConsentRecord::default());
        // Taking a right back is a right of the browser client only (ADR 0071, ADR 0072), and it
        // confirms nothing.
        let revoked = level2::revoke(&client, &store, ProjectId::new(ID)).unwrap_err();
        assert_eq!(revoked.code(), ErrorCode::IndexerNotPermitted);
        let browser = principal::browser_client();
        assert!(!browser.holds(Permission::ConfirmIndexer));
        level2::revoke(&browser, &store, ProjectId::new(ID)).unwrap();
        assert_eq!(fixture.consent(), ConsentRecord::default());
        assert!(principal::resolve().holds(Permission::ConfirmIndexer));
    }

    #[test]
    fn the_user_is_shown_name_place_and_branch_and_confirms_by_typing_the_name() {
        let fixture = Fixture::with(git(BRANCH));
        let shown = RefCell::new(None);
        // The project is given by its number, and the user sees what that number is.
        let done = fixture.confirm(&ID.to_string(), &|target| {
            shown.replace(Some(target.clone()));
            Ok(format!("  {NAME}\n"))
        });
        assert_eq!(done.unwrap(), Done::Confirmed(NAME.to_owned()));
        assert_eq!(
            shown.take(),
            Some(Target {
                name: NAME.to_owned(),
                place: REPOSITORY.to_owned(),
                branch: Some(BRANCH.to_owned()),
                purpose: Purpose::Level2,
            })
        );
        assert!(fixture.consent().confirmed);
    }

    #[test]
    fn a_folder_has_no_branch_and_any_other_answer_changes_nothing() {
        let fixture = Fixture::with(folder(FOLDER));
        let shown = RefCell::new(None);
        for answer in ["yes", "ja", "y", "", "SHOP", "shop2"] {
            let done = fixture.confirm(&ID.to_string(), &|target| {
                shown.replace(Some(target.clone()));
                Ok(answer.to_owned())
            });
            assert_eq!(done.unwrap(), Done::Declined(NAME.to_owned()), "{answer}");
        }
        assert_eq!(shown.take().map(|target| target.branch), Some(None));
        assert_eq!(fixture.consent(), ConsentRecord::default());
    }

    #[test]
    fn nothing_is_stored_if_the_project_changed_while_the_user_was_asked() {
        let fixture = Fixture::with(folder(FOLDER));
        let moved = fixture.confirm(&ID.to_string(), &|_| {
            fixture
                .store()
                .save_project(&project(folder(OTHER_FOLDER)))
                .unwrap();
            Ok(NAME.to_owned())
        });
        assert_eq!(moved.unwrap_err().code(), ErrorCode::IndexerNotPermitted);
        assert_eq!(fixture.consent(), ConsentRecord::default());
        let other = Fixture::with(git(BRANCH));
        let switched = other.confirm(&ID.to_string(), &|_| {
            other.store().save_project(&project(git("main"))).unwrap();
            Ok(NAME.to_owned())
        });
        assert_eq!(switched.unwrap_err().code(), ErrorCode::IndexerNotPermitted);
        assert_eq!(other.consent(), ConsentRecord::default());
        assert!(other.root.path().exists());
    }

    #[test]
    fn a_name_with_control_or_direction_characters_is_not_shown_and_nobody_is_asked() {
        for name in [
            "a\nb",
            "a\u{1b}[2Jb",
            "ab\u{202E}cd",
            "a\u{2066}b",
            "a\u{200B}b",
        ] {
            let fixture = Fixture::with(folder(FOLDER));
            let mut renamed = project(folder(FOLDER));
            renamed.name = ProjectName::new(name).unwrap();
            fixture.store().save_project(&renamed).unwrap();
            let asked = RefCell::new(false);
            let refused = fixture.confirm(&ID.to_string(), &|_| {
                asked.replace(true);
                Ok(name.to_owned())
            });
            assert_eq!(refused.unwrap_err().code(), ErrorCode::IndexerNotPermitted);
            assert!(!asked.take(), "asked for {name:?}");
            assert_eq!(fixture.consent(), ConsentRecord::default());
        }
    }

    #[test]
    fn revoking_a_project_with_a_disguised_name_works_but_prints_its_id() {
        let fixture = Fixture::with(folder(FOLDER));
        level2::confirm(&principal::resolve(), &fixture.store(), ProjectId::new(ID)).unwrap();
        let mut renamed = project(folder(FOLDER));
        renamed.name = ProjectName::new("a\u{202E}b").unwrap();
        fixture.store().save_project(&renamed).unwrap();
        let action = Level2Action::Revoke {
            project: ID.to_string(),
        };
        let done = run(
            &action,
            &GlobalOptions::default(),
            &fixture.locations,
            &|_| Ok(String::new()),
        );
        assert_eq!(done.unwrap(), Done::Revoked(ID.to_string()));
        assert_eq!(fixture.consent(), ConsentRecord::default());
    }

    /// A project with Docker chosen and a root daemon released for it.
    fn with_released_root() -> Fixture {
        use codeskimr_cli::ContainerEngineArg;

        let fixture = Fixture::with(folder(FOLDER));
        let choose = Level2Action::Container {
            project: ID.to_string(),
            engine: Some(ContainerEngineArg::Docker),
        };
        container_action(&fixture, &choose).unwrap();
        container_action(&fixture, &root_action(false)).unwrap();
        fixture
    }

    #[test]
    fn the_container_commands_print_the_id_of_a_project_with_a_disguised_name() {
        let fixture = with_released_root();
        let mut renamed = project(folder(FOLDER));
        renamed.name = ProjectName::new("a\u{202E}b").unwrap();
        fixture.store().save_project(&renamed).unwrap();
        let withdrawn = container_action(&fixture, &root_action(true));
        assert_eq!(withdrawn.unwrap(), Done::RootWithdrawn(ID.to_string()));
        let forgotten = Level2Action::Container {
            project: ID.to_string(),
            engine: None,
        };
        let done = container_action(&fixture, &forgotten);
        assert_eq!(done.unwrap(), Done::Container(ID.to_string(), None));
    }

    #[test]
    fn a_root_release_without_an_engine_fails_before_the_question() {
        let fixture = Fixture::with(folder(FOLDER));
        let never = |_: &Target| -> Result<String, codeskimr_application::error::CodedError> {
            panic!("nobody is asked when there is nothing to release")
        };
        let action = root_action(false);
        let error = run(
            &action,
            &GlobalOptions::default(),
            &fixture.locations,
            &never,
        );
        assert_eq!(error.unwrap_err().code(), ErrorCode::IndexerNotConfirmed);
    }

    fn container_action(
        fixture: &Fixture,
        action: &Level2Action,
    ) -> Result<Done, codeskimr_application::error::CodedError> {
        run(
            action,
            &GlobalOptions::default(),
            &fixture.locations,
            &|_| Ok(NAME.to_owned()),
        )
    }

    #[test]
    fn the_engine_is_chosen_without_a_question_and_forgotten_again() {
        use codeskimr_application::ports::EngineKind;
        use codeskimr_cli::ContainerEngineArg;

        let fixture = Fixture::with(folder(FOLDER));
        let choose = |engine| Level2Action::Container {
            project: ID.to_string(),
            engine,
        };
        let done = container_action(&fixture, &choose(Some(ContainerEngineArg::Podman)));
        assert_eq!(
            done.unwrap(),
            Done::Container(NAME.to_owned(), Some(EngineKind::Podman))
        );
        let stored = fixture
            .store()
            .container_choice(ProjectId::new(ID))
            .unwrap();
        assert_eq!(stored.engine, Some(EngineKind::Podman));
        let done = container_action(&fixture, &choose(None));
        assert_eq!(done.unwrap(), Done::Container(NAME.to_owned(), None));
        assert_eq!(
            fixture
                .store()
                .container_choice(ProjectId::new(ID))
                .unwrap()
                .engine,
            None
        );
    }

    fn root_action(withdraw: bool) -> Level2Action {
        Level2Action::ContainerRoot {
            project: ID.to_string(),
            withdraw,
        }
    }

    fn released(fixture: &Fixture) -> bool {
        fixture
            .store()
            .container_choice(ProjectId::new(ID))
            .unwrap()
            .root_release
    }

    #[test]
    fn a_root_daemon_needs_a_chosen_engine_and_the_typed_name() {
        use codeskimr_cli::ContainerEngineArg;

        let fixture = Fixture::with(folder(FOLDER));
        // No engine yet: nothing to release.
        let refused = container_action(&fixture, &root_action(false)).unwrap_err();
        assert_eq!(refused.code(), ErrorCode::IndexerNotConfirmed);
        let choose = Level2Action::Container {
            project: ID.to_string(),
            engine: Some(ContainerEngineArg::Docker),
        };
        container_action(&fixture, &choose).unwrap();
        let shown = RefCell::new(None);
        let ask = |target: &Target| {
            shown.replace(Some(target.purpose));
            Ok("yes".to_owned())
        };
        let declined = run(
            &root_action(false),
            &GlobalOptions::default(),
            &fixture.locations,
            &ask,
        );
        assert_eq!(declined.unwrap(), Done::RootDeclined(NAME.to_owned()));
        assert_eq!(shown.take(), Some(Purpose::RootDaemon));
        assert!(!released(&fixture));
        let done = container_action(&fixture, &root_action(false));
        assert_eq!(done.unwrap(), Done::RootReleased(NAME.to_owned()));
        assert!(released(&fixture));
    }

    #[test]
    fn taking_the_root_release_back_asks_nothing() {
        let fixture = with_released_root();
        let never = |_: &Target| -> Result<String, codeskimr_application::error::CodedError> {
            panic!("nothing is asked when a release is taken back")
        };
        let done = run(
            &root_action(true),
            &GlobalOptions::default(),
            &fixture.locations,
            &never,
        );
        assert_eq!(done.unwrap(), Done::RootWithdrawn(NAME.to_owned()));
        assert!(!released(&fixture));
    }
}
