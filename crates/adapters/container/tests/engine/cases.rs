use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{ContainerEngine, CopyIn, CopyOut, EngineFailure, EngineKind};
use codeskimr_container::{CliEngine, Daemon, Engine, Expected, check_container, classify_info};
use codeskimr_domain::RelativePath;

pub(super) fn image() -> String {
    std::env::var("CODESKIMR_TEST_IMAGE").expect("CODESKIMR_TEST_IMAGE names the image")
}

/// The engine under test: Docker, or Podman when `CODESKIMR_TEST_ENGINE` says `podman`.
fn kind() -> EngineKind {
    match std::env::var("CODESKIMR_TEST_ENGINE").as_deref() {
        Ok("podman") => EngineKind::Podman,
        _ => EngineKind::Docker,
    }
}

fn info_engine() -> Engine {
    match kind() {
        EngineKind::Podman => Engine::Podman,
        EngineKind::Docker => Engine::Docker,
    }
}

pub(super) fn engine(scratch: &Path) -> CliEngine {
    let source: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let path = std::env::var_os("PATH").unwrap();
    CliEngine::new(kind(), &path, scratch, scratch.to_path_buf(), &source).unwrap()
}

/// Arguments of `create` like those of `create_args`, but for an image without a digest.
fn create_args(run: &str, command: &[&str]) -> Vec<String> {
    let mut args: Vec<String> = [
        "create",
        "--pull=never",
        "--cap-drop=all",
        "--security-opt=no-new-privileges",
        "--read-only",
        "--network=none",
        "--user=10001:10001",
        "--workdir=/work/project",
        "--tmpfs=/tmp",
        "--memory=64m",
        "--memory-swap=64m",
        "--cpus=1",
        "--pids-limit=64",
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .collect();
    args.push(format!("--name=codeskimr-{run}-indexer"));
    args.push(format!("--label=codeskimr.run={run}"));
    args.push(format!("--volume=codeskimr-{run}-work:/work"));
    args.push(image());
    args.extend(command.iter().map(|arg| (*arg).to_owned()));
    args
}

fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("src")).unwrap();
    std::fs::write(root.path().join("pom.xml"), "<project/>").unwrap();
    std::fs::write(root.path().join("src/A.java"), "class A {}").unwrap();
    std::fs::write(root.path().join(".env"), "SECRET").unwrap();
    root
}

fn files() -> Vec<RelativePath> {
    ["pom.xml", "src/A.java"]
        .iter()
        .map(|path| RelativePath::new(*path).unwrap())
        .collect()
}

#[test]
#[ignore = "needs a local container engine"]
fn the_engine_reports_itself_and_the_image() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let info = engine.info().unwrap();
    assert!(classify_info(info_engine(), &info).is_ok());
    assert!(matches!(
        classify_info(info_engine(), &info),
        Ok(Daemon::Root | Daemon::Rootless | Daemon::DesktopVm)
    ));
    assert!(engine.is_local().unwrap());
    assert!(engine.has_image(&image()).unwrap());
    assert!(!engine.has_image("codeskimr-no-such-image").unwrap());
}

#[test]
#[ignore = "needs a local container engine"]
fn the_engine_confirms_the_hardening_that_was_asked_for() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let run = "inspectcase1";
    let _ = engine.remove_run_checked(run);
    let volume = format!("codeskimr-{run}-work");
    engine.create_volume(&volume, run).unwrap();
    let id = engine.create(&create_args(run, &["sleep", "1"])).unwrap();
    // The id that `create` printed names the container as exactly as its name does.
    let by_name = engine.inspect(&format!("codeskimr-{run}-indexer")).unwrap();
    let json = engine.inspect(&id).unwrap();
    assert_eq!(json, by_name);
    let tmpfs = ["/tmp".to_owned()];
    let expected = Expected {
        network: None,
        volume: Some(&volume),
        user: "10001:10001",
        limits: (64, 1, 64),
        dns: None,
        tmpfs: &tmpfs,
    };
    let result = check_container(&json, &expected);
    // Another network or user than asked for is found in the same answer.
    let other = Expected {
        network: Some("codeskimr-other-net"),
        ..expected
    };
    let found = check_container(&json, &other);
    let _ = engine.remove_run_checked(run);
    assert_eq!(result, Ok(()), "{json}");
    assert!(found.is_err(), "{json}");
}

