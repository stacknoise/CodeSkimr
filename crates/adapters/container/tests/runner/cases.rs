use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use codeskimr_application::{
    cancel::CancelToken,
    config::{Config, ConfigLayer, LayerSource},
    error::CodedError,
    level2,
    ports::{
        ConsentGrant, ConsentRecord, ConsentStore, ContainerChoice, ContainerEngine,
        ContainerGrant, ContainerPlan, CopyIn, CopyOut, EngineExit, EngineFailure, EngineKind,
        IndexJob, IndexLimits, IndexRunner, IndexerSpec, IndexerStatus, RunPermit, ToolIssue,
        ToolSpec,
    },
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_container::ContainerIndexRunner;
use codeskimr_domain::{
    FolderPath, LanguageId, Principal, Project, ProjectId, ProjectName, ProjectSource,
};
use tempfile::TempDir;

const DIGEST: &str = "ad989c1152c1e7ff0d307f1bbed4ecda03604ca3e60a044297eac10a66c1c51b";
const ROOT_INFO: &str = r#"{"SecurityOptions":["name=seccomp"],"OperatingSystem":"Ubuntu"}"#;
const ROOTLESS_INFO: &str = r#"{"SecurityOptions":["name=rootless"],"OperatingSystem":"Ubuntu"}"#;

/// What the engine does when it is asked to start the container.
#[derive(Clone)]
enum Behaviour {
    Exit(EngineExit),
    Fail(EngineFailure),
}

/// What goes wrong with the internal network and the proxy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EgressFault {
    None,
    NoNetwork,
    ProxyDown,
}

/// Where the daemon of the fake runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Here,
    Elsewhere,
}

struct FakeEngine {
    info: String,
    place: Place,
    image_present: bool,
    behaviour: Behaviour,
    index_bytes: usize,
    leftover: bool,
    volume_exists: bool,
    /// Runs when the project is copied in; a test withdraws the consent here.
    on_copy_in: Option<Box<dyn Fn() + Send + Sync>>,
    copied: Mutex<Vec<String>>,
    /// The files the runner wrote itself into the copy: path and bytes.
    injected: Mutex<Vec<(String, Vec<u8>)>>,
    calls: Mutex<Vec<String>>,
    created: Mutex<Vec<String>>,
    all_created: Mutex<Vec<Vec<String>>>,
    /// What goes wrong with the network and the proxy, if anything.
    egress: EgressFault,
    /// What the proxy container wrote.
    proxy_log: String,
    /// Runs of other processes that the engine still has objects of.
    others: Vec<String>,
    /// What `inspect` says instead of what the arguments of `create` asked for.
    inspect_says: Mutex<Option<String>>,
}

impl FakeEngine {
    fn new() -> Self {
        Self {
            info: ROOTLESS_INFO.to_owned(),
            place: Place::Here,
            image_present: true,
            behaviour: Behaviour::Exit(EngineExit {
                code: Some(0),
                out_of_memory: false,
            }),
            index_bytes: 8,
            leftover: false,
            volume_exists: false,
            on_copy_in: None,
            copied: Mutex::new(Vec::new()),
            injected: Mutex::new(Vec::new()),
            calls: Mutex::new(Vec::new()),
            created: Mutex::new(Vec::new()),
            all_created: Mutex::new(Vec::new()),
            egress: EgressFault::None,
            proxy_log: "listening\n".to_owned(),
            others: Vec::new(),
            inspect_says: Mutex::new(None),
        }
    }

    /// What a real engine would report for the container `name`: made from the arguments of the
    /// `create` that named it.
    fn described(&self, name: &str) -> String {
        let all = self.all_created.lock().unwrap();
        let args = all
            .iter()
            .find(|args| args.iter().any(|arg| arg == &format!("--name={name}")))
            .cloned()
            .unwrap_or_default();
        let value = |key: &str| {
            args.iter()
                .find_map(|arg| arg.strip_prefix(key))
                .unwrap_or_default()
                .to_owned()
        };
        let has = |flag: &str| args.iter().any(|arg| arg == flag);
        let volume = value("--volume=");
        let binds = if volume.is_empty() {
            vec![]
        } else {
            vec![volume]
        };
        serde_json::json!({
            "Config": {"User": value("--user=")},
            "HostConfig": {
                "ReadonlyRootfs": has("--read-only"),
                "Privileged": false,
                "CapDrop": if has("--cap-drop=all") { vec!["ALL"] } else { vec![] },
                "CapAdd": null,
                "SecurityOpt": if has("--security-opt=no-new-privileges") { vec!["no-new-privileges"] } else { vec![] },
                "NetworkMode": value("--network="),
                "Binds": binds,
                "Devices": [],
                "Memory": limit(&args, "--memory=", 1024 * 1024),
                "MemorySwap": limit(&args, "--memory-swap=", 1024 * 1024),
                "NanoCpus": limit(&args, "--cpus=", 1_000_000_000),
                "PidsLimit": limit(&args, "--pids-limit=", 1),
            }
        })
        .to_string()
    }

