use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::{Config, ConfigLayer, LayerSource};
use codeskimr_application::error::CodedError;
use codeskimr_application::level2;
use codeskimr_application::ports::{
    ConsentGrant, ConsentRecord, ConsentStore, IndexJob, IndexLimits, IndexRunner, IndexerSpec,
    IndexerStatus, RunPermit, ToolIssue, ToolSeen, ToolSpec, ToolVersion,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    FolderPath, LanguageId, Principal, Project, ProjectId, ProjectName, ProjectSource,
};
use codeskimr_indexer::{FailureReason, IndexerError, ProcessIndexRunner};
use sysinfo::{Pid, ProcessesToUpdate, System};
use tempfile::TempDir;

const SECRET: &str = "CANARY-SECRET-VALUE";

fn mask(text: &str) -> String {
    text.replace(SECRET, "[redacted]")
}

fn fake_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake_indexer"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn spec(mode: &str) -> IndexerSpec {
    IndexerSpec {
        name: "fake".to_owned(),
        indexer: ToolSpec {
            program: "fake_indexer".to_owned(),
            version_args: vec!["--version".to_owned()],
            min_version: ToolVersion::parse("1.0.0").unwrap(),
            tested_version: None,
            npm_package: String::new(),
        },
        args: vec![
            mode.to_owned(),
            "{output}".to_owned(),
            "{project}/child.pid".to_owned(),
        ],
        env_allow: vec!["EXTRA_ALLOWED".to_owned(), "EXTRA_TOKEN".to_owned()],
        home_dirs: vec![
            ("FAKE_TOOL_HOME".to_owned(), HOME_TOOL_DIR.to_owned()),
            ("FAKE_MISSING_HOME".to_owned(), "does-not-exist".to_owned()),
            ("FAKE_TOKEN_HOME".to_owned(), HOME_TOOL_DIR.to_owned()),
        ],
        env: vec![("FIXED_BY_PACK".to_owned(), "yes".to_owned())],
        memory_env: vec![("HEAP_BY_PACK".to_owned(), "--heap={heap_mb}".to_owned())],
        install_hint: "install it".to_owned(),
        ..IndexerSpec::default()
    }
}

fn limits() -> IndexLimits {
    IndexLimits {
        timeout: Duration::from_secs(60),
        max_memory_bytes: 2 * 1024 * 1024 * 1024,
        max_output_bytes: 64 * 1024 * 1024,
    }
}

/// The folder below the real home that the pack of the tests asks for.
const HOME_TOOL_DIR: &str = ".faketool";

/// A home of the user with something in it that the indexer must not see by itself.
fn real_home() -> PathBuf {
    let home = std::env::temp_dir().join("codeskimr-indexer-test-home");
    std::fs::create_dir_all(home.join(HOME_TOOL_DIR)).unwrap();
    home
}

fn source_env(dir: &Path, inherit_path: bool) -> Vec<(OsString, OsString)> {
    let mut source: Vec<(OsString, OsString)> = std::env::vars_os()
        .filter(|(name, _)| {
            let name = name.to_string_lossy().to_uppercase();
            !["PATH", "HOME", "USERPROFILE"].contains(&name.as_str())
        })
        .collect();
    source.push(("HOME".into(), real_home().into_os_string()));
    source.push(("USERPROFILE".into(), real_home().into_os_string()));
    let real_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![dir.to_path_buf()];
    if inherit_path {
        paths.extend(std::env::split_paths(&real_path));
    }
    source.push(("PATH".into(), std::env::join_paths(paths).unwrap()));
    for (name, value) in [
        ("GITHUB_TOKEN", SECRET),
        ("CODESKIMR_MASTER", SECRET),
        ("MY_PASSWORD", SECRET),
        ("AWS_SECRET_ACCESS_KEY", SECRET),
        ("ANTHROPIC_API_KEY", SECRET),
        ("UNLISTED_VALUE", SECRET),
        ("EXTRA_TOKEN", SECRET),
        ("EXTRA_ALLOWED", "fine"),
    ] {
        source.push((name.into(), value.into()));
    }
    source
}

fn project_record(folder: &Path) -> Project {
    Project {
        id: ProjectId::new(1),
        name: ProjectName::new("app").unwrap(),
        source: ProjectSource::Folder(FolderPath::new(folder.to_str().unwrap()).unwrap()),
        layers: Vec::new(),
    }
}

