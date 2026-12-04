//! What the scan benchmarks share: the generated corpus, the paths and the release binary.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use criterion::Criterion;

use codeskimr_bench::random::Lcg;

/// Files of the corpus.
pub const FILES: usize = 400;
/// Functions per file; every function is about eight lines, with the type around it a file has
/// about 270 lines.
const FUNCTIONS: usize = 14;
/// Files per folder.
const FILES_PER_FOLDER: usize = 25;
pub const SEED: u64 = 7;
/// Where the corpus and the databases of the benchmarks live, relative to the repository root.
pub const SCRATCH: &str = "target/bench-scan";

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The source of file `index`: a type with methods that call the helper of the same number in
/// their own file and in another file.
fn file_source(index: usize, random: &mut Lcg) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "//! Generated module {index}.\n");
    let _ = writeln!(
        text,
        "/// The type of module {index}.\npub struct Thing{index} {{\n    value{index}: u64,\n}}\n"
    );
    let _ = writeln!(text, "impl Thing{index} {{");
    let _ = writeln!(
        text,
        "    /// Creates the value.\n    pub fn new() -> Self {{\n        Self {{ value{index}: {index} }}\n    }}\n"
    );
    for function in 0..FUNCTIONS {
        let other = random.below(FILES);
        let _ = writeln!(
            text,
            "    /// Method {function}.\n    pub fn method_{index}_{function}(&self, x: u64) -> u64 {{\n        let y = helper_{index}_{function}(x);\n        if y > {function} {{\n            y + self.value{index} + helper_{other}_{function}(y)\n        }} else {{\n            y\n        }}\n    }}\n"
        );
    }
    let _ = writeln!(text, "}}\n");
    for function in 0..FUNCTIONS {
        let _ = writeln!(
            text,
            "fn helper_{index}_{function}(x: u64) -> u64 {{\n    if x > 3 {{\n        x * 2\n    }} else {{\n        x + 1\n    }}\n}}\n"
        );
    }
    text
}

/// Files that share the bodies of their methods, as copies of one function do in real projects.
const DUPLICATE_GROUP: usize = 10;
/// Methods per file of the duplicate corpus; with the long function a file has about 240 lines.
const DUPLICATE_METHODS: usize = 8;
/// Blocks of the long function of every file of the duplicate corpus.
const LONG_BLOCKS: usize = 12;
/// Syntaxes of a statement of the duplicate corpus, and the assignment operators they combine with.
const SYNTAXES: usize = 6;
const ASSIGNMENTS: [&str; 5] = ["+=", "-=", "*=", "^=", "|="];
/// The binary operators of the expression of a statement; two of them make 64 expressions.
const BINARY: [&str; 8] = ["+", "-", "*", "/", "%", "^", "|", "&"];
/// Different statements: syntax, assignment operator and the two operators of the expression.
const STATEMENT_KINDS: usize = SYNTAXES * ASSIGNMENTS.len() * BINARY.len() * BINARY.len();
/// Statements per method of the duplicate corpus.
const STATEMENTS: usize = 5;
/// Variants of the one constant that differs between the copies of a body.
const TWEAKS: usize = 3;