    fn note(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

/// A limit of the arguments as an engine reports it: in bytes, billionths or a count; -1 for none.
fn limit(args: &[String], key: &str, unit: i64) -> i64 {
    args.iter()
        .find_map(|arg| arg.strip_prefix(key))
        .and_then(|text| text.trim_end_matches('m').parse::<i64>().ok())
        .map_or(-1, |number| number * unit)
}

impl ContainerEngine for FakeEngine {
    fn kind(&self) -> EngineKind {
        EngineKind::Docker
    }

    fn info(&self) -> Result<String, EngineFailure> {
        self.note("info");
        Ok(self.info.clone())
    }

    fn is_local(&self) -> Result<bool, EngineFailure> {
        self.note("is_local");
        Ok(self.place == Place::Here)
    }

    fn has_image(&self, _image: &str) -> Result<bool, EngineFailure> {
        self.note("has_image");
        Ok(self.image_present)
    }

    fn inspect(&self, name: &str) -> Result<String, EngineFailure> {
        self.note("inspect");
        let said = self.inspect_says.lock().unwrap().clone();
        Ok(said.unwrap_or_else(|| self.described(name)))
    }

    fn create_volume(&self, _name: &str, _run_id: &str) -> Result<(), EngineFailure> {
        self.note("create_volume");
        if self.volume_exists {
            return Err(EngineFailure::Failed("the volume exists".to_owned()));
        }
        Ok(())
    }

    fn create_network(&self, name: &str, _run_id: &str, subnet: &str) -> Result<(), EngineFailure> {
        self.note(&format!("create_network {name} {subnet}"));
        if self.egress == EgressFault::NoNetwork {
            Err(EngineFailure::Failed("no network".to_owned()))
        } else {
            Ok(())
        }
    }

    fn attach_outside(&self, name: &str) -> Result<(), EngineFailure> {
        self.note(&format!("attach_outside {name}"));
        Ok(())
    }

    fn start_background(&self, name: &str) -> Result<(), EngineFailure> {
        self.note(&format!("start_background {name}"));
        Ok(())
    }

    fn is_running(&self, _name: &str) -> Result<bool, EngineFailure> {
        self.note("is_running");
        Ok(self.egress != EgressFault::ProxyDown)
    }

    fn logs(&self, _name: &str) -> Result<String, EngineFailure> {
        self.note("logs");
        Ok(self.proxy_log.clone())
    }

    fn create(&self, args: &[String]) -> Result<String, EngineFailure> {
        self.note("create");
        *self.created.lock().unwrap() = args.to_vec();
        self.all_created.lock().unwrap().push(args.to_vec());
        // The fake names a container by its name, which is also what `described` looks up.
        Ok(args
            .iter()
            .find_map(|arg| arg.strip_prefix("--name="))
            .unwrap_or_default()
            .to_owned())
    }

    fn copy_in(&self, job: &CopyIn<'_>, _cancel: &CancelToken) -> Result<(), EngineFailure> {
        self.note(&format!("copy_in {}", job.work));
        *self.copied.lock().unwrap() = job.files.iter().map(|f| f.as_str().to_owned()).collect();
        *self.injected.lock().unwrap() = job
            .injected
            .iter()
            .map(|file| (file.path.as_str().to_owned(), file.bytes.to_vec()))
            .collect();
        if let Some(hook) = &self.on_copy_in {
            hook();
        }
        Ok(())
    }

    fn start(
        &self,
        _name: &str,
        _limit: Duration,
        _cancel: &CancelToken,
    ) -> Result<EngineExit, EngineFailure> {
        self.note("start");
        match &self.behaviour {
            Behaviour::Exit(exit) => Ok(exit.clone()),
            Behaviour::Fail(failure) => Err(failure.clone()),
        }
    }

    fn copy_out(&self, job: &CopyOut<'_>, _cancel: &CancelToken) -> Result<(), EngineFailure> {
        self.note("copy_out");
        if self.index_bytes as u64 > job.max_bytes {
            return Err(EngineFailure::TooLarge);
        }
        std::fs::write(job.to, vec![7_u8; self.index_bytes])
            .map_err(|e| EngineFailure::Failed(e.to_string()))
    }

    fn leftover_runs(&self) -> Result<Vec<String>, EngineFailure> {
        self.note("leftover_runs");
        Ok(self.others.clone())
    }

    fn remove_run(&self, run_id: &str) -> bool {
        self.note(&format!("remove_run {run_id}"));
        !self.leftover
    }
}

/// A consent store that keeps the two flags and the container choice in memory.
#[derive(Default)]
struct Flags {
    enabled: AtomicBool,
    confirmed: AtomicBool,
    choice: Mutex<ContainerChoice>,
}

impl ConsentStore for Flags {
    fn consent(&self, _: ProjectId) -> Result<ConsentRecord, CodedError> {
        Ok(ConsentRecord {
            enabled: self.enabled.load(Ordering::SeqCst),
            confirmed: self.confirmed.load(Ordering::SeqCst),
        })
    }

    fn store_consent(&self, grant: &ConsentGrant) -> Result<(), CodedError> {
        self.enabled.store(grant.record().enabled, Ordering::SeqCst);
        self.confirmed
            .store(grant.record().confirmed, Ordering::SeqCst);
        Ok(())
    }

    fn container_choice(&self, _: ProjectId) -> Result<ContainerChoice, CodedError> {
        Ok(*self.choice.lock().unwrap())
    }

    fn store_container(&self, grant: &ContainerGrant) -> Result<(), CodedError> {
        *self.choice.lock().unwrap() = grant.choice();
        Ok(())
    }
}

struct Fixture {
    store: Arc<dyn ConsentStore>,
    permit: RunPermit,
    project: TempDir,
    data: TempDir,
    language: LanguageId,
}

/// A project with source files, and with what must never reach the container.
fn write_project(root: &Path) {
    for (path, text) in [
        ("pom.xml", "<project/>"),
        ("src/A.java", "class A {}"),
        (".git/config", "[core]"),
        (".env", "TOKEN=x"),
        (".M2/settings.xml", "x"),
        ("gradle.properties", "x"),
        ("prod.tfvars", "x"),
        ("keys/server.pem", "key"),
        (".claude/settings.json", "{}"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
}

impl Fixture {
    fn new() -> Self {
        let project = TempDir::new().unwrap();
        write_project(project.path());
        let store: Arc<dyn ConsentStore> = Arc::new(Flags::default());
        let owner = Principal::local_owner();
        level2::confirm(&owner, store.as_ref(), ProjectId::new(1)).unwrap();
        level2::choose_container(
            &owner,
            store.as_ref(),
            ProjectId::new(1),
            EngineKind::Docker,
        )
        .unwrap();
        let switch = ConfigLayer::parse(LayerSource::User, "[level2]\nenabled = true\n").unwrap();
        let config = Config::resolve(&[switch]).unwrap();
        let record = Project {
            id: ProjectId::new(1),
            name: ProjectName::new("app").unwrap(),
            source: ProjectSource::Folder(
                FolderPath::new(project.path().to_str().unwrap()).unwrap(),
            ),
            layers: Vec::new(),
        };
        let permit = level2::authorize_run(
            &Principal::local_owner(),
            &config.level2,
            &store,
            &record,
            &FolderPath::new("unused").unwrap(),
        )
        .unwrap();
        Self {
            store,
            permit,
            project,
            data: TempDir::new().unwrap(),
            language: LanguageId::new("java").unwrap(),
        }
    }

    fn runner(&self, engine: &Arc<FakeEngine>) -> ContainerIndexRunner {
        let engine: Arc<dyn ContainerEngine> = Arc::clone(engine) as Arc<dyn ContainerEngine>;
        ContainerIndexRunner::new(engine, self.data.path().to_path_buf())
    }

    fn run(
        &self,
        runner: &ContainerIndexRunner,
        spec: &IndexerSpec,
        cancel: &CancelToken,
    ) -> Result<codeskimr_application::ports::IndexArtifact, CodedError> {
        let job = IndexJob {
            language: &self.language,
            spec,
            limits: IndexLimits {
                timeout: Duration::from_secs(60),
                max_memory_bytes: 2048 * 1024 * 1024,
                max_output_bytes: 1024,
            },
            workspace: None,
            files: &[],
            permit: &self.permit,
        };
        runner.run(&job, cancel)
    }
}

fn spec() -> IndexerSpec {
    IndexerSpec {
        name: "scip-java".to_owned(),
        indexer: ToolSpec {
            program: "scip-java".to_owned(),
            ..ToolSpec::default()
        },
        args: vec![
            "index".to_owned(),
            "--output".to_owned(),
            "{output}".to_owned(),
            "{project}".to_owned(),
        ],
        container: Some(ContainerPlan {
            image: format!("ghcr.io/scip-code/scip-java@sha256:{DIGEST}"),
            ..ContainerPlan::default()
        }),
        ..IndexerSpec::default()
    }
}

/// Runs once against `engine` and returns the engine and the code the run ended with.
fn ends_with(engine: FakeEngine) -> (Arc<FakeEngine>, ErrorCode) {
    let fixture = Fixture::new();
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    let code = code_of(fixture.run(&runner, &spec(), &CancelToken::new()));
    (engine, code)
}

fn code_of(result: Result<codeskimr_application::ports::IndexArtifact, CodedError>) -> ErrorCode {
    result.expect_err("the run fails").code()
}

#[test]
fn a_run_copies_the_project_in_and_the_index_out_and_removes_everything() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    let artifact = fixture.run(&runner, &spec(), &CancelToken::new()).unwrap();
    assert_eq!(std::fs::read(artifact.path()).unwrap().len(), 8);
    let calls = engine.calls();
    assert!(calls.last().unwrap().starts_with("remove_run"));
    for call in [
        "create_volume",
        "create",
        "copy_in /work",
        "start",
        "copy_out",
    ] {
        assert!(calls.contains(&call.to_owned()), "{call}");
    }
    let args = engine.created.lock().unwrap().join(" ");
    assert!(args.contains("--network=none"));
    assert!(args.contains("--volume=codeskimr-"));
    assert!(args.contains("scip-java index --output /work/output/index.scip /work/project"));
}

#[test]
fn a_missing_image_starts_nothing() {
    let fixture = Fixture::new();
    let mut missing = FakeEngine::new();
    missing.image_present = false;
    let missing = Arc::new(missing);
    let runner = fixture.runner(&missing);
    match runner.check(&spec()) {
        IndexerStatus::Unavailable { problems, .. } => {
            assert_eq!(problems[0].issue, ToolIssue::Missing);
        }
        IndexerStatus::Ready { .. } => panic!("the image is missing"),
    }
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    assert!(!missing.calls().contains(&"create".to_owned()));
}

#[test]
fn a_container_that_the_engine_made_differently_is_never_started() {
    let fixture = Fixture::new();
    let mut weaker = FakeEngine::new();
    // The engine reports a root file system that is not read only and a root user.
    weaker.inspect_says = Mutex::new(Some(
        r#"{"Config":{"User":"0"},"HostConfig":{"ReadonlyRootfs":false}}"#.to_owned(),
    ));
    let weaker = Arc::new(weaker);
    let runner = fixture.runner(&weaker);
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerFailed
    );
    let calls = weaker.calls();
    assert!(calls.contains(&"inspect".to_owned()));
    assert!(!calls.iter().any(|call| call.starts_with("start")));
}

#[test]
fn leftovers_of_a_dead_run_are_removed_and_a_run_that_is_alive_is_not_touched() {
    let fixture = Fixture::new();
    let tag = codeskimr_container::owner_tag(fixture.data.path());
    let dead = format!("{tag}000000000000000000000001");
    let alive = format!("{tag}000000000000000000000002");
    // A run that another program made on the same engine (another data folder) has no lock file
    // here and looks dead, but it is not ours and stays.
    let foreign = "ffffffff0000000000000000000000f1".to_owned();
    // The other process that is alive holds the lock of its run; the dead one left no lock.
    let folder = fixture.data.path().join("container-runs");
    std::fs::create_dir_all(&folder).unwrap();
    let held = std::fs::File::create(folder.join(format!("{alive}.lock"))).unwrap();
    fs4::FileExt::try_lock(&held).unwrap();
    let mut engine = FakeEngine::new();
    engine.others = vec![dead.clone(), alive.clone(), foreign.clone()];
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    assert!(fixture.run(&runner, &spec(), &CancelToken::new()).is_ok());
    let calls = engine.calls();
    assert!(calls.contains(&format!("remove_run {dead}")), "{calls:?}");
    assert!(!calls.contains(&format!("remove_run {alive}")), "{calls:?}");
    assert!(
        !calls.contains(&format!("remove_run {foreign}")),
        "{calls:?}"
    );
    // The lock of the run itself is gone with the run.
    assert!(folder.join(format!("{alive}.lock")).exists());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
}

#[test]
fn a_root_daemon_runs_only_with_the_release_of_the_owner_for_this_project() {
    let fixture = Fixture::new();
    let mut root = FakeEngine::new();
    root.info = ROOT_INFO.to_owned();
    let root = Arc::new(root);
    let runner = fixture.runner(&root);
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    assert!(!root.calls().contains(&"create".to_owned()));
    let owner = Principal::local_owner();
    level2::release_root_daemon(&owner, fixture.store.as_ref(), ProjectId::new(1)).unwrap();
    assert!(fixture.run(&runner, &spec(), &CancelToken::new()).is_ok());
    // Taking the consent back takes the release back: the next run starts nothing again.
    level2::revoke(&owner, fixture.store.as_ref(), ProjectId::new(1)).unwrap();
    let before = root.calls().len();
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerNotConfirmed
    );
    assert_eq!(root.calls().len(), before);
}

#[test]
fn a_project_without_a_chosen_engine_starts_nothing() {
    let fixture = Fixture::new();
    let owner = Principal::local_owner();
    level2::clear_container(&owner, fixture.store.as_ref(), ProjectId::new(1), true).unwrap();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    assert_eq!(engine.calls(), Vec::<String>::new());
}

#[test]
fn a_daemon_on_another_machine_starts_nothing_and_gets_no_project() {
    let fixture = Fixture::new();
    let mut remote = FakeEngine::new();
    remote.place = Place::Elsewhere;
    let remote = Arc::new(remote);
    let runner = fixture.runner(&remote);
    assert!(matches!(
        runner.check(&spec()),
        IndexerStatus::Unavailable { .. }
    ));
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    let calls = remote.calls();
    assert!(!calls.contains(&"create".to_owned()));
    assert!(!calls.iter().any(|call| call.starts_with("copy_in")));
}

/// A provider whose engine program cannot be found.
struct NoProgram;

impl codeskimr_container::EngineProvider for NoProgram {
    fn engine(
        &self,
        _kind: EngineKind,
        _avoid: &Path,
    ) -> Result<Arc<dyn ContainerEngine>, EngineFailure> {
        Err(EngineFailure::Unavailable("not found".to_owned()))
    }
}

#[test]
fn an_engine_program_that_is_not_found_starts_nothing() {
    let fixture = Fixture::new();
    let runner = codeskimr_container::ContainerIndexRunner::with_provider(
        Arc::new(NoProgram),
        fixture.data.path().to_path_buf(),
    );
    match runner.check(&spec()) {
        IndexerStatus::Unavailable { problems, .. } => {
            assert!(matches!(problems[0].issue, ToolIssue::NotRunnable { .. }));
        }
        IndexerStatus::Ready { .. } => panic!("no engine program"),
    }
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
}

#[test]
fn a_language_without_a_container_plan_or_with_a_tag_is_unavailable() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    let mut none = spec();
    none.container = None;
    assert_eq!(
        code_of(fixture.run(&runner, &none, &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    let mut tag = spec();
    tag.container = Some(ContainerPlan {
        image: "ghcr.io/scip-code/scip-java:latest".to_owned(),
        ..ContainerPlan::default()
    });
    assert_eq!(
        code_of(fixture.run(&runner, &tag, &CancelToken::new())),
        ErrorCode::IndexerUnavailable
    );
    assert!(engine.calls().is_empty() || !engine.calls().contains(&"create".to_owned()));
}

#[test]
fn every_way_a_run_can_end_early_is_an_error_and_cleans_up() {
    let exit = |code, out_of_memory| {
        Behaviour::Exit(EngineExit {
            code,
            out_of_memory,
        })
    };
    let gone = || Behaviour::Fail(EngineFailure::Unavailable("gone".to_owned()));
    let cases = [
        (
            Behaviour::Fail(EngineFailure::TimedOut),
            ErrorCode::IndexerTimeout,
        ),
        (
            Behaviour::Fail(EngineFailure::Cancelled),
            ErrorCode::ScanCancelled,
        ),
        (gone(), ErrorCode::IndexerFailed),
        (exit(Some(1), false), ErrorCode::IndexerFailed),
        (exit(None, true), ErrorCode::IndexerMemoryLimit),
    ];
    for (behaviour, expected) in cases {
        let fixture = Fixture::new();
        let mut engine = FakeEngine::new();
        engine.behaviour = behaviour;
        let engine = Arc::new(engine);
        let runner = fixture.runner(&engine);
        let result = fixture.run(&runner, &spec(), &CancelToken::new());
        assert_eq!(code_of(result), expected);
        assert!(engine.calls().last().unwrap().starts_with("remove_run"));
        assert!(!engine.calls().contains(&"copy_out".to_owned()));
    }
}

#[test]
fn a_cancel_before_the_start_creates_nothing() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(
        code_of(fixture.run(&runner, &spec(), &cancel)),
        ErrorCode::ScanCancelled
    );
    assert!(!engine.calls().contains(&"create".to_owned()));
}

#[test]
fn a_too_large_index_is_refused() {
    let mut engine = FakeEngine::new();
    engine.index_bytes = 4096;
    let (_, code) = ends_with(engine);
    assert_eq!(code, ErrorCode::IndexerOutputTooLarge);
}

#[test]
fn consent_withdrawn_before_the_run_starts_nothing() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    level2::revoke(
        &Principal::local_owner(),
        fixture.store.as_ref(),
        ProjectId::new(1),
    )
    .unwrap();
    let error = code_of(fixture.run(&runner, &spec(), &CancelToken::new()));
    assert_eq!(error, ErrorCode::IndexerNotConfirmed);
    assert_eq!(engine.calls(), Vec::<String>::new());
}

#[test]
fn consent_withdrawn_while_the_project_is_copied_stops_the_run_before_the_container_starts() {
    let fixture = Fixture::new();
    let store = Arc::clone(&fixture.store);
    let mut engine = FakeEngine::new();
    engine.on_copy_in = Some(Box::new(move || {
        level2::revoke(&Principal::local_owner(), store.as_ref(), ProjectId::new(1)).unwrap();
    }));
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    let error = code_of(fixture.run(&runner, &spec(), &CancelToken::new()));
    assert_eq!(error, ErrorCode::IndexerNotConfirmed);
    assert!(!engine.calls().contains(&"start".to_owned()));
    assert!(engine.calls().last().unwrap().starts_with("remove_run"));
}

#[test]
fn only_the_regular_files_of_the_project_get_in_and_never_secrets_or_version_control() {
    let engine = succeeds_with(&spec());
    assert_eq!(*engine.copied.lock().unwrap(), ["pom.xml", "src/A.java"]);
}

#[test]
fn an_existing_volume_is_refused_and_cleaned_up() {
    let mut engine = FakeEngine::new();
    engine.volume_exists = true;
    let (engine, code) = ends_with(engine);
    assert_eq!(code, ErrorCode::IndexerFailed);
    assert!(!engine.calls().contains(&"start".to_owned()));
    assert!(engine.calls().last().unwrap().starts_with("remove_run"));
}

#[test]
fn run_ids_are_random_and_a_leftover_after_the_clean_up_does_not_hide_the_result() {
    let fixture = Fixture::new();
    let mut engine = FakeEngine::new();
    engine.leftover = true;
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    assert!(fixture.run(&runner, &spec(), &CancelToken::new()).is_ok());
    let first = engine.created.lock().unwrap().join(" ");
    assert!(fixture.run(&runner, &spec(), &CancelToken::new()).is_ok());
    assert_ne!(first, engine.created.lock().unwrap().join(" "));
}

const PROXY_DIGEST_MARK: &str = "codeskimr-egress@sha256:";

/// A plan with hosts, as the pack of a language with a restore names them.
fn filtered_spec() -> IndexerSpec {
    let mut filtered = spec();
    filtered.container = Some(ContainerPlan {
        image: format!("ghcr.io/scip-code/scip-java@sha256:{DIGEST}"),
        env: vec![(
            "JAVA_TOOL_OPTIONS".to_owned(),
            "-Dhttps.proxyHost={proxy_host} -Dhttps.proxyPort={proxy_port}".to_owned(),
        )],
        allowed_hosts: vec![
            "repo.maven.apache.org".to_owned(),
            "plugins.gradle.org".to_owned(),
        ],
        ..ContainerPlan::default()
    });
    filtered
}

#[test]
fn a_run_with_hosts_gets_an_internal_network_a_proxy_and_no_other_way_out() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture
        .run(&runner, &filtered_spec(), &CancelToken::new())
        .unwrap();
    let calls = engine.calls();
    let position = |start: &str| calls.iter().position(|c| c.starts_with(start)).unwrap();
    // The network exists before the proxy, the proxy runs before the project is copied in.
    assert!(position("create_network") < position("attach_outside"));
    assert!(position("attach_outside") < position("start_background"));
    assert!(position("start_background") < position("copy_in"));
    assert!(calls.last().unwrap().starts_with("remove_run"));
    assert_proxy_and_indexer_arguments(&engine);
}