#[test]
#[ignore = "needs a local container engine"]
fn the_engine_lists_the_runs_that_have_objects_with_the_run_label() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let run = "0123456789abcdef0123456789abca11";
    let _ = engine.remove_run_checked(run);
    engine
        .create_volume(&format!("codeskimr-{run}-work"), run)
        .unwrap();
    engine
        .create_network(&format!("codeskimr-{run}-net"), run, "10.251.77.0/28")
        .unwrap();
    let listed = engine.leftover_runs().unwrap();
    let removed = engine.remove_run_checked(run);
    assert!(listed.contains(&run.to_owned()), "{listed:?}");
    assert_eq!(removed, Ok(()));
    assert!(!engine.leftover_runs().unwrap().contains(&run.to_owned()));
}

fn out_job<'a>(container: &'a str, to: &'a Path, max_bytes: u64) -> CopyOut<'a> {
    CopyOut {
        container,
        from: "/work/output/index.scip",
        to,
        max_bytes,
    }
}

fn check_copy_out(engine: &CliEngine, run: &str, scratch: &Path) {
    let out = scratch.join("index.scip");
    let small = scratch.join("small");
    let name = format!("codeskimr-{run}-indexer");
    engine
        .copy_out(&out_job(&name, &out, 1024), &CancelToken::new())
        .unwrap();
    let listing = std::fs::read_to_string(&out).unwrap();
    assert!(listing.contains("pom.xml") && listing.contains("src"));
    assert!(!listing.contains(".env"));
    assert_eq!(
        engine.copy_out(&out_job(&name, &small, 1), &CancelToken::new()),
        Err(EngineFailure::TooLarge)
    );
    assert!(!scratch.join("small").exists());
}

/// Copies the files of the test project into the container of the run `run`.
fn copy_project(engine: &CliEngine, run: &str, root: &Path) {
    let job = CopyIn {
        container: &format!("codeskimr-{run}-indexer"),
        root,
        files: &files(),
        work: "/work",
        injected: &[],
    };
    engine.copy_in(&job, &CancelToken::new()).unwrap();
}

#[test]
#[ignore = "needs a local container engine"]
fn a_run_copies_in_runs_as_a_plain_user_copies_out_and_leaves_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let run = "it1";
    let script = "mkdir /work/project/target && touch /work/project/target/x \
                  && ls /work/project > /work/output/index.scip";
    engine
        .create_volume(&format!("codeskimr-{run}-work"), run)
        .unwrap();
    assert!(
        engine
            .create_volume(&format!("codeskimr-{run}-work"), run)
            .is_err()
    );
    engine
        .create(&create_args(run, &["sh", "-c", script]))
        .unwrap();
    let root = project();
    copy_project(&engine, run, root.path());
    let exit = engine
        .start(
            &format!("codeskimr-{run}-indexer"),
            Duration::from_secs(60),
            &CancelToken::new(),
        )
        .unwrap();
    assert_eq!(exit.code, Some(0));
    assert!(!exit.out_of_memory);
    check_copy_out(&engine, run, scratch.path());
    assert!(engine.remove_run(run));
    assert!(engine.has_image(&image()).unwrap());
}

#[test]
#[ignore = "needs a local container engine"]
fn a_run_that_takes_too_long_or_is_cancelled_is_killed_and_removed() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    for (run, cancel) in [("it2", false), ("it3", true)] {
        let name = format!("codeskimr-{run}-indexer");
        engine
            .create_volume(&format!("codeskimr-{run}-work"), run)
            .unwrap();
        engine
            .create(&create_args(run, &["sh", "-c", "while true; do :; done"]))
            .unwrap();
        let token = CancelToken::new();
        if cancel {
            token.cancel();
        }
        let limit = Duration::from_secs(if cancel { 60 } else { 2 });
        let result = engine.start(&name, limit, &token);
        let expected = if cancel {
            EngineFailure::Cancelled
        } else {
            EngineFailure::TimedOut
        };
        assert_eq!(result, Err(expected));
        assert!(engine.remove_run(run));
    }
}