/// A consent store that keeps the two flags in memory.
#[derive(Default)]
struct Flags(Mutex<(bool, bool)>);

impl ConsentStore for Flags {
    fn consent(&self, _: ProjectId) -> Result<ConsentRecord, CodedError> {
        let (enabled, confirmed) = *self.0.lock().unwrap();
        Ok(ConsentRecord { enabled, confirmed })
    }

    fn store_consent(&self, grant: &ConsentGrant) -> Result<(), CodedError> {
        let record = grant.record();
        *self.0.lock().unwrap() = (record.enabled, record.confirmed);
        Ok(())
    }
}

fn confirmed_store() -> Arc<dyn ConsentStore> {
    let store: Arc<dyn ConsentStore> = Arc::new(Flags::default());
    level2::confirm(&Principal::local_owner(), store.as_ref(), ProjectId::new(1)).unwrap();
    store
}

struct Fixture {
    store: Arc<dyn ConsentStore>,
    permit: RunPermit,
    project: TempDir,
    data: TempDir,
    runner: ProcessIndexRunner,
    language: LanguageId,
}

impl Fixture {
    fn new() -> Self {
        Self::build(TempDir::new().unwrap(), &fake_dir(), true)
    }

    /// `inherit_path` adds the `PATH` of the test process after `dir`. A test that needs `dir` to be
    /// the only place with the indexer must not: on Windows cargo puts `target/debug` into the
    /// `PATH` of every test process, and the real fake indexer lives there.
    fn build(project: TempDir, dir: &Path, inherit_path: bool) -> Self {
        let data = TempDir::new().unwrap();
        let source = source_env(dir, inherit_path);
        let runner =
            ProcessIndexRunner::new(data.path().to_path_buf(), mask).with_environment(source);
        let store = confirmed_store();
        let switch = ConfigLayer::parse(LayerSource::User, "[level2]\nenabled = true\n").unwrap();
        let config = Config::resolve(&[switch]).unwrap();
        let permit = level2::authorize_run(
            &Principal::local_owner(),
            &config.level2,
            &store,
            &project_record(project.path()),
            &FolderPath::new("unused").unwrap(),
        )
        .unwrap();
        Self {
            store,
            permit,
            project,
            data,
            runner,
            language: LanguageId::new("csharp").unwrap(),
        }
    }

    fn run_with(
        &self,
        spec: &IndexerSpec,
        limits: IndexLimits,
        cancel: &CancelToken,
    ) -> Result<codeskimr_application::ports::IndexArtifact, CodedError> {
        self.run_in(spec, limits, cancel, None)
    }

    /// The error of a run of `spec` that must fail.
    fn run_marked(&self, spec: &IndexerSpec) -> CodedError {
        self.run_with(spec, limits(), &CancelToken::new())
            .unwrap_err()
    }

    fn run_in(
        &self,
        spec: &IndexerSpec,
        limits: IndexLimits,
        cancel: &CancelToken,
        workspace: Option<&codeskimr_domain::RelativePath>,
    ) -> Result<codeskimr_application::ports::IndexArtifact, CodedError> {
        let job = IndexJob {
            language: &self.language,
            spec,
            limits,
            workspace,
            files: &[],
            permit: &self.permit,
        };
        self.runner.run(&job, cancel)
    }

    fn run(&self, mode: &str) -> Result<codeskimr_application::ports::IndexArtifact, CodedError> {
        self.run_with(&spec(mode), limits(), &CancelToken::new())
    }
}

fn failure_reason(error: &CodedError) -> Option<FailureReason> {
    match error.source()?.downcast_ref::<IndexerError>()? {
        IndexerError::Failed { reason, .. } => Some(reason.clone()),
        _ => None,
    }
}

/// The problem the check reports for a copy of the indexer that wants version 9.
fn too_old_issue(fixture: &Fixture) -> ToolIssue {
    let mut old = spec("ok");
    old.indexer.min_version = ToolVersion::parse("9.0.0").unwrap();
    let IndexerStatus::Unavailable { problems, .. } = fixture.runner.check(&old) else {
        panic!("ready");
    };
    problems.into_iter().next().expect("a problem").issue
}

fn code_of<T>(result: Result<T, CodedError>) -> ErrorCode {
    result.err().map(|error| error.code()).expect("an error")
}