/// The item number `index` of a list of operators, counted around the list.
fn pick(list: &[&'static str], index: usize) -> &'static str {
    list.get(index % list.len()).copied().unwrap_or_default()
}

/// A statement of the duplicate corpus: `kind` picks a syntax, an assignment operator and the two
/// operators of its expression, so a statement is shared by few methods and the places where two
/// statements meet differ widely (a hash that more functions share than
/// `conventions.duplicate_max_owners` does not count for the duplicate check).
fn statement(kind: usize, limit: usize) -> String {
    let op = pick(&ASSIGNMENTS, kind / SYNTAXES);
    let rest = kind / (SYNTAXES * ASSIGNMENTS.len());
    let value = format!(
        "total {} {limit} {} step",
        pick(&BINARY, rest),
        pick(&BINARY, rest / BINARY.len())
    );
    match kind % SYNTAXES {
        0 => format!(
            "        if total % {limit} == 0 {{\n            total {op} {value};\n        }} else {{\n            total {op} 1;\n        }}\n"
        ),
        1 => format!(
            "        for step in 0..{limit} {{\n            total {op} {value};\n        }}\n"
        ),
        2 => format!(
            "        while total > {limit} {{\n            total {op} {value};\n        }}\n"
        ),
        3 => format!(
            "        match total % {limit} {{\n            0 => total {op} 1,\n            _ => total {op} {value},\n        }}\n"
        ),
        4 => format!(
            "        loop {{\n            total {op} {value};\n            if total > {limit} {{\n                break;\n            }}\n        }}\n"
        ),
        _ => format!("        let step = {limit};\n        total {op} {value};\n"),
    }
}

/// A method of file `index`. Its shape (the statements, drawn from the number `shape` of the group
/// and the method) is the same in every file of the group, so a shape has as many owners as a group
/// has files, not all of them. One number differs per file: the copies are near copies.
fn duplicate_method(index: usize, shape: usize, method: usize, tweak: usize) -> String {
    let mut text = format!(
        "    /// Method {method}.\n    pub fn method_{index}_{method}(&self, x: u64) -> u64 {{\n        let mut total = x;\n"
    );
    let mut random = Lcg::new(shape as u64 + 1);
    for _ in 0..STATEMENTS {
        text.push_str(&statement(random.below(STATEMENT_KINDS), shape % 7 + 2));
    }
    let _ = writeln!(
        text,
        "        total + self.value{index} + {tweak}\n    }}\n"
    );
    text
}

/// The long function of file `index`: many branches, so the length and the complexity checks have
/// a finding to report.
fn long_function(index: usize) -> String {
    let mut text = format!(
        "    /// The long function of the module.\n    pub fn long_{index}(&self, x: u64) -> u64 {{\n        let mut y = x;\n"
    );
    for block in 0..LONG_BLOCKS {
        let _ = writeln!(
            text,
            "        if y % {modulus} == 0 {{\n            y += {block};\n        }} else if y > {block} {{\n            y -= 1;\n        }}",
            modulus = block + 2,
        );
    }
    text.push_str("        y\n    }\n");
    text
}

/// The source of file `index` of the duplicate corpus: the methods of the files of a group have
/// the same body but for one constant, so the duplicate check finds groups of near copies, and
/// every file has one long function.
fn duplicate_source(index: usize, random: &mut Lcg) -> String {
    let group = index / DUPLICATE_GROUP;
    let mut text = format!(
        "//! Generated module {index}.\n\n/// The type of module {index}.\npub struct Thing{index} {{\n    value{index}: u64,\n}}\n\nimpl Thing{index} {{\n"
    );
    for method in 0..DUPLICATE_METHODS {
        let shape = group * DUPLICATE_METHODS + method;
        text.push_str(&duplicate_method(
            index,
            shape,
            method,
            random.below(TWEAKS),
        ));
    }
    text.push_str(&long_function(index));
    text.push_str("}\n");
    text
}

/// Method names that every C# type of the corpus shares, so that a call has many candidates, as in
/// real projects whose types all have `Read`, `Write` or `Get`.
const SHARED_METHODS: [&str; 10] = [
    "Read", "Write", "Get", "Set", "Add", "Remove", "Clear", "Reset", "Find", "Count",
];
/// The shared method name number `index`, counted around the list.
fn shared_method(index: usize) -> &'static str {
    SHARED_METHODS
        .iter()
        .cycle()
        .nth(index)
        .copied()
        .unwrap_or_default()
}

/// Methods per C# type; with the type around them a file has about 250 lines.
const CSHARP_METHODS: usize = 20;

/// The source of C# file `index`: a type whose methods call the shared method names on themselves
/// and on a type of another file, and read their fields and properties. The references are as dense
/// as in a real project (about three per line), which the Rust corpus above does not have.
fn csharp_source(index: usize, random: &mut Lcg) -> String {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "namespace Generated.Part{}\n{{",
        index / FILES_PER_FOLDER
    );
    let _ = writeln!(
        text,
        "    /// <summary>The type of module {index}.</summary>\n    public class Thing{index}\n    {{\n        private int _value{index};\n        private Thing{index} _next;\n\n        public int Total {{ get; set; }}\n"
    );
    for method in 0..CSHARP_METHODS {
        let name = shared_method(method);
        let other = random.below(FILES);
        let (first, second) = (
            random.below(SHARED_METHODS.len()),
            random.below(SHARED_METHODS.len()),
        );
        let (first, second) = (shared_method(first), shared_method(second));
        let _ = writeln!(
            text,
            "        /// <summary>Method {method}.</summary>\n        public int {name}{method}(int x, Thing{other} other)\n        {{\n            var a = other.{first}(x) + {second}(x) + this.{first}(x) + _next.{second}(x) + _value{index};\n            var b = {second}{}(a) + {first}(a) + other.{second}(a) + Total + other.Total;\n            if (a > {method})\n            {{\n                _next.Total = a + b + other.Total + {first}(b) + {second}(a);\n                return _next.{first}(b) + this.{second}(a) + other.{first}(a + b);\n            }}\n            return b + _value{index} + {first}(b) + other.{second}(b);\n        }}\n",
            method.saturating_sub(1)
        );
    }
    let _ = writeln!(text, "    }}\n}}");
    text
}