#[test]
#[ignore = "needs a local container engine"]
fn a_run_with_a_lot_of_output_is_still_waited_for() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let run = "it4";
    let name = format!("codeskimr-{run}-indexer");
    // More than 8 MiB on the standard output, then a pause, then the exit with code 3.
    let script = "i=0; while [ $i -lt 90 ]; do cat /bin/sh /bin/ls; i=$((i+1)); done; exit 3";
    engine
        .create_volume(&format!("codeskimr-{run}-work"), run)
        .unwrap();
    engine
        .create(&create_args(run, &["sh", "-c", script]))
        .unwrap();
    let exit = engine
        .start(&name, Duration::from_secs(120), &CancelToken::new())
        .unwrap();
    assert_eq!(
        exit.code,
        Some(3),
        "the container had ended when the call returned"
    );
    assert!(engine.remove_run(run));
}

#[test]
#[ignore = "needs a local container engine"]
fn an_internal_network_with_a_container_that_also_has_a_way_out_is_removed_with_the_run() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    let run = "netcase1";
    let network = format!("codeskimr-{run}-net");
    engine
        .create_network(&network, run, "10.250.77.0/28")
        .unwrap();
    // A second network of that name is refused, not taken over.
    assert!(
        engine
            .create_network(&network, run, "10.250.78.0/28")
            .is_err()
    );
    let mut args = create_args(run, &["sh", "-c", "echo listening >&2; sleep 30"]);
    // No volume here, so the work folder of the arguments does not exist (Podman does not make it).
    args.retain(|arg| {
        !arg.starts_with("--network=")
            && !arg.starts_with("--volume=")
            && !arg.starts_with("--workdir=")
    });
    args.insert(1, format!("--network={network}"));
    args.insert(2, "--ip=10.250.77.2".to_owned());
    engine.create(&args).unwrap();
    let name = format!("codeskimr-{run}-indexer");
    engine.attach_outside(&name).unwrap();
    engine.start_background(&name).unwrap();
    assert!(engine.is_running(&name).unwrap());
    // The proxy writes to its standard error: `logs` has to return it, or the runner never sees
    // the line `listening`.
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        engine
            .logs(&name)
            .unwrap()
            .lines()
            .any(|line| line == "listening")
    );
    removed(&engine, run);
    assert!(
        engine
            .create_network(&network, run, "10.250.77.0/28")
            .is_ok()
    );
    assert!(engine.remove_run(run));
}

/// Removes the run and fails with the reason and what the engine still lists.
fn removed(engine: &CliEngine, run: &str) {
    if let Err(why) = engine.remove_run_checked(run) {
        panic!("{why}\n{}", what_is_left());
    }
}

/// The calls whose answers show what the engine still holds of the run of the network test.
fn calls_that_show_what_is_left() -> Vec<Vec<&'static str>> {
    let label = "label=codeskimr.run=netcase1";
    vec![
        vec!["ps", "--all", "--format", "{{.ID}} {{.Names}} {{.Labels}}"],
        vec!["network", "ls", "--format", "{{.Name}} {{.Labels}}"],
        vec!["volume", "ls", "--format", "{{.Name}} {{.Labels}}"],
        vec!["network", "ls", "--quiet", "--filter", label],
        vec!["network", "rm", "--force", "codeskimr-netcase1-net"],
        vec!["volume", "ls", "--quiet", "--filter", label],
        vec!["ps", "--all", "--quiet", "--filter", label],
    ]
}

/// What the engine still lists after a clean-up that did not succeed, for the message of a failure.
fn what_is_left() -> String {
    let program = match kind() {
        EngineKind::Podman => "podman",
        EngineKind::Docker => "docker",
    };
    let mut text = String::new();
    for args in calls_that_show_what_is_left() {
        let out = std::process::Command::new(program).args(&args).output();
        let shown = out.map_or_else(
            |error| error.to_string(),
            |done| {
                let text =
                    String::from_utf8_lossy(&[done.stdout, done.stderr].concat()).into_owned();
                format!("[{:?}] {text}", done.status.code())
            },
        );
        text = [text, format!("{args:?}: {shown}\n")].concat();
    }
    text
}
