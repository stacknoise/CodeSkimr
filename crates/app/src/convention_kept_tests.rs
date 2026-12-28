//! ADR 0303: the convention step takes what a scan kept of its files, and its figures are those of
//! a check that analyses every file.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::conventions::{
    CheckDataStore, ConventionFigures, ConventionSource, FileCheckData,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AnalyzeRequest, FileAnalyzer, FileFacts};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{LanguageId, RelativePath, ScanMode};
use codeskimr_storage::SqliteStore;

use crate::alert_tests::session;
use crate::config_files;
use crate::convention_figures::ScanConventions;
use crate::locations::Locations;
use crate::mcp_http_tests::locations;
use crate::wiring::{build_analysis, open_store};

/// An analyzer that counts the files it analyses.
struct Counting {
    inner: Arc<dyn FileAnalyzer>,
    files: Arc<AtomicUsize>,
}

impl FileAnalyzer for Counting {
    fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
        self.files.fetch_add(1, Ordering::Relaxed);
        self.inner.analyze(request)
    }

    fn is_test_file(&self, language: &LanguageId, path: &RelativePath) -> bool {
        self.inner.is_test_file(language, path)
    }
}

/// A function of `lines` lines that only counts up.
fn long_function(name: &str, lines: usize) -> String {
    let steps: String = (0..lines)
        .map(|_| "    total = total.wrapping_add(step);\n")
        .collect();
    format!("pub fn {name}(step: u32) -> u32 {{\n    let mut total = step;\n{steps}    total\n}}\n")
}

const TANGLED: &str = "pub fn tangled(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32 {\n    if a > b { if b > c { if c > d { if d > e { if e > f { if f > a { return a; } } } } } }\n    b\n}\n";
const WIDE: &str = "pub fn wide(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> u32 {\n    a + b + c + d + e + f + g\n}\n";
const QUOTED: &str =
    "pub fn quoted() -> String {\n    String::from(\"hello there\") + \"and again\"\n}\n";
const EXCUSED: &str = "// codeskimr: allow CHK-102 mirrors the demo on purpose\n";

fn write(folder: &Path, name: &str, text: &str) {
    fs::create_dir_all(folder.join("src")).unwrap();
    fs::write(folder.join("src").join(name), text).unwrap();
}

fn lay_out(folder: &Path) {
    write(
        folder,
        "alpha.rs",
        &format!("{}{TANGLED}{WIDE}{QUOTED}", long_function("count_up", 12)),
    );
    write(folder, "beta.rs", &long_function("count_again", 12));
    write(
        folder,
        "gamma.rs",
        &format!("{EXCUSED}{}", long_function("count_third", 12)),
    );
    write(folder, "delta.rs", "pub fn small() -> u32 {\n    7\n}\n");
}

struct Setup {
    store: Arc<SqliteStore>,
    data: Locations,
    key: String,
    project: codeskimr_domain::Project,
    analyzed: Arc<AtomicUsize>,
}

impl Setup {
    /// The figures of the step over `key`: from what the scan kept, and the number of files the
    /// step had to analyse.
    fn figures(&self, kept_key: Option<&str>) -> (ConventionFigures, usize) {
        let config = config_files::load(&self.data, &GlobalOptions::default(), None).unwrap();
        let analysis = build_analysis(&config, &self.data).unwrap();
        self.analyzed.store(0, Ordering::Relaxed);
        let analyzer = Arc::new(Counting {
            inner: Arc::clone(&analysis.analyzer),
            files: Arc::clone(&self.analyzed),
        });
        let mut source =
            ScanConventions::new(Arc::clone(&analysis.discovery), analyzer, self.data.clone());
        if let Some(key) = kept_key {
            source = source.with_kept(Arc::clone(&self.store), key.to_owned());
        }
        let figures = source
            .figures(&self.project, &CancelToken::new())
            .unwrap()
            .unwrap();
        (figures, self.analyzed.load(Ordering::Relaxed))
    }

    /// Both ways give the same figures; the kept data analyses `analysed` files.
    fn assert_same(&self, analysed: usize) {
        let (full, all) = self.figures(None);
        let (kept, some) = self.figures(Some(&self.key));
        assert!(full.new > 0, "the demo project has findings");
        assert_eq!(kept, full);
        assert!(all > analysed, "the full check analyses every file");
        assert_eq!(some, analysed);
    }
}

fn set_up(root: &Path) -> (Setup, crate::scan::Session, std::path::PathBuf) {
    set_up_with(root, |_| {})
}

/// The same, over data folders that `tune` has changed before the scan.
fn set_up_with(
    root: &Path,
    tune: impl FnOnce(&mut Locations),
) -> (Setup, crate::scan::Session, std::path::PathBuf) {
    let folder = root.join("project");
    lay_out(&folder);
    let mut data = locations(&root.join("data"));
    tune(&mut data);
    let scan = session(&folder, &data);
    scan.scan_quick(ScanMode::Full).unwrap();
    let config = config_files::load(&data, &GlobalOptions::default(), None).unwrap();
    let analysis = build_analysis(&config, &data).unwrap();
    let setup = Setup {
        store: open_store(&data, &config).unwrap(),
        key: analysis.check_data_key.clone(),
        project: scan.project().clone(),
        data,
        analyzed: Arc::new(AtomicUsize::new(0)),
    };
    (setup, scan, folder)
}