/// The arguments of the two containers: both only in the internal network, the proxy on a fixed
/// address, the indexer with no way to look up names and the proxy named in its environment.
fn assert_proxy_and_indexer_arguments(engine: &FakeEngine) {
    let calls = engine.calls();
    let created = engine.all_created.lock().unwrap().clone();
    assert_eq!(created.len(), 2);
    let (proxy, indexer) = (created[0].join(" "), created[1].join(" "));
    let network = calls
        .iter()
        .find_map(|c| c.strip_prefix("create_network "))
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_owned();
    for args in [&proxy, &indexer] {
        assert!(args.contains(&format!("--network={network}")), "{args}");
        assert!(!args.contains("--network=none"));
    }
    // The proxy listens on its own fixed address, the indexer has no route for names.
    assert!(proxy.contains(PROXY_DIGEST_MARK));
    assert!(proxy.contains("--ip=10."));
    assert!(proxy.contains("--allow repo.maven.apache.org,plugins.gradle.org"));
    assert!(indexer.contains("--dns=192.0.2.1"));
    assert!(!indexer.contains("--ip="));
    let address = proxy
        .split("--listen ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap();
    assert!(indexer.contains(&format!("--env=HTTPS_PROXY=http://{address}")));
    let host = address.split(':').next().unwrap();
    assert!(indexer.contains(&format!("-Dhttps.proxyHost={host} -Dhttps.proxyPort=3128")));
}

/// Runs `spec` once against a fake that works and returns the fake.
fn succeeds_with(spec: &IndexerSpec) -> Arc<FakeEngine> {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture.run(&runner, spec, &CancelToken::new()).unwrap();
    engine
}

/// Runs the filtered `spec` against a fake with `fault`; returns the fake and the code.
fn fails_with(fault: EgressFault) -> (Arc<FakeEngine>, ErrorCode) {
    let mut engine = FakeEngine::new();
    engine.egress = fault;
    let fixture = Fixture::new();
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    let result = fixture.run(&runner, &filtered_spec(), &CancelToken::new());
    (engine, code_of(result))
}

#[test]
fn a_run_without_hosts_has_no_network_and_no_proxy() {
    let calls = succeeds_with(&spec()).calls();
    assert!(!calls.iter().any(|c| c.starts_with("create_network")));
    assert!(!calls.iter().any(|c| c.starts_with("start_background")));
}

#[test]
fn a_pack_with_network_off_has_no_network_even_if_hosts_are_named() {
    let mut off = spec();
    off.network_off = true;
    off.container.as_mut().unwrap().allowed_hosts = vec!["repo.example.org".to_owned()];
    let engine = succeeds_with(&off);
    let calls = engine.calls();
    assert!(!calls.iter().any(|c| c.starts_with("create_network")));
    assert!(!calls.iter().any(|c| c.starts_with("start_background")));
    let args = engine.created.lock().unwrap().join(" ");
    assert!(args.contains("--network=none"), "{args}");
}

#[test]
fn a_missing_proxy_image_starts_nothing_and_names_the_image() {
    let fixture = Fixture::new();
    let mut engine = FakeEngine::new();
    engine.image_present = false;
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    let status = runner.check(&filtered_spec());
    let IndexerStatus::Unavailable { problems, .. } = status else {
        panic!("the check should fail");
    };
    let programs: Vec<&str> = problems.iter().map(|p| p.program.as_str()).collect();
    assert!(programs.iter().any(|p| p.contains("scip-java")));
    assert!(programs.iter().any(|p| p.contains("codeskimr-egress")));
}

#[test]
fn a_proxy_that_does_not_run_stops_the_run_before_the_project_is_copied() {
    let (engine, code) = fails_with(EgressFault::ProxyDown);
    assert_eq!(code, ErrorCode::IndexerFailed);
    let calls = engine.calls();
    assert!(!calls.iter().any(|c| c.starts_with("copy_in")));
    assert!(calls.last().unwrap().starts_with("remove_run"));
}

#[test]
fn a_network_that_cannot_be_made_stops_the_run_without_a_direct_connection() {
    let (engine, code) = fails_with(EgressFault::NoNetwork);
    assert_eq!(code, ErrorCode::IndexerFailed);
    let calls = engine.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("create_network"))
            .count(),
        4
    );
    assert!(!calls.contains(&"create".to_owned()));
    assert!(calls.last().unwrap().starts_with("remove_run"));
}