/// Functions per C or C++ file; with the lines around them a file has about 250 lines.
const C_FAMILY_FUNCTIONS: usize = 20;

/// The two languages of the C family the corpus is generated in.
#[derive(Clone, Copy)]
enum Flavor {
    C,
    Cpp,
}

/// The source of C or C++ file `index`: functions that call the shared names on a value and on a
/// function of another file, branch and loop, as C code does. In C++ the functions are methods of a
/// class in a namespace.
fn c_family_source(index: usize, random: &mut Lcg, flavor: Flavor) -> String {
    let mut text = String::new();
    let (open, close, indent) = match flavor {
        Flavor::C => (String::new(), String::new(), ""),
        Flavor::Cpp => (
            format!(
                "namespace part{} {{\n/// The type of module {index}.\nclass Thing{index} {{\npublic:\n",
                index / FILES_PER_FOLDER
            ),
            "};\n}\n".to_string(),
            "    ",
        ),
    };
    let _ = writeln!(text, "#include <stdint.h>\n\n{open}");
    for function in 0..C_FAMILY_FUNCTIONS {
        let name = shared_method(function);
        let other = random.below(FILES);
        let (first, second) = (
            shared_method(random.below(SHARED_METHODS.len())),
            shared_method(random.below(SHARED_METHODS.len())),
        );
        let _ = writeln!(
            text,
            "{indent}/* Function {function}. */\n{indent}int {name}_{index}_{function}(int x, int y) {{\n{indent}    int a = {first}_{other}_{function}(x) + {second}_{index}_{function}(y);\n{indent}    for (int i = 0; i < x; i++) {{\n{indent}        a += {first}_{index}_{function}(i) + {second}_{other}_{function}(a);\n{indent}    }}\n{indent}    if (a > {function}) {{\n{indent}        return a + {first}_{other}_{function}(a) + y;\n{indent}    }}\n{indent}    return a + {second}_{index}_{function}(y);\n{indent}}}\n"
        );
    }
    let _ = writeln!(text, "{close}");
    text
}

/// Removes a folder with everything below it; a folder that does not exist is no error.
pub fn wipe(path: &Path) -> io::Result<()> {
    fs::remove_dir_all(path).or_else(|error| match error.kind() {
        io::ErrorKind::NotFound => Ok(()),
        _ => Err(error),
    })
}

/// Writes `FILES` files below `scratch/name`, in folders of `FILES_PER_FOLDER`. The file name and
/// the source of file `index` come from `name_of` and `source_of`.
fn write_corpus(
    (scratch, name): (&Path, &str),
    name_of: impl Fn(usize) -> String,
    source_of: impl Fn(usize, &mut Lcg) -> String,
) -> io::Result<PathBuf> {
    let corpus = scratch.join(name);
    wipe(&corpus)?;
    let mut random = Lcg::new(SEED);
    for index in 0..FILES {
        let folder = corpus.join(format!("part{}", index / FILES_PER_FOLDER));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(name_of(index)), source_of(index, &mut random))?;
    }
    Ok(corpus)
}

#[allow(dead_code, reason = "not every benchmark scans the Rust corpus")]
pub fn build_corpus(scratch: &Path) -> io::Result<PathBuf> {
    write_corpus(
        (scratch, "corpus"),
        |index| format!("thing{index}.rs"),
        file_source,
    )
}

/// A corpus of Rust files with about 100k lines in which the bodies of methods are near copies and
/// every file has one long function: what the convention check works hardest on.
#[allow(dead_code, reason = "not every benchmark checks the duplicate corpus")]
pub fn build_duplicate_corpus(scratch: &Path) -> io::Result<PathBuf> {
    write_corpus(
        (scratch, "corpus-duplicates"),
        |index| format!("thing{index}.rs"),
        duplicate_source,
    )
}

/// A corpus of C# files with about 100k lines and dense references; its scan is what the Rust
/// corpus does not show: many references between many symbols of the same names.
#[allow(dead_code, reason = "not every benchmark scans the C# corpus")]
pub fn build_csharp_corpus(scratch: &Path) -> io::Result<PathBuf> {
    write_corpus(
        (scratch, "corpus-csharp"),
        |index| format!("Thing{index}.cs"),
        csharp_source,
    )
}