fn data_dir_entries(fixture: &Fixture) -> usize {
    std::fs::read_dir(fixture.data.path()).unwrap().count()
}

#[test]
fn the_index_is_returned_and_its_folder_goes_with_the_artifact() {
    let fixture = Fixture::new();
    let artifact = fixture.run("ok").unwrap();
    assert_eq!(std::fs::read(artifact.path()).unwrap(), b"index");
    assert!(artifact.path().starts_with(fixture.data.path()));
    let path = artifact.path().to_path_buf();
    drop(artifact);
    assert!(!path.exists());
    assert_eq!(data_dir_entries(&fixture), 0);
}

#[test]
fn the_environment_holds_no_secret_and_nothing_unlisted() {
    let fixture = Fixture::new();
    let artifact = fixture.run("dump-env").unwrap();
    let text = std::fs::read_to_string(artifact.path()).unwrap();
    assert!(!text.contains(SECRET), "{text}");
    assert!(text.contains("EXTRA_ALLOWED=fine"));
    assert!(text.contains("FIXED_BY_PACK=yes"));
    // 75 % of the limit of 2 GiB.
    assert!(text.contains("HEAP_BY_PACK=--heap=1536"), "{text}");
    assert!(text.contains("PATH="));
    for name in [
        "GITHUB_TOKEN",
        "CODESKIMR_MASTER",
        "UNLISTED_VALUE",
        "EXTRA_TOKEN",
    ] {
        assert!(!text.contains(name), "{name} leaked");
    }
    let temp = text
        .lines()
        .find(|line| {
            line.to_uppercase().starts_with("TMPDIR=") || line.to_uppercase().starts_with("TEMP=")
        })
        .expect("a temporary folder");
    assert!(temp.contains(&fixture.data.path().to_string_lossy().into_owned()));
}

#[test]
fn the_indexer_gets_an_empty_home_and_only_the_folders_the_pack_names() {
    let fixture = Fixture::new();
    let artifact = fixture.run("dump-env").unwrap();
    let text = std::fs::read_to_string(artifact.path()).unwrap();
    let real = real_home();
    let line = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .map(PathBuf::from)
    };
    for name in ["HOME", "USERPROFILE"] {
        let home = line(name).expect("a home");
        assert!(home.starts_with(fixture.data.path()), "{name}: {home:?}");
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
    }
    assert_eq!(line("FAKE_TOOL_HOME"), Some(real.join(HOME_TOOL_DIR)));
    assert_eq!(line("FAKE_MISSING_HOME"), None);
    assert_eq!(line("HOMEPATH"), None);
    // A name that says "secret" is not passed even if the pack lists it.
    assert_eq!(line("FAKE_TOKEN_HOME"), None);
}

/// How a note of the runner names a process: its id and the second it started.
fn note_text(pid: u32) -> String {
    let mut system = System::new().unwrap();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let started = system.process(Pid::from_u32(pid)).unwrap().start_time();
    format!("{pid} {started}")
}

/// A run folder in the data folder of `fixture` as an application that died would leave it, with
/// an indexer (the stand-in, hanging) that is still running.
struct LeftBehind {
    folder: PathBuf,
    indexer: std::process::Child,
    /// A process the indexer started.
    child: u32,
}

impl LeftBehind {
    fn new(fixture: &Fixture, owner: &str) -> Self {
        let folder = fixture.data.path().join("level2-left-behind");
        std::fs::create_dir_all(folder.join("scratch")).unwrap();
        let pid_file = folder.join("child.pid");
        let indexer = std::process::Command::new(env!("CARGO_BIN_EXE_fake_indexer"))
            .args(["hang-with-child", "", &pid_file.to_string_lossy()])
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(15);
        while !pid_file.is_file() && Instant::now() < until {
            thread::sleep(Duration::from_millis(50));
        }
        // The file is written whole a moment after it appears.
        thread::sleep(Duration::from_millis(200));
        let child = std::fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        std::fs::write(folder.join("owner"), owner).unwrap();
        std::fs::write(folder.join("indexer"), note_text(indexer.id())).unwrap();
        Self {
            folder,
            indexer,
            child,
        }
    }
}

impl Drop for LeftBehind {
    fn drop(&mut self) {
        drop(self.indexer.kill());
        drop(self.indexer.wait());
        // The child of a left-behind indexer that a test did not end.
        let mut system = System::new().unwrap();
        system.refresh_processes(ProcessesToUpdate::All, true);
        if let Some(process) = system.process(Pid::from_u32(self.child)) {
            process.kill();
        }
    }
}