#[test]
fn the_refused_targets_of_the_proxy_are_read_after_the_run() {
    let fixture = Fixture::new();
    let mut engine = FakeEngine::new();
    engine.proxy_log = "listening\nrefused evil.example:443\n".to_owned();
    let engine = Arc::new(engine);
    let runner = fixture.runner(&engine);
    fixture
        .run(&runner, &filtered_spec(), &CancelToken::new())
        .unwrap();
    assert!(engine.calls().contains(&"logs".to_owned()));
}

/// A spec like [`spec`] for an indexer that needs the compilation database.
fn database_spec() -> IndexerSpec {
    let mut with = spec();
    with.container = Some(ContainerPlan {
        compile_db: "compile_commands.json".to_owned(),
        ..with.container.unwrap_or_default()
    });
    with
}

/// Writes a database into the project of `fixture`; `{root}` stands for the folder of the project.
fn write_database(fixture: &Fixture, flags: &str) {
    let root = fixture.project.path().to_string_lossy().into_owned();
    let text = serde_json::json!([{
        "directory": root,
        "file": format!("{root}/src/a.c"),
        "command": format!("gcc {flags} -I{root}/include -c {root}/src/a.c"),
    }])
    .to_string();
    std::fs::write(fixture.project.path().join("compile_commands.json"), text).unwrap();
}

