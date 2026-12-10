//! Benchmark of the convention check over a whole project (issue #1311, ADR 0183). It runs the
//! real binary (`codeskimr check`) on the generated corpus of about 100k lines of Rust: the same
//! use case as the MCP tool `check_conventions`, which reads the files as they are and compares
//! them with the stored state. The corpus is generated, so it needs no download and is the same on
//! every machine. The MCP tool is measured through the real server on the stored scan of the
//! corpus (issue #1373). Budget: `conventions_check_ms`.

use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use criterion::Criterion;

mod common;

use common::{
    SCRATCH, build_binary, build_corpus, build_duplicate_corpus, measure, root, scan_summary, wipe,
};

const SAMPLES: usize = 10;
const MEASUREMENT_SECONDS: u64 = 30;
/// The data folder of the check, below the scratch folder.
const DATA_FOLDER: &str = "data-conventions";

/// Runs one check of the whole corpus and returns the time of the process. The check exits with 1
/// if it finds something, which the generated code may; only a failure to run is an error.
fn check_once(binary: &Path, corpus: &Path, data: &Path) -> io::Result<Duration> {
    let started = Instant::now();
    let status = Command::new(binary)
        .current_dir(corpus)
        .args(["check", "--format", "json", "--data-dir"])
        .arg(data)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    let elapsed = started.elapsed();
    match status.code() {
        Some(0 | 1) => Ok(elapsed),
        _ => Err(io::Error::other("the check failed")),
    }
}

/// Measures the check of one corpus under the name `name` of the group `conventions`.
fn check_corpus(criterion: &mut Criterion, binary: &Path, corpus: &Path, name: &str) {
    let data = root().join(SCRATCH).join(DATA_FOLDER);
    measure(
        criterion,
        ("conventions", name),
        (SAMPLES, MEASUREMENT_SECONDS),
        || check_once(binary, corpus, &data),
    );
}

/// The version of the MCP protocol the benchmark speaks.
const PROTOCOL_VERSION: &str = "2025-06-18";
/// The data folder of the MCP measurement, below the scratch folder.
const MCP_DATA_FOLDER: &str = "data-conventions-mcp";

/// A running `codeskimr mcp` process that answers line by line.
struct McpServer {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next_id: u64,
}

impl McpServer {
    /// Starts the server for the project in `corpus` against the database in `data` and shakes
    /// hands with it.
    fn start(binary: &Path, corpus: &Path, data: &Path) -> io::Result<Self> {
        let mut child = Command::new(binary)
            .arg("mcp")
            .arg("--data-dir")
            .arg(data)
            .arg("--project")
            .arg(corpus)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("no stdin"))?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("no stdout"))?;
        let mut server = Self {
            child,
            input,
            output: BufReader::new(output),
            next_id: 0,
        };
        server.call(
            "initialize",
            &serde_json::json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {"name": "bench", "version": "0"}
            }),
        )?;
        writeln!(
            server.input,
            "{}",
            serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )?;
        Ok(server)
    }

    /// Sends one request and returns the answer with the same id; a failed answer is an error.
    fn call(&mut self, method: &str, params: &serde_json::Value) -> io::Result<serde_json::Value> {
        self.next_id += 1;
        let id = self.next_id;
        let request =
            serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input, "{request}")?;
        loop {
            let mut line = String::new();
            if self.output.read_line(&mut line)? == 0 {
                return Err(io::Error::other("the server closed its output"));
            }
            let answer: serde_json::Value = serde_json::from_str(&line)?;
            if answer.get("id").and_then(serde_json::Value::as_u64) == Some(id) {
                let failed = answer.get("error").is_some()
                    || answer
                        .pointer("/result/isError")
                        .and_then(serde_json::Value::as_bool)
                        == Some(true);
                return if failed {
                    Err(io::Error::other("the server answered with an error"))
                } else {
                    Ok(answer)
                };
            }
        }
    }

    /// The time of one `check_conventions` of the whole project.
    fn check(&mut self) -> io::Result<Duration> {
        let started = Instant::now();
        self.call(
            "tools/call",
            &serde_json::json!({"name": "check_conventions", "arguments": {}}),
        )?;
        Ok(started.elapsed())
    }
}

impl Drop for McpServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Measures `check_conventions` through the MCP server on the stored scan of the corpus: the
/// same check as the console, plus the comparison with the stored state (issue #1373).
fn check_through_mcp(criterion: &mut Criterion, binary: &Path, corpus: &Path) -> io::Result<()> {
    let data = root().join(SCRATCH).join(MCP_DATA_FOLDER);
    wipe(&data)?;
    scan_summary(binary, corpus, &data, None)?;
    let mut server = McpServer::start(binary, corpus, &data)?;
    server.check()?;
    measure(
        criterion,
        ("conventions", "mcp_check_100k_loc"),
        (SAMPLES, MEASUREMENT_SECONDS),
        || server.check(),
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let scratch = root().join(SCRATCH);
    let binary = build_binary()?;
    let mut criterion = Criterion::default().configure_from_args();
    check_corpus(
        &mut criterion,
        &binary,
        &build_corpus(&scratch)?,
        "check_100k_loc",
    );
    // Near copies and long functions: the duplicate check and the findings have real work.
    check_corpus(
        &mut criterion,
        &binary,
        &build_duplicate_corpus(&scratch)?,
        "check_duplicates_100k_loc",
    );
    check_through_mcp(&mut criterion, &binary, &build_corpus(&scratch)?)?;
    criterion.final_summary();
    Ok(())
}