#[test]
fn what_a_killed_application_left_behind_is_ended_and_removed_at_the_next_run() {
    let fixture = Fixture::new();
    // The owner is a process that does not exist.
    let left = LeftBehind::new(&fixture, "4294967295 1");
    let pid = left.indexer.id();
    fixture.run("ok").unwrap();
    assert!(!left.folder.exists());
    assert!(
        wait_until_gone(pid),
        "the indexer of the dead application is still running"
    );
    assert!(
        wait_until_gone(left.child),
        "the child of that indexer is still running"
    );
}

#[test]
fn the_folder_of_a_running_application_is_left_alone() {
    let fixture = Fixture::new();
    let owner = note_text(std::process::id());
    let mut left = LeftBehind::new(&fixture, &owner);
    fixture.run("ok").unwrap();
    assert!(left.folder.exists());
    assert!(left.indexer.try_wait().unwrap().is_none());
}

#[test]
fn a_young_folder_without_a_note_is_left_alone() {
    let fixture = Fixture::new();
    let folder = fixture.data.path().join("level2-just-created");
    std::fs::create_dir(&folder).unwrap();
    fixture.run("ok").unwrap();
    assert!(folder.exists());
}

fn is_gone(pid: u32) -> bool {
    let mut system = System::new().unwrap();
    system.refresh_processes(ProcessesToUpdate::All, true);
    system.process(Pid::from_u32(pid)).is_none_or(|process| {
        format!("{:?}", process.status())
            .to_lowercase()
            .contains("zombie")
    })
}

fn wait_until_gone(pid: u32) -> bool {
    let until = Instant::now() + Duration::from_secs(15);
    while Instant::now() < until {
        if is_gone(pid) {
            return true;
        }
        thread::sleep(Duration::from_millis(100));
    }
    false
}

fn child_pid(fixture: &Fixture) -> u32 {
    let file = fixture.project.path().join("child.pid");
    let until = Instant::now() + Duration::from_secs(10);
    while !file.is_file() && Instant::now() < until {
        thread::sleep(Duration::from_millis(50));
    }
    std::fs::read_to_string(file)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn a_timeout_kills_the_indexer_and_the_child_it_started() {
    let fixture = Fixture::new();
    let short = IndexLimits {
        timeout: Duration::from_secs(2),
        ..limits()
    };
    let started = Instant::now();
    let result = fixture.run_with(&spec("hang-with-child"), short, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerTimeout);
    assert!(started.elapsed() < Duration::from_secs(30));
    assert!(wait_until_gone(child_pid(&fixture)), "the child survived");
    assert_eq!(data_dir_entries(&fixture), 0, "the output folder stayed");
}

/// The log of the whole test process. A scoped subscriber would miss events: another test may
/// have registered the places of the events before, when no subscriber was set.
fn process_log() -> &'static Mutex<Vec<u8>> {
    #[derive(Clone)]
    struct Shared(&'static Mutex<Vec<u8>>);
    impl std::io::Write for Shared {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Shared {
        type Writer = Self;
        fn make_writer(&'a self) -> Self {
            self.clone()
        }
    }
    static LOG: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_writer(Shared(&LOG))
            .with_ansi(false)
            .finish();
        tracing::subscriber::set_global_default(subscriber).unwrap();
    });
    &LOG
}

/// What the log of a timeout names: the project by its id, the indexer, the code and the end of
/// the console, after redaction (never a secret).
#[test]
fn a_timeout_is_logged_with_the_project_and_the_redacted_console() {
    let log = process_log();
    let fixture = Fixture::new();
    let short = IndexLimits {
        timeout: Duration::from_secs(2),
        ..limits()
    };
    let result = fixture.run_with(&spec("hang-with-output"), short, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerTimeout);
    let text = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    let line = text
        .lines()
        .find(|line| line.contains("restore stuck"))
        .unwrap_or_else(|| panic!("no log line with the console: {text}"));
    assert!(line.contains("project=1"), "{line}");
    assert!(line.contains("code=\"RES-502\""), "{line}");
    assert!(!line.contains(SECRET), "{line}");
}