#[test]
fn the_figures_from_kept_data_are_those_of_a_full_check_and_no_file_is_analysed() {
    let root = tempfile::tempdir().unwrap();
    let (setup, _, _) = set_up(root.path());
    setup.assert_same(0);
}

#[test]
fn a_rescan_of_one_changed_file_keeps_the_figures_of_a_full_check() {
    let root = tempfile::tempdir().unwrap();
    let (setup, scan, folder) = set_up(root.path());
    write(&folder, "beta.rs", &long_function("count_changed", 13));
    scan.scan_quick(ScanMode::Incremental).unwrap();
    setup.assert_same(0);
}

#[test]
fn a_file_the_scan_did_not_analyse_is_analysed_by_the_step() {
    let root = tempfile::tempdir().unwrap();
    let (setup, _, folder) = set_up(root.path());
    write(&folder, "beta.rs", &long_function("count_unseen", 14));
    // No scan saw the new content: its row and its fingerprints are those of the old one.
    setup.assert_same(1);
}

#[test]
fn data_of_another_key_is_not_used() {
    let root = tempfile::tempdir().unwrap();
    let (setup, _, _) = set_up(root.path());
    let (full, all) = setup.figures(None);
    let (other, analysed) = setup.figures(Some("another program version"));
    assert_eq!(other, full);
    assert_eq!(analysed, all, "every file is analysed without a row");
}

#[test]
fn a_changed_limit_of_the_project_file_applies_to_the_kept_data() {
    let root = tempfile::tempdir().unwrap();
    let (setup, scan, folder) = set_up(root.path());
    fs::write(
        folder.join(".codeskimr.toml"),
        "[conventions]\nmax_function_lines = 10\n",
    )
    .unwrap();
    scan.scan_quick(ScanMode::Incremental).unwrap();
    setup.assert_same(0);
}

#[test]
fn a_scan_deletes_the_rows_of_another_key_after_its_check() {
    let root = tempfile::tempdir().unwrap();
    let (setup, scan, folder) = set_up(root.path());
    let path = RelativePath::new("src/alpha.rs").unwrap();
    let hash = codeskimr_domain::ContentHash::new("0".repeat(64)).unwrap();
    let old = [(path.clone(), hash.clone(), FileCheckData::default())];
    let project = setup.project.id;
    setup
        .store
        .save_check_data(project, "old key", &old)
        .unwrap();
    let held = |key: &str| {
        let files = [(path.clone(), hash.clone())];
        setup
            .store
            .load_check_data(project, key, &files)
            .unwrap()
            .len()
    };
    assert_eq!(held("old key"), 1);
    write(&folder, "beta.rs", &long_function("count_changed", 13));
    scan.scan_quick(ScanMode::Incremental).unwrap();
    assert_eq!(held("old key"), 0, "the step swept the rows of the old key");
}

#[test]
fn a_renamed_and_a_deleted_file_leave_the_figures_of_a_full_check() {
    let root = tempfile::tempdir().unwrap();
    let (setup, scan, folder) = set_up(root.path());
    let src = folder.join("src");
    fs::rename(src.join("alpha.rs"), src.join("alpha_moved.rs")).unwrap();
    fs::remove_file(src.join("delta.rs")).unwrap();
    scan.scan_quick(ScanMode::Incremental).unwrap();
    setup.assert_same(0);
}

#[test]
fn the_mark_that_excuses_many_parameters_is_kept_with_the_data() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("project");
    lay_out(&folder);
    let excused = "// codeskimr: allow CHK-106 wires the parts of the demo together\n";
    let marked = WIDE.replace("wide", "wide_excused");
    write(&folder, "epsilon.rs", &format!("{excused}{marked}"));
    let data = locations(&root.path().join("data"));
    let scan = session(&folder, &data);
    scan.scan_quick(ScanMode::Full).unwrap();
    let config = config_files::load(&data, &GlobalOptions::default(), None).unwrap();
    let setup = Setup {
        store: open_store(&data, &config).unwrap(),
        key: build_analysis(&config, &data).unwrap().check_data_key,
        project: scan.project().clone(),
        data,
        analyzed: Arc::new(AtomicUsize::new(0)),
    };
    let (kept, _) = setup.figures(Some(&setup.key));
    let named = |name: &str| kept.places.iter().any(|place| place.name == name);
    assert!(named("wide"), "the plain function is still reported");
    assert!(!named("wide_excused"), "the marked one is excused");
    setup.assert_same(0);
}

#[test]
fn a_scan_that_analyses_on_one_thread_keeps_the_same_figures() {
    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("user.toml");
    fs::write(&settings, "[scan]\nmax_workers = 1\n").unwrap();
    let (setup, _, _) = set_up_with(root.path(), |data| {
        data.user_config = Some(crate::locations::UserConfig {
            path: settings,
            required: true,
        });
    });
    setup.assert_same(0);
}