/// A corpus of C files with about 100k lines; it measures the scan of the C family against the
/// budget of 100k lines in one second.
#[allow(dead_code, reason = "not every benchmark scans the C corpus")]
pub fn build_c_corpus(scratch: &Path) -> io::Result<PathBuf> {
    write_corpus(
        (scratch, "corpus-c"),
        |index| format!("thing{index}.c"),
        |index, random| c_family_source(index, random, Flavor::C),
    )
}

/// The same for C++: classes in namespaces.
#[allow(dead_code, reason = "not every benchmark scans the C++ corpus")]
pub fn build_cpp_corpus(scratch: &Path) -> io::Result<PathBuf> {
    write_corpus(
        (scratch, "corpus-cpp"),
        |index| format!("thing{index}.cpp"),
        |index, random| c_family_source(index, random, Flavor::Cpp),
    )
}

/// Builds the release binary the benchmark runs; it is the product as users get it.
pub fn build_binary() -> io::Result<PathBuf> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--release", "--locked", "-p", "codeskimr"])
        .current_dir(root())
        .status()?;
    if !status.success() {
        return Err(io::Error::other("building the codeskimr binary failed"));
    }
    Ok(root().join("target/release/codeskimr"))
}

/// Runs a benchmark whose iteration reports its own duration; a failed run counts as the longest
/// possible time, so that the budget check fails.
pub fn measure(
    c: &mut Criterion,
    (group, name): (&str, &str),
    (samples, seconds): (usize, u64),
    mut run: impl FnMut() -> io::Result<Duration>,
) {
    let mut group = c.benchmark_group(group);
    group.sample_size(samples);
    group.measurement_time(Duration::from_secs(seconds));
    group.bench_function(name, |b| {
        b.iter_custom(|iterations| {
            (0..iterations)
                .map(|_| run().unwrap_or(Duration::MAX))
                .fold(Duration::ZERO, Duration::saturating_add)
        });
    });
    group.finish();
}

/// Field of the JSON summary that holds the duration of the scan in seconds.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
const SECONDS_FIELD: &str = "seconds";
/// Field of the JSON summary that holds the CPU time of the scan in seconds, summed over all threads.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
const CPU_SECONDS_FIELD: &str = "cpu_seconds";
/// Field of the JSON summary that holds the time spent loading language packs in seconds.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
const PACK_LOAD_SECONDS_FIELD: &str = "pack_load_seconds";

/// Runs `codeskimr scan` on a folder or a Git URL (with `branch`) against the database in `data`
/// and returns its JSON summary.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
fn scan_report(
    binary: &Path,
    source: impl AsRef<OsStr>,
    data: &Path,
    branch: Option<&str>,
) -> io::Result<serde_json::Value> {
    let mut command = Command::new(binary);
    command
        .current_dir(root())
        .arg("scan")
        .arg(source)
        .arg("--json")
        .arg("--data-dir")
        .arg(data)
        .stdout(Stdio::piped());
    if let Some(branch) = branch {
        command.arg("--branch").arg(branch);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other("the scan failed"));
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

/// The duration in the field `field` of a summary.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
fn seconds_in(summary: &serde_json::Value, field: &str) -> io::Result<Duration> {
    summary
        .get(field)
        .and_then(serde_json::Value::as_f64)
        .map(Duration::from_secs_f64)
        .ok_or_else(|| io::Error::other("the summary has no duration"))
}

/// Runs `codeskimr scan` on a folder or a Git URL (with `branch`) against the database in `data`
/// and returns the time the scan itself reports and its CPU time.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
pub fn scan_summary(
    binary: &Path,
    source: impl AsRef<OsStr>,
    data: &Path,
    branch: Option<&str>,
) -> io::Result<(Duration, Duration)> {
    let summary = scan_report(binary, source, data, branch)?;
    Ok((
        seconds_in(&summary, SECONDS_FIELD)?,
        seconds_in(&summary, CPU_SECONDS_FIELD)?,
    ))
}

/// Runs `codeskimr scan` on a folder and returns the time the process spent loading language
/// packs (ADR 0059), which the scan time leaves out.
#[allow(dead_code, reason = "not every benchmark runs the scan binary")]
pub fn pack_load_time(binary: &Path, source: &Path, data: &Path) -> io::Result<Duration> {
    seconds_in(
        &scan_report(binary, source, data, None)?,
        PACK_LOAD_SECONDS_FIELD,
    )
}