/// A run ends with its leader: a helper that stays behind (a build server) must not make the run
/// wait for the timeout (RES-502), and it is killed with the group afterwards.
#[test]
fn a_run_ends_with_its_leader_although_a_child_keeps_running() {
    let fixture = Fixture::new();
    let short = IndexLimits {
        timeout: Duration::from_secs(60),
        ..limits()
    };
    let started = Instant::now();
    let result = fixture.run_with(&spec("ok-leaving-child"), short, &CancelToken::new());
    assert!(result.is_ok(), "the run failed: {:?}", result.err());
    assert!(started.elapsed() < Duration::from_secs(30));
    assert!(wait_until_gone(child_pid(&fixture)), "the child survived");
}

#[test]
fn cancelling_kills_the_indexer_and_the_child_it_started() {
    let fixture = Fixture::new();
    let token = CancelToken::new();
    let other = token.clone();
    let canceller = thread::spawn(move || {
        thread::sleep(Duration::from_millis(1500));
        other.cancel();
    });
    let result = fixture.run_with(&spec("hang-with-child"), limits(), &token);
    canceller.join().unwrap();
    assert_eq!(code_of(result), ErrorCode::ScanCancelled);
    assert!(wait_until_gone(child_pid(&fixture)), "the child survived");
}

#[test]
fn too_much_console_output_stops_the_indexer() {
    let fixture = Fixture::new();
    let small = IndexLimits {
        max_output_bytes: 1024 * 1024,
        ..limits()
    };
    let result = fixture.run_with(&spec("flood"), small, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerOutputTooLarge);
}

#[test]
fn too_large_files_in_the_output_folder_stop_the_indexer() {
    let fixture = Fixture::new();
    let small = IndexLimits {
        max_output_bytes: 1024 * 1024,
        ..limits()
    };
    let result = fixture.run_with(&spec("big-file"), small, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerOutputTooLarge);
}

#[test]
fn too_much_memory_stops_the_indexer() {
    let fixture = Fixture::new();
    let small = IndexLimits {
        max_memory_bytes: 100 * 1024 * 1024,
        ..limits()
    };
    let result = fixture.run_with(&spec("memory"), small, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerMemoryLimit);
}

#[test]
fn the_threads_of_an_indexer_do_not_multiply_its_memory() {
    // 80 MiB held by one process with 16 threads: a meter that counts every thread as a process
    // reads over 1 GiB and stops it (found by the acceptance measurement of level 2).
    let fixture = Fixture::new();
    let limit = IndexLimits {
        max_memory_bytes: 400 * 1024 * 1024,
        ..limits()
    };
    let result = fixture.run_with(&spec("threads"), limit, &CancelToken::new());
    assert!(result.is_ok(), "{:?}", result.err().map(|e| e.code()));
}

#[test]
fn a_failing_indexer_is_reported_with_its_redacted_output() {
    let fixture = Fixture::new();
    let error = fixture.run("fail").unwrap_err();
    assert_eq!(error.code(), ErrorCode::IndexerFailed);
    let cause = error
        .source()
        .and_then(|s| s.downcast_ref::<IndexerError>());
    let Some(IndexerError::Failed { reason, excerpt }) = cause else {
        panic!("not a failure: {cause:?}");
    };
    assert_eq!(*reason, FailureReason::Exit(Some(3)));
    assert!(excerpt.contains("restore failed"), "{excerpt}");
    assert!(!excerpt.contains(SECRET), "{excerpt}");
    assert!(!format!("{error:?}").contains(SECRET));
}

#[test]
fn a_failed_run_whose_output_names_a_memory_marker_is_a_memory_limit() {
    let fixture = Fixture::new();
    let error = fixture.run_marked(&IndexerSpec {
        memory_markers: vec!["restore failed".to_owned()],
        ..spec("fail")
    });
    assert_eq!(error.code(), ErrorCode::IndexerMemoryLimit);
    // The excerpt of the output stays with the error, so that the log can show it (#744).
    let cause = error
        .source()
        .and_then(|s| s.downcast_ref::<IndexerError>());
    let Some(IndexerError::MemoryLimit { excerpt }) = cause else {
        panic!("not a memory limit: {cause:?}");
    };
    assert!(excerpt.contains("restore failed"), "{excerpt}");
    assert!(!excerpt.contains(SECRET), "{excerpt}");
}