#[test]
fn the_runner_gives_the_container_the_checked_database_with_the_paths_of_the_container() {
    let fixture = Fixture::new();
    write_database(&fixture, "-DX=1");
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture
        .run(&runner, &database_spec(), &CancelToken::new())
        .unwrap();
    let injected = engine.injected.lock().unwrap().clone();
    assert_eq!(injected.len(), 1);
    assert_eq!(injected[0].0, "compile_commands.json");
    let text = String::from_utf8(injected[0].1.clone()).unwrap();
    assert!(text.contains("/work/project/src/a.c"), "{text}");
    assert!(text.contains("-I/work/project/include"), "{text}");
    assert!(
        !text.contains(&*fixture.project.path().to_string_lossy()),
        "{text}"
    );
}

#[test]
fn a_database_at_a_place_the_owner_named_is_taken_before_the_usual_ones_and_not_copied() {
    let fixture = Fixture::new();
    write_database(&fixture, "-DX=1");
    let root = fixture.project.path().to_string_lossy().into_owned();
    std::fs::create_dir_all(fixture.project.path().join("out/debug")).unwrap();
    let text = serde_json::json!([{
        "directory": root,
        "file": format!("{root}/src/b.c"),
        "command": format!("gcc -DOWNER=1 -c {root}/src/b.c"),
    }])
    .to_string();
    std::fs::write(
        fixture
            .project
            .path()
            .join("out/debug/compile_commands.json"),
        text,
    )
    .unwrap();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture
        .runner(&engine)
        .with_database_places(vec!["out/debug/compile_commands.json".to_owned()]);
    fixture
        .run(&runner, &database_spec(), &CancelToken::new())
        .unwrap();
    let injected = engine.injected.lock().unwrap().clone();
    assert_eq!(injected.len(), 1);
    let text = String::from_utf8(injected[0].1.clone()).unwrap();
    assert!(text.contains("-DOWNER=1"), "{text}");
    let copied = engine.copied.lock().unwrap().clone();
    assert!(
        !copied
            .iter()
            .any(|file| file.ends_with("compile_commands.json")),
        "{copied:?}"
    );
}