#[test]
fn a_failed_run_whose_output_says_nothing_to_index_is_a_hint_not_a_failure() {
    let fixture = Fixture::new();
    let error = fixture.run_marked(&IndexerSpec {
        empty_markers: vec!["restore failed".to_owned()],
        ..spec("fail")
    });
    assert_eq!(error.code(), ErrorCode::ScipTooLittleMaterial);
}

#[test]
fn a_scratch_file_the_run_left_behind_is_removed_but_one_that_was_there_stays() {
    let fixture = Fixture::new();
    let scratch = fixture.project.path().join("child.pid");
    let marked = IndexerSpec {
        scratch_files: vec!["child.pid".to_owned()],
        ..spec("leave-scratch")
    };
    assert!(
        fixture
            .run_with(&marked, limits(), &CancelToken::new())
            .is_err()
    );
    assert!(!scratch.exists(), "the run made it, so it goes");
    std::fs::write(&scratch, b"mine").unwrap();
    assert!(
        fixture
            .run_with(&marked, limits(), &CancelToken::new())
            .is_err()
    );
    assert!(scratch.exists(), "it was there before the run");
}

#[test]
fn an_indexer_that_writes_no_index_fails() {
    let fixture = Fixture::new();
    let error = fixture.run("no-index").unwrap_err();
    assert_eq!(failure_reason(&error), Some(FailureReason::NoIndex));
}

#[test]
fn a_missing_indexer_is_unavailable_and_nothing_runs() {
    let fixture = Fixture::new();
    let mut missing = spec("ok");
    missing.indexer.program = "no_such_indexer_for_codeskimr".to_owned();
    let status = fixture.runner.check(&missing);
    let IndexerStatus::Unavailable { problems, .. } = status else {
        panic!("ready");
    };
    assert_eq!(problems.len(), 1);
    assert_eq!(
        problems.first().map(|p| &p.issue),
        Some(&ToolIssue::Missing)
    );
    let result = fixture.run_with(&missing, limits(), &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerUnavailable);
}

#[test]
fn a_program_whose_version_command_fails_is_found_but_not_runnable() {
    let fixture = Fixture::new();
    let mut broken = spec("ok");
    // The fake indexer exits with an error for an argument it does not know, as the `rustup` shim
    // of a component that is not installed does (#402).
    broken.indexer.version_args = vec!["no-such-flag".to_owned()];
    let IndexerStatus::Unavailable { problems, .. } = fixture.runner.check(&broken) else {
        panic!("ready");
    };
    assert_eq!(
        problems.first().map(|p| &p.issue),
        Some(&ToolIssue::NotRunnable {
            output: String::new()
        })
    );
}

#[test]
fn an_indexer_older_than_required_is_unavailable() {
    let fixture = Fixture::new();
    assert!(matches!(
        too_old_issue(&fixture),
        ToolIssue::TooOld { found, .. } if found.contains("1.2.3")
    ));
    assert!(matches!(
        fixture.runner.check(&spec("ok")),
        IndexerStatus::Ready { .. }
    ));
}

#[test]
fn the_listing_knows_where_a_tool_is_found_and_nothing_for_a_tool_that_is_not() {
    let fixture = Fixture::new();
    let path = fixture.runner.locate("fake_indexer").unwrap();
    assert!(path.contains("fake_indexer"), "{path}");
    assert_eq!(fixture.runner.locate("no-such-tool-anywhere"), None);
}

#[test]
fn a_ready_tool_reports_the_version_it_printed() {
    let fixture = Fixture::new();
    let status = fixture.runner.check(&spec("ok"));
    assert_eq!(
        status.found(),
        [ToolSeen {
            program: "fake_indexer".to_owned(),
            version: ToolVersion::parse("1.2.3").unwrap(),
        }]
    );
}

#[test]
fn a_tool_that_is_fine_keeps_its_version_when_another_is_missing() {
    let fixture = Fixture::new();
    let mut spec = spec("ok");
    let mut gone = spec.indexer.clone();
    gone.program = "no_such_tool_for_codeskimr".to_owned();
    spec.toolchain = vec![gone];
    let status = fixture.runner.check(&spec);
    assert_eq!(status.problems().len(), 1);
    assert_eq!(status.found().len(), 1);
    assert_eq!(
        status.found().first().map(|seen| seen.program.as_str()),
        Some("fake_indexer")
    );
}