#[test]
fn a_database_with_a_forbidden_flag_starts_nothing() {
    let fixture = Fixture::new();
    write_database(&fixture, "-fplugin=/tmp/evil.so");
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    let result = fixture.run(&runner, &database_spec(), &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerCompileDbRefused);
    assert!(
        !engine
            .calls()
            .iter()
            .any(|call| call == "create" || call.starts_with("copy_in"))
    );
}

#[test]
fn a_missing_database_starts_nothing() {
    let fixture = Fixture::new();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    let result = fixture.run(&runner, &database_spec(), &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerCompileDbRefused);
    assert!(
        !engine
            .calls()
            .iter()
            .any(|call| call == "create" || call.starts_with("copy_in"))
    );
}

#[test]
fn a_language_without_a_database_injects_nothing() {
    let fixture = Fixture::new();
    write_database(&fixture, "-fplugin=/tmp/evil.so");
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture.run(&runner, &spec(), &CancelToken::new()).unwrap();
    assert!(engine.injected.lock().unwrap().is_empty());
}

#[test]
fn the_databases_of_the_project_are_not_in_the_copy_list_when_the_runner_injects_its_own() {
    let fixture = Fixture::new();
    write_database(&fixture, "-DX=1");
    std::fs::create_dir_all(fixture.project.path().join("build")).unwrap();
    std::fs::write(
        fixture.project.path().join("build/compile_commands.json"),
        "[]",
    )
    .unwrap();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture
        .run(&runner, &database_spec(), &CancelToken::new())
        .unwrap();
    let copied = engine.copied.lock().unwrap().clone();
    assert!(copied.iter().any(|file| file == "pom.xml"), "{copied:?}");
    assert!(
        !copied
            .iter()
            .any(|file| file.ends_with("compile_commands.json")),
        "{copied:?}"
    );
    assert_eq!(engine.injected.lock().unwrap().len(), 1);
}

#[test]
fn without_a_database_in_the_pack_the_copy_list_stays_as_it_is() {
    let fixture = Fixture::new();
    write_database(&fixture, "-DX=1");
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture.runner(&engine);
    fixture.run(&runner, &spec(), &CancelToken::new()).unwrap();
    let copied = engine.copied.lock().unwrap().clone();
    assert!(
        copied.iter().any(|file| file == "compile_commands.json"),
        "{copied:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_named_place_behind_a_folder_that_links_out_of_the_project_is_refused() {
    let fixture = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("compile_commands.json"), "[]").unwrap();
    std::os::unix::fs::symlink(outside.path(), fixture.project.path().join("out")).unwrap();
    let engine = Arc::new(FakeEngine::new());
    let runner = fixture
        .runner(&engine)
        .with_database_places(vec!["out/compile_commands.json".to_owned()]);
    let result = fixture.run(&runner, &database_spec(), &CancelToken::new());
    assert_eq!(code_of(result), ErrorCode::IndexerCompileDbRefused);
    assert!(engine.calls().iter().all(|call| call != "create"));
}