#[test]
fn a_program_inside_the_project_is_never_used() {
    let project = TempDir::new().unwrap();
    let bin = project.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_fake_indexer"));
    std::fs::copy(&exe, bin.join(exe.file_name().unwrap())).unwrap();
    // The only fake indexer on the path lives inside the project, as a hostile repository would
    // have it.
    let fixture = Fixture::build(project, &bin, false);
    assert_eq!(code_of(fixture.run("ok")), ErrorCode::IndexerUnavailable);
}

#[test]
fn too_deeply_nested_output_counts_as_too_large() {
    let fixture = Fixture::new();
    let small = IndexLimits {
        max_output_bytes: 512 * 1024 * 1024,
        ..limits()
    };
    let result = fixture.run_with(&spec("deep-dir"), small, &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerOutputTooLarge);
}

#[test]
fn a_secret_across_the_cut_of_the_excerpt_is_masked_before_it_is_cut() {
    let fixture = Fixture::new();
    let error = fixture.run("fail-long").unwrap_err();
    let cause = error
        .source()
        .and_then(|s| s.downcast_ref::<IndexerError>());
    let Some(IndexerError::Failed { excerpt, .. }) = cause else {
        panic!("not a failure: {cause:?}");
    };
    assert!(excerpt.len() <= 2048, "{}", excerpt.len());
    assert!(
        !excerpt.contains("CANARY") && !excerpt.contains("SECRET"),
        "{excerpt}"
    );
}

#[test]
fn the_version_output_in_a_problem_is_short_and_redacted() {
    let fixture = Fixture::new();
    let ToolIssue::TooOld { found, .. } = too_old_issue(&fixture) else {
        panic!("not too old");
    };
    assert!(found.len() <= 200);
}

#[test]
fn consent_withdrawn_after_the_permit_stops_the_run_before_it_starts() {
    let fixture = Fixture::new();
    level2::revoke(
        &Principal::local_owner(),
        fixture.store.as_ref(),
        ProjectId::new(1),
    )
    .unwrap();
    let result = fixture.run("ok");
    assert_eq!(code_of(result), ErrorCode::IndexerNotConfirmed);
    assert_eq!(data_dir_entries(&fixture), 0, "the output folder stayed");
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_the_index_is_not_an_index() {
    let fixture = Fixture::new();
    let error = fixture.run("link-index").unwrap_err();
    assert_eq!(failure_reason(&error), Some(FailureReason::NoIndex));
}

#[test]
fn a_workspace_below_the_project_is_the_folder_of_the_run() {
    let fixture = Fixture::new();
    std::fs::create_dir(fixture.project.path().join("cli")).unwrap();
    let folder = codeskimr_domain::RelativePath::new("cli").unwrap();
    let artifact = fixture
        .run_in(&spec("ok"), limits(), &CancelToken::new(), Some(&folder))
        .unwrap();
    assert_eq!(std::fs::read(artifact.path()).unwrap(), b"index");
}

#[test]
fn a_workspace_that_is_no_folder_of_the_project_is_refused() {
    let fixture = Fixture::new();
    let gone = codeskimr_domain::RelativePath::new("gone").unwrap();
    let error = fixture
        .run_in(&spec("ok"), limits(), &CancelToken::new(), Some(&gone))
        .unwrap_err();
    assert_eq!(failure_reason(&error), Some(FailureReason::Workspace));
}

#[cfg(unix)]
#[test]
fn a_workspace_that_is_a_link_out_of_the_project_is_refused() {
    let fixture = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), fixture.project.path().join("out")).unwrap();
    let folder = codeskimr_domain::RelativePath::new("out").unwrap();
    let error = fixture
        .run_in(&spec("ok"), limits(), &CancelToken::new(), Some(&folder))
        .unwrap_err();
    assert_eq!(failure_reason(&error), Some(FailureReason::Workspace));
}

#[test]
fn an_indexer_that_reads_a_compilation_database_never_runs_natively() {
    let fixture = Fixture::new();
    let mut native = spec("ok");
    native.container = Some(codeskimr_application::ports::ContainerPlan {
        compile_db: "compile_commands.json".to_owned(),
        ..Default::default()
    });
    let error = fixture
        .run_in(&native, limits(), &CancelToken::new(), None)
        .unwrap_err();
    assert_eq!(failure_reason(&error), Some(FailureReason::NeedsContainer));
}
