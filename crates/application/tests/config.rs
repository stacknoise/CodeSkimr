//! Tests of the configuration: defaults, override chain and validation (blueprint section 14).

use codeskimr_application::config::{
    BridgeKind, Config, ConfigError, ConfigLayer, CycleRule, LayerSource, Runtime, Violation,
};
use codeskimr_codes::{Coded, ErrorCode};

fn user(text: &str) -> ConfigLayer {
    ConfigLayer::parse(LayerSource::User, text).unwrap_or_else(|e| unreachable!("{e:?}"))
}

fn project(text: &str) -> ConfigLayer {
    ConfigLayer::parse(LayerSource::Project, text).unwrap_or_else(|e| unreachable!("{e:?}"))
}

#[test]
fn the_header_language_is_auto_and_a_project_may_fix_it() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.scan.header_language, "auto");
    let layer = project("[scan]\nheader_language = \"cpp\"\n");
    let config = Config::resolve(&[layer]).expect("valid");
    assert_eq!(config.scan.header_language, "cpp");
}

#[test]
fn a_header_language_must_be_auto_or_a_language_id() {
    let layer = project("[scan]\nheader_language = \"C++\"\n");
    let error = Config::resolve(&[layer]).expect_err("not a language id");
    assert!(matches!(
        error,
        ConfigError::OutOfRange {
            key: "scan.header_language",
            violation: Violation::MustBeLanguageId,
        }
    ));
}

#[test]
fn the_budget_of_loading_the_language_packs_is_in_the_defaults() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.budgets.pack_load_ms, 1500);
    assert_eq!(config.budgets.statistics_overview_ms, 20);
    assert_eq!(config.budgets.scan_compare_ms, 250);
    assert_eq!(config.budgets.patterns_find_ms, 1000);
    assert_eq!(config.budgets.conventions_check_ms, 3000);
}

#[test]
fn the_languages_below_99_percent_are_marked_in_the_defaults() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(
        config.ui.approximate_languages,
        ["python", "csharp", "kotlin"]
    );
}

#[test]
fn level_one_gives_up_a_bare_name_above_one_hundred_candidates() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.scan.max_candidates, 100);
}

#[test]
fn a_scan_names_twenty_files_it_left_out_by_default() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.scan.max_left_out_listed, 20);
}

#[test]
fn defaults_match_the_blueprint() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.metrics.cyclomatic_good_max, 5);
    assert_eq!(config.metrics.cyclomatic_medium_max, 10);
    assert_eq!(config.metrics.maintainability_good_min, 55);
    assert_eq!(config.metrics.maintainability_medium_min, 35);
    assert!((config.metrics.instability_stable_max - 0.5).abs() < f64::EPSILON);
    assert!((config.metrics.instability_medium_max - 0.8).abs() < f64::EPSILON);
    assert_eq!(config.budgets.cold_start_ms, 300);
    assert_eq!(config.budgets.full_scan_100k_loc_ms, 1000);
    for folder in [
        "bin",
        "obj",
        ".git",
        ".claude",
        "node_modules",
        "target",
        "dist",
    ] {
        assert!(config.scan.excluded_folders.iter().any(|f| f == folder));
    }
    assert_eq!(config.scan.parse_timeout_ms, 5000);
    assert_eq!(config.scan.max_source_mb, 2048);
    assert_eq!(config.scan.max_signature_chars, 400);
    assert_eq!(config.server.port, 7421);
}

#[test]
fn defaults_use_all_cores_and_limit_shared_fingerprints() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.scan.max_workers, 0);
    assert_eq!(config.conventions.duplicate_max_owners, 50);
}

#[test]
fn level2_defaults_are_256_mib_and_half() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.level2.max_index_bytes, 256 * 1024 * 1024);
    assert!((config.level2.min_mapped - 0.5).abs() < f64::EPSILON);
    assert_eq!(config.level2.max_created_symbols, 100_000);
    assert!((config.level2.min_language_share - 0.05).abs() < f64::EPSILON);
}

/// Indexers run as programs of the user unless the owner chooses the container runtime, and a
/// scanned project cannot choose it (ADR 0138).
#[test]
fn the_container_runtime_is_off_and_only_the_owner_turns_it_on() {
    let defaults = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(defaults.level2.runtime, Runtime::Native);

    let owner = Config::resolve(&[user("[level2]\nruntime = \"container\"\n")])
        .expect("valid owner settings");
    assert_eq!(owner.level2.runtime, Runtime::Container);

    let hostile = Config::resolve(&[project("[level2]\nruntime = \"container\"\n")])
        .expect("the project's level2 table is ignored, not an error");
    assert_eq!(hostile.level2.runtime, Runtime::Native);

    assert!(Config::resolve(&[user("[level2]\nruntime = \"vm\"\n")]).is_err());
    // The engine and the root release are a choice per project, not a setting.
    assert!(
        Config::resolve(&[user("[level2.container]\nengine = \"podman\"\n")]).is_err(),
        "no engine setting in the configuration"
    );
}

#[test]
fn later_layers_win_and_untouched_values_stay() {
    let layers = [
        user("[metrics]\ncyclomatic_good_max = 4\ncyclomatic_medium_max = 8\n"),
        project("[metrics]\ncyclomatic_good_max = 3\n"),
        ConfigLayer::from_overrides([("mcp.default_limit", "7")]).expect("valid flag"),
    ];
    let config = Config::resolve(&layers).expect("valid chain");
    assert_eq!(config.metrics.cyclomatic_good_max, 3);
    assert_eq!(config.metrics.cyclomatic_medium_max, 8);
    assert_eq!(config.mcp.default_limit, 7);
    assert_eq!(
        config.watcher.debounce_ms,
        Config::defaults().expect("defaults").watcher.debounce_ms
    );
}

#[test]
fn lists_are_replaced_not_appended() {
    let layer = project("[scan]\nexcluded_folders = [\"out\"]\n");
    let config = Config::resolve(&[layer]).expect("valid");
    assert_eq!(config.scan.excluded_folders, ["out"]);
}

#[test]
fn flags_can_set_lists_and_nested_keys() {
    let layer = ConfigLayer::from_overrides([("scan.excluded_folders", "[\"x\", \"y\"]")])
        .expect("valid flag");
    assert_eq!(layer.source(), LayerSource::Cli);
    let config = Config::resolve(&[layer]).expect("valid");
    assert_eq!(config.scan.excluded_folders, ["x", "y"]);
}

#[test]
fn invalid_toml_is_cfg_102() {
    let error = ConfigLayer::parse(LayerSource::Project, "[metrics\n").expect_err("broken");
    assert_eq!(error.code(), ErrorCode::ConfigParseFailed);
    assert!(matches!(
        error,
        ConfigError::ParseFailed {
            source_layer: LayerSource::Project,
            ..
        }
    ));
    let flag = ConfigLayer::from_overrides([("mcp.max_limit", "not a value")]).expect_err("broken");
    assert_eq!(flag.code(), ErrorCode::ConfigParseFailed);
}

#[test]
fn unknown_keys_are_cfg_103_with_their_path() {
    let top = Config::resolve(&[user("typo = 1\n")]).expect_err("unknown");
    assert_eq!(top.code(), ErrorCode::ConfigUnknownKey);
    let nested = Config::resolve(&[project("[watcher]\ndebounce = 5\n")]).expect_err("unknown");
    let ConfigError::UnknownKey { source_layer, key } = nested else {
        unreachable!("expected an unknown key error");
    };
    assert_eq!(source_layer, LayerSource::Project);
    assert_eq!(key, "watcher.debounce");
}

#[test]
fn a_retired_key_is_ignored_instead_of_stopping_the_start() {
    let user_file = user("[budgets]\nbinary_size_mb = 60\ncold_start_ms = 250\n");
    let flag = ConfigLayer::from_overrides([("budgets.binary_size_mb", "60")]).expect("flag");
    let config = Config::resolve(&[user_file, flag]).expect("the old key is ignored");
    assert_eq!(config.budgets.cold_start_ms, 250);
}

#[test]
fn wrong_types_are_cfg_101() {
    let error = Config::resolve(&[user("[watcher]\ndebounce_ms = \"fast\"\n")]).expect_err("type");
    assert_eq!(error.code(), ErrorCode::ConfigInvalidValue);
    assert!(matches!(error, ConfigError::WrongType { .. }));
    let negative = Config::resolve(&[user("[mcp]\nmax_limit = -1\n")]).expect_err("type");
    assert_eq!(negative.code(), ErrorCode::ConfigInvalidValue);
}

fn out_of_range(text: &str) -> Option<(&'static str, Violation)> {
    match Config::resolve(&[user(text)]) {
        Err(ConfigError::OutOfRange { key, violation }) => Some((key, violation)),
        _ => None,
    }
}

fn assert_rejected(cases: &[(&str, &'static str, Violation)]) {
    for (text, key, violation) in cases {
        assert_eq!(out_of_range(text), Some((*key, *violation)), "{text}");
    }
}

#[test]
fn the_longest_wait_of_the_watcher_is_not_shorter_than_its_quiet_window() {
    assert_rejected(&[(
        "[watcher]\ndebounce_ms = 500\nmax_wait_ms = 100\n",
        "watcher.max_wait_ms",
        Violation::MustNotBeBelow("watcher.debounce_ms"),
    )]);
}

#[test]
fn annotation_limits_are_checked() {
    assert_rejected(&[
        (
            "[annotations]\ndismissed_retention_days = 0\n",
            "annotations.dismissed_retention_days",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_text_chars = 0\n",
            "annotations.max_text_chars",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_title_chars = 0\n",
            "annotations.max_title_chars",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_title_chars = 5000\n",
            "annotations.max_title_chars",
            Violation::MustNotExceed("annotations.max_text_chars"),
        ),
        (
            "[annotations]\ndefault_page_size = 0\n",
            "annotations.default_page_size",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\ndefault_page_size = 600\n",
            "annotations.default_page_size",
            Violation::MustNotExceed("annotations.max_page_size"),
        ),
    ]);
    let limits = Config::defaults().unwrap().annotations.limits();
    assert_eq!((limits.max_text_chars, limits.max_title_chars), (4000, 500));
    let pages = Config::defaults().unwrap().annotations;
    assert_eq!((pages.default_page_size, pages.max_page_size), (100, 500));
}

#[test]
fn the_limits_of_assignee_name_and_parameters_are_checked() {
    assert_rejected(&[
        (
            "[annotations]\nmax_assignee_chars = 0\n",
            "annotations.max_assignee_chars",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_name_chars = 0\n",
            "annotations.max_name_chars",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_parameter_chars = 0\n",
            "annotations.max_parameter_chars",
            Violation::MustBePositive,
        ),
        (
            "[annotations]\nmax_parameters = 0\n",
            "annotations.max_parameters",
            Violation::MustBePositive,
        ),
    ]);
    let defaults = Config::defaults().unwrap().annotations;
    assert_eq!(
        (
            defaults.max_assignee_chars,
            defaults.max_name_chars,
            defaults.max_parameter_chars,
            defaults.max_parameters
        ),
        (100, 500, 200, 32)
    );
}

#[test]
fn counts_and_percentages_are_checked() {
    assert_rejected(&[
        (
            "[watcher]\ndebounce_ms = 0\n",
            "watcher.debounce_ms",
            Violation::MustBePositive,
        ),
        (
            "[similarity]\nngram_size = 0\n",
            "similarity.ngram_size",
            Violation::MustBePositive,
        ),
        (
            "[similarity]\nwindow_size = 0\n",
            "similarity.window_size",
            Violation::MustBePositive,
        ),
        (
            "[budgets]\nidle_cpu_percent = 101\n",
            "budgets.idle_cpu_percent",
            Violation::MustBePercent,
        ),
        (
            "[budgets]\ncold_start_ms = 0\n",
            "budgets.cold_start_ms",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn metric_thresholds_are_checked() {
    assert_rejected(&[
        (
            "[metrics]\ncyclomatic_good_max = 10\n",
            "metrics.cyclomatic_good_max",
            Violation::MustBeBelow("metrics.cyclomatic_medium_max"),
        ),
        (
            "[metrics]\nmaintainability_good_min = 30\n",
            "metrics.maintainability_good_min",
            Violation::MustBeAbove("metrics.maintainability_medium_min"),
        ),
        (
            "[metrics]\ninstability_medium_max = 1.5\n",
            "metrics.instability_medium_max",
            Violation::MustBeShare,
        ),
        (
            "[metrics]\ninstability_stable_max = nan\n",
            "metrics.instability_stable_max",
            Violation::MustBeShare,
        ),
        (
            "[metrics]\ninstability_stable_max = 0.9\n",
            "metrics.instability_stable_max",
            Violation::MustNotExceed("metrics.instability_medium_max"),
        ),
    ]);
}

#[test]
fn the_default_depth_must_not_exceed_the_maximum() {
    assert_rejected(&[(
        "[mcp]\ndefault_depth = 9\n",
        "mcp.default_depth",
        Violation::MustNotExceed("mcp.max_depth"),
    )]);
}

#[test]
fn the_similar_code_settings_are_checked() {
    assert_rejected(&[
        (
            "[mcp]\ndefault_similarity_percent = 0\n",
            "mcp.default_similarity_percent",
            Violation::MustBePositive,
        ),
        (
            "[mcp]\ndefault_similarity_percent = 101\n",
            "mcp.default_similarity_percent",
            Violation::MustBePercent,
        ),
        (
            "[mcp]\nmax_snippet_bytes = 0\n",
            "mcp.max_snippet_bytes",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn limits_and_folders_are_checked() {
    assert_rejected(&[
        (
            "[mcp]\ndefault_limit = 500\n",
            "mcp.default_limit",
            Violation::MustNotExceed("mcp.max_limit"),
        ),
        (
            "[scan]\nexcluded_folders = []\n",
            "scan.excluded_folders",
            Violation::MustNotBeEmpty,
        ),
        (
            "[scan]\nexcluded_folders = [\"a/b\"]\n",
            "scan.excluded_folders",
            Violation::MustBeFolderName,
        ),
        (
            "[scan]\nexcluded_folders = [\"\"]\n",
            "scan.excluded_folders",
            Violation::MustBeFolderName,
        ),
        (
            "[scan]\nparse_timeout_ms = 0\n",
            "scan.parse_timeout_ms",
            Violation::MustBePositive,
        ),
        (
            "[scan]\nmax_source_mb = 0\n",
            "scan.max_source_mb",
            Violation::MustBePositive,
        ),
        (
            "[server]\nport = 0\n",
            "server.port",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_limit_of_shared_fingerprints_is_checked() {
    assert_rejected(&[(
        "[conventions]\nduplicate_max_owners = 0\n",
        "conventions.duplicate_max_owners",
        Violation::MustBePositive,
    )]);
}

#[test]
fn level2_limits_are_checked() {
    assert_rejected(&[
        (
            "[level2]\nmax_index_bytes = 0\n",
            "level2.max_index_bytes",
            Violation::MustBePositive,
        ),
        (
            "[level2]\nmax_created_symbols = 0\n",
            "level2.max_created_symbols",
            Violation::MustBePositive,
        ),
        (
            "[level2]\nmin_mapped = 1.5\n",
            "level2.min_mapped",
            Violation::MustBeShare,
        ),
        (
            "[level2]\nmin_language_share = 1.5\n",
            "level2.min_language_share",
            Violation::MustBeShare,
        ),
    ]);
}

#[test]
fn the_editor_link_and_the_ui_are_checked() {
    assert_rejected(&[
        (
            "[editor]\nurl_template = \"javascript:alert({path})\"\n",
            "editor.url_template",
            Violation::MustUseAllowedScheme("editor.allowed_schemes"),
        ),
        (
            "[editor]\nurl_template = \"no-scheme-{path}\"\n",
            "editor.url_template",
            Violation::MustUseAllowedScheme("editor.allowed_schemes"),
        ),
        (
            "[editor]\nurl_template = \"vscode://file/x\"\n",
            "editor.url_template",
            Violation::MustContainPath,
        ),
        (
            "[editor]\nallowed_schemes = []\n",
            "editor.allowed_schemes",
            Violation::MustNotBeEmpty,
        ),
        (
            "[editor]\nallowed_schemes = [\"VSCode\"]\n",
            "editor.allowed_schemes",
            Violation::MustBeUrlScheme,
        ),
        (
            "[ui]\nlaunch_code_seconds = 0\n",
            "ui.launch_code_seconds",
            Violation::MustBePositive,
        ),
        (
            "[ui]\ndefault_theme = \"\"\n",
            "ui.default_theme",
            Violation::MustBeFolderName,
        ),
        ("[ui]\ndir = \"\"\n", "ui.dir", Violation::MustNotBeEmpty),
    ]);
}

#[test]
fn an_empty_language_id_in_the_approximate_list_is_rejected() {
    assert_rejected(&[(
        "[ui]\napproximate_languages = [\"python\", \" \"]\n",
        "ui.approximate_languages",
        Violation::MustNotBeEmpty,
    )]);
}

#[test]
fn the_polling_of_the_switch_and_the_pause_of_the_window_are_checked() {
    assert_rejected(&[
        (
            "[ui]\nlevel2_poll_seconds = 0\n",
            "ui.level2_poll_seconds",
            Violation::MustBePositive,
        ),
        (
            "[ui]\nlevel2_poll_seconds = 10\nlevel2_poll_max_seconds = 5\n",
            "ui.level2_poll_max_seconds",
            Violation::MustNotBeBelow("ui.level2_poll_seconds"),
        ),
        (
            "[level2]\nconfirm_window_cooldown_seconds = 0\n",
            "level2.confirm_window_cooldown_seconds",
            Violation::MustBePositive,
        ),
        (
            "[level2]\nmax_parallel_runs = 0\n",
            "level2.max_parallel_runs",
            Violation::MustBePositive,
        ),
        (
            "[level2]\nmax_parallel_runs = 9\n",
            "level2.max_parallel_runs",
            Violation::MustNotPass(8),
        ),
        (
            "[level2]\nui_cooldown_seconds = 9\n",
            "level2.ui_cooldown_seconds",
            Violation::MustReach(10),
        ),
    ]);
}

/// A place of the compilation database that leaves the project folder, is no `.json` file or is
/// one too many is refused.
#[test]
fn the_places_of_the_compilation_database_are_checked() {
    assert_rejected(&[
        (
            "[level2]\ncompile_commands = [\"../cc.json\"]\n",
            "level2.compile_commands",
            Violation::MustBeProjectFile,
        ),
        (
            "[level2]\ncompile_commands = [\"/etc/cc.json\"]\n",
            "level2.compile_commands",
            Violation::MustBeProjectFile,
        ),
        (
            "[level2]\ncompile_commands = [\"out\\\\cc.json\"]\n",
            "level2.compile_commands",
            Violation::MustBeProjectFile,
        ),
        (
            "[level2]\ncompile_commands = [\"out/cc.txt\"]\n",
            "level2.compile_commands",
            Violation::MustBeProjectFile,
        ),
        (
            "[level2]\ncompile_commands = [\"a.json\",\"b.json\",\"c.json\",\"d.json\",\"e.json\",\"f.json\",\"g.json\",\"h.json\",\"i.json\"]\n",
            "level2.compile_commands",
            Violation::MustNotPass(8),
        ),
    ]);
}

/// The places of the compilation database come from the owner only, and a project cannot name them.
#[test]
fn the_places_of_the_compilation_database_are_the_owners_choice() {
    let defaults = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(defaults.level2.compile_commands, Vec::<String>::new());
    let owner = Config::resolve(&[user(
        "[level2]\ncompile_commands = [\"out/debug/compile_commands.json\"]\n",
    )])
    .expect("valid owner settings");
    assert_eq!(
        owner.level2.compile_commands,
        ["out/debug/compile_commands.json"]
    );
    let hostile = Config::resolve(&[project("[level2]\ncompile_commands = [\"out/x.json\"]\n")])
        .expect("the project's level2 table is ignored, not an error");
    assert_eq!(hostile.level2.compile_commands, Vec::<String>::new());
}

/// A limit of level 2 above its ceiling is refused, whether the file, a flag or the UI sets it
/// (ADR 0167).
#[test]
fn the_limits_of_level_2_have_ceilings() {
    assert_rejected(&[
        (
            "[level2]\nmax_index_bytes = 4294967297\nmax_output_bytes = 5000000000\n",
            "level2.max_index_bytes",
            Violation::MustNotPass(4_294_967_296),
        ),
        (
            "[level2]\nmax_output_bytes = 17179869185\n",
            "level2.max_output_bytes",
            Violation::MustNotPass(17_179_869_184),
        ),
        (
            "[compare]\nmax_lines = 10001\n",
            "compare.max_lines",
            Violation::MustNotPass(10_000),
        ),
        (
            "[level2]\nmax_memory_mb = 1048577\n",
            "level2.max_memory_mb",
            Violation::MustNotPass(1_048_576),
        ),
        (
            "[level2]\nmax_created_symbols = 10000001\n",
            "level2.max_created_symbols",
            Violation::MustNotPass(10_000_000),
        ),
        (
            "[level2]\ntimeout_seconds = 43201\n",
            "level2.timeout_seconds",
            Violation::MustNotPass(43_200),
        ),
    ]);
}

#[test]
fn the_size_of_a_graph_box_must_be_positive() {
    assert_rejected(&[
        (
            "[graph]\nnode_width = 0\n",
            "graph.node_width",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nnode_height = 0\n",
            "graph.node_height",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nrow_boxes = 0\n",
            "graph.row_boxes",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nrisk_max = 0\n",
            "graph.risk_max",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nmax_modules = 0\n",
            "graph.max_modules",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nsuggest_max_layers = 0\n",
            "graph.suggest_max_layers",
            Violation::MustBePositive,
        ),
        (
            "[graph]\nmax_places = 0\n",
            "graph.max_places",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_export_limit_must_be_positive() {
    assert_rejected(&[(
        "[export]\nmax_references = 0\n",
        "export.max_references",
        Violation::MustBePositive,
    )]);
}

#[test]
fn the_comparison_limits_must_be_positive() {
    assert_rejected(&[
        (
            "[compare]\nmax_symbols = 0\n",
            "compare.max_symbols",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nmax_usages = 0\n",
            "compare.max_usages",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nmax_lines = 0\n",
            "compare.max_lines",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_comparison_limits_have_defaults() {
    let config = Config::resolve(&[]).expect("valid");
    assert_eq!(config.compare.max_symbols, 200);
    assert_eq!(config.compare.max_usages, 50);
    assert_eq!(config.compare.max_lines, 2000);
}

#[test]
fn the_metric_thresholds_must_be_positive_and_have_defaults() {
    assert_rejected(&[(
        "[compare]\nrisk_soft_for_medium = 0\n",
        "compare.risk_soft_for_medium",
        Violation::MustBePositive,
    )]);
    assert_rejected(&[(
        "[compare]\nrisk_many_callers = 0\n",
        "compare.risk_many_callers",
        Violation::MustBePositive,
    )]);
    assert_rejected(&[(
        "[compare]\nmetric_min_cc = 0\n",
        "compare.metric_min_cc",
        Violation::MustBePositive,
    )]);
    let compare = Config::resolve(&[]).expect("valid").compare;
    assert_eq!(compare.risk_many_callers, 10);
    assert_eq!(compare.risk_soft_for_medium, 2);
    assert_eq!(compare.metric_min_cc, 2);
    assert_eq!(compare.metric_min_mi, 5);
    assert_eq!(compare.metric_min_ce, 2);
    assert_eq!(compare.metric_min_instability, 100);
    assert_eq!(compare.metric_loc_growth, 20);
    assert_eq!(compare.base_scan_per_hour, 6);
    assert_eq!(compare.base_snapshots_kept, 3);
}

#[test]
fn the_limits_of_a_base_scan_must_be_positive() {
    assert_rejected(&[
        (
            "[compare]\nbase_scan_max_files = 0\n",
            "compare.base_scan_max_files",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nbase_scan_max_bytes = 0\n",
            "compare.base_scan_max_bytes",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nbase_scan_max_seconds = 0\n",
            "compare.base_scan_max_seconds",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nbase_scan_per_hour = 0\n",
            "compare.base_scan_per_hour",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nbase_fetch_max_bytes = 0\n",
            "compare.base_fetch_max_bytes",
            Violation::MustBePositive,
        ),
        (
            "[compare]\nbase_snapshots_kept = 0\n",
            "compare.base_snapshots_kept",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_limits_of_the_work_area_are_checked() {
    assert_rejected(&[
        (
            "[work]\npoll_seconds = 14\n",
            "work.poll_seconds",
            Violation::MustReach(15),
        ),
        (
            "[work]\nfetch_depth = 201\n",
            "work.fetch_depth",
            Violation::MustNotPass(200),
        ),
        (
            "[work]\nfetch_depth = 0\n",
            "work.fetch_depth",
            Violation::MustBePositive,
        ),
        (
            "[work]\nstates_kept = 0\n",
            "work.states_kept",
            Violation::MustBePositive,
        ),
        (
            "[work]\ntask_file_bytes = 1048577\n",
            "work.task_file_bytes",
            Violation::MustNotPass(1_048_576),
        ),
        (
            "[work]\ntask_file_bytes = 0\n",
            "work.task_file_bytes",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_limits_of_the_text_to_copy_are_checked() {
    assert_rejected(&[
        (
            "[work]\ncopy_chars = 0\n",
            "work.copy_chars",
            Violation::MustBePositive,
        ),
        (
            "[work]\ncopy_items = 0\n",
            "work.copy_items",
            Violation::MustBePositive,
        ),
        (
            "[work]\ncopy_name_chars = 0\n",
            "work.copy_name_chars",
            Violation::MustBePositive,
        ),
        (
            "[work]\nplan_chars = 0\n",
            "work.plan_chars",
            Violation::MustBePositive,
        ),
        (
            "[work]\nplan_writes_per_hour = 0\n",
            "work.plan_writes_per_hour",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_depth_of_the_environment_is_one_to_three() {
    assert_rejected(&[
        (
            "[work]\nenv_depth = 0\n",
            "work.env_depth",
            Violation::MustBePositive,
        ),
        (
            "[work]\nenv_depth = 4\n",
            "work.env_depth",
            Violation::MustNotPass(3),
        ),
    ]);
}

#[test]
fn a_bad_folder_root_of_the_work_area_is_rejected() {
    assert_rejected(&[
        (
            "[work]\nfolder_roots = [\"/\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nfolder_roots = [\"\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nfolder_roots = [\"relative/dir\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nfolder_roots = [\"C:\\\\\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nfolder_roots = [\"/srv/../etc\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nfolder_roots = [\"/srv/a\\u0007b\"]\n",
            "work.folder_roots",
            Violation::MustBeFolderRoot,
        ),
        (
            "[work]\nmax_ref_list_bytes = 0\n",
            "work.max_ref_list_bytes",
            Violation::MustBePositive,
        ),
    ]);
}

#[test]
fn the_work_area_is_off_by_default_and_the_project_file_cannot_switch_it_on() {
    let defaults = Config::resolve(&[]).expect("valid");
    assert!(!defaults.work.enabled);
    assert_eq!(defaults.work.folder_roots, Vec::<String>::new());
    assert_eq!(defaults.work.states_kept, 5);
    let config = Config::resolve(&[project(
        "[work]\nenabled = true\nfolder_roots = [\"/tmp\"]\nstates_kept = 99\n",
    )])
    .expect("valid");
    assert!(!config.work.enabled, "the table is not read at all");
    assert_eq!(config.work.folder_roots, Vec::<String>::new());
    assert_eq!(config.work.states_kept, 5);
}

#[test]
fn the_calls_with_a_describing_argument_are_names_with_an_optional_prefix_mark() {
    for entry in ["i18n.t", "t*x", "", "*", "a b", "t(\\d+)"] {
        assert_rejected(&[(
            &format!("[conventions]\nexempt_calls = [{entry:?}]\n"),
            "conventions.exempt_calls",
            Violation::MustBeCallName,
        )]);
    }
    let config = Config::resolve(&[user(
        "[conventions]\nexempt_calls = [\"text\", \"ensure*\"]\n",
    )])
    .expect("valid");
    assert_eq!(config.conventions.exempt_calls, ["text", "ensure*"]);
    assert!(
        Config::defaults()
            .expect("defaults")
            .conventions
            .exempt_calls
            .contains(&"t".to_owned())
    );
}

#[test]
fn the_allowed_numbers_are_numbers_as_the_code_writes_them() {
    for entry in ["", "-", "two", "1e3", "1.", ".5", "--1", "1,5", "0x10"] {
        assert_rejected(&[(
            &format!("[conventions]\nallowed_numbers = [{entry:?}]\n"),
            "conventions.allowed_numbers",
            Violation::MustBeNumber,
        )]);
    }
    let config = Config::resolve(&[user(
        "[conventions]\nallowed_numbers = [\"2\", \"-1\", \"0.5\"]\nallowed_strings = [\"/\", \"\"]\n",
    )])
    .expect("valid");
    assert_eq!(config.conventions.allowed_numbers, ["2", "-1", "0.5"]);
    assert_eq!(config.conventions.allowed_strings, ["/", ""]);
    let defaults = Config::defaults().expect("defaults").conventions;
    assert_eq!(defaults.allowed_numbers, ["0", "1"]);
    assert_eq!(defaults.allowed_strings, [""]);
}

#[test]
fn every_error_maps_to_a_registered_code() {
    let error = Config::resolve(&[user("[watcher]\ndebounce_ms = 0\n")]).expect_err("range");
    assert_eq!(error.code().id(), "CFG-101");
    assert_eq!(
        error.to_string(),
        ErrorCode::ConfigInvalidValue.description()
    );
}

#[test]
fn layers_are_empty_by_default_and_come_from_the_project_file() {
    assert_eq!(Config::defaults().expect("defaults").layers.len(), 0);
    let text = "[[layers]]\nname = \"domain\"\nnamespaces = [\"crates::domain\"]\n\n[[layers]]\nname = \"app\"\nnamespaces = [\"crates::app\", \"crates::cli\"]\n";
    let config = Config::resolve(&[project(text)]).expect("valid layers");
    let layers = config.project_layers();
    let names: Vec<&str> = layers.iter().map(|layer| layer.name.as_str()).collect();
    assert_eq!(names, ["domain", "app"]);
    assert!(layers[1].owns("crates::cli::src::main"));
    assert!(!layers[1].owns("crates::application"));
}

#[test]
fn a_layer_needs_a_unique_name_and_a_namespace() {
    assert_rejected(&[
        (
            "[[layers]]\nname = \"a\"\nnamespaces = []\n",
            "layers",
            Violation::MustBeLayerRule,
        ),
        (
            "[[layers]]\nname = \"a\"\nnamespaces = [\"x\"]\n[[layers]]\nname = \"a\"\nnamespaces = [\"y\"]\n",
            "layers",
            Violation::MustBeLayerRule,
        ),
        (
            "[[layers]]\nname = \"\"\nnamespaces = [\"x\"]\n",
            "layers",
            Violation::MustBeLayerRule,
        ),
        (
            "[[layers]]\nname = \"a\"\nnamespaces = [\"x\"]\nmay_use = [\"missing\"]\n",
            "layers",
            Violation::MustBeLayerRule,
        ),
    ]);
}

#[test]
fn a_layer_may_limit_its_dependencies_to_declared_layers() {
    let text = "[[layers]]\nname = \"a\"\nnamespaces = [\"x\"]\nmay_use = [\"b\"]\n\n[[layers]]\nname = \"b\"\nnamespaces = [\"y\"]\nmay_use = []\n\n[[layers]]\nname = \"c\"\nnamespaces = [\"z\"]\n";
    let layers = Config::resolve(&[project(text)])
        .expect("valid")
        .project_layers();
    assert_eq!(layers[0].may_use.as_ref().map(Vec::len), Some(1));
    assert_eq!(layers[1].may_use, Some(Vec::new()));
    assert_eq!(layers[2].may_use, None);
}

#[test]
fn a_layer_level_is_a_row_number_or_the_side_lane() {
    let text = "[[layers]]\nname = \"a\"\nnamespaces = [\"x\"]\nlevel = 2\n\n[[layers]]\nname = \"b\"\nnamespaces = [\"y\"]\nlevel = \"side\"\n\n[[layers]]\nname = \"c\"\nnamespaces = [\"z\"]\n";
    let layers = Config::resolve(&[project(text)])
        .expect("valid")
        .project_layers();
    assert_eq!(layers[0].level, Some(codeskimr_domain::LayerLevel::Row(2)));
    assert_eq!(layers[1].level, Some(codeskimr_domain::LayerLevel::Side));
    assert_eq!(layers[2].level, None);
}

#[test]
fn a_layer_level_that_is_neither_a_row_nor_the_side_lane_is_refused() {
    for level in ["0", "\"top\"", "-1", "1.5"] {
        let text = format!("[[layers]]\nname = \"a\"\nnamespaces = [\"x\"]\nlevel = {level}\n");
        let error = Config::resolve(&[project(&text)]).expect_err(level);
        assert_eq!(error.code(), ErrorCode::ConfigInvalidValue, "{level}");
    }
}

#[test]
fn the_project_file_may_lower_the_scan_limits_but_not_raise_them() {
    let defaults = Config::defaults().expect("defaults").scan;
    let lowered = project("[scan]\nmax_source_mb = 10\nparse_timeout_ms = 100\n");
    let scan = Config::resolve(&[lowered]).expect("valid").scan;
    assert_eq!((scan.max_source_mb, scan.parse_timeout_ms), (10, 100));
    let raised = project("[scan]\nmax_source_mb = 999999\nparse_timeout_ms = 999999\n");
    let scan = Config::resolve(&[raised]).expect("valid").scan;
    assert_eq!(scan.max_source_mb, defaults.max_source_mb);
    assert_eq!(scan.parse_timeout_ms, defaults.parse_timeout_ms);
}

#[test]
fn the_project_file_can_neither_raise_nor_lower_the_limits_of_a_base_scan() {
    let defaults = Config::defaults().expect("defaults").compare;
    let text = "[compare]\nbase_scan_max_files = 1\nbase_scan_max_entries = 1\n\
        base_scan_max_bytes = 1\nbase_scan_max_file_bytes = 1\nbase_scan_max_depth = 1\n\
        base_scan_max_seconds = 1\nbase_scan_per_hour = 999999\nbase_fetch_seconds = 999999\n\
        base_fetch_max_bytes = 999999999999\nbase_snapshots_kept = 999999\nmax_symbols = 7\n";
    let compare = Config::resolve(&[project(text)]).expect("valid").compare;
    assert_eq!(compare.base_scan_max_files, defaults.base_scan_max_files);
    assert_eq!(
        compare.base_scan_max_entries,
        defaults.base_scan_max_entries
    );
    assert_eq!(compare.base_scan_max_bytes, defaults.base_scan_max_bytes);
    assert_eq!(
        compare.base_scan_max_file_bytes,
        defaults.base_scan_max_file_bytes
    );
    assert_eq!(compare.base_scan_max_depth, defaults.base_scan_max_depth);
    assert_eq!(
        compare.base_scan_max_seconds,
        defaults.base_scan_max_seconds
    );
    assert_eq!(compare.base_scan_per_hour, defaults.base_scan_per_hour);
    assert_eq!(compare.base_fetch_seconds, defaults.base_fetch_seconds);
    assert_eq!(compare.base_fetch_max_bytes, defaults.base_fetch_max_bytes);
    assert_eq!(compare.base_snapshots_kept, defaults.base_snapshots_kept);
    assert_eq!(
        compare.max_symbols, 7,
        "the other settings of the table still count"
    );
}

#[test]
fn the_project_file_may_lower_the_memory_limit_but_not_raise_it() {
    let defaults = Config::defaults().expect("defaults").scan;
    assert_eq!(defaults.max_memory_mb, 16384);
    let lowered = project("[scan]\nmax_memory_mb = 2048\n");
    let scan = Config::resolve(&[lowered]).expect("valid").scan;
    assert_eq!(scan.max_memory_mb, 2048);
    let raised = project("[scan]\nmax_memory_mb = 4000000000\n");
    let scan = Config::resolve(&[raised]).expect("valid").scan;
    assert_eq!(scan.max_memory_mb, defaults.max_memory_mb);
    let user_file = user("[scan]\nmax_memory_mb = 32768\n");
    let scan = Config::resolve(&[user_file]).expect("valid").scan;
    assert_eq!(scan.max_memory_mb, 32768);
}

#[test]
fn the_project_file_may_lower_the_candidate_limit_but_not_raise_it() {
    let defaults = Config::defaults().expect("defaults").scan;
    let lowered = project("[scan]\nmax_candidates = 10\n");
    let scan = Config::resolve(&[lowered]).expect("valid").scan;
    assert_eq!(scan.max_candidates, 10);
    let raised = project("[scan]\nmax_candidates = 4000000000\n");
    let scan = Config::resolve(&[raised]).expect("valid").scan;
    assert_eq!(scan.max_candidates, defaults.max_candidates);
    let user_file = user("[scan]\nmax_candidates = 500\n");
    let scan = Config::resolve(&[user_file]).expect("valid").scan;
    assert_eq!(scan.max_candidates, 500);
}

#[test]
fn the_user_file_and_flags_can_raise_the_scan_limits_and_the_project_stays_below_them() {
    let user_file = user("[scan]\nmax_source_mb = 4096\n");
    let raised_by_project = project("[scan]\nmax_source_mb = 8192\n");
    let scan = Config::resolve(&[user_file.clone(), raised_by_project])
        .expect("valid")
        .scan;
    assert_eq!(
        scan.max_source_mb, 4096,
        "the project may not pass the user's value"
    );
    let flag = ConfigLayer::from_overrides([("scan.max_source_mb", "8192")]).expect("flag");
    let scan = Config::resolve(&[user_file, flag]).expect("valid").scan;
    assert_eq!(scan.max_source_mb, 8192, "a flag may raise it");
}

#[test]
fn the_project_file_cannot_lift_the_export_limit() {
    let raised = project("[export]\nmax_references = 999999999\n");
    let config =
        Config::resolve(&[user("[export]\nmax_references = 1000\n"), raised]).expect("valid");
    assert_eq!(config.export.max_references, 1000);
    let config = Config::resolve(&[project("[export]\nmax_references = 5\n")]).expect("valid");
    assert_eq!(
        config.export.max_references, 600_000,
        "the table is not read at all"
    );
}

#[test]
fn the_signature_limit_must_be_positive() {
    assert_rejected(&[(
        "[scan]\nmax_signature_chars = 0\n",
        "scan.max_signature_chars",
        Violation::MustBePositive,
    )]);
}

#[test]
fn a_chain_of_tsconfig_files_may_pass_five_files_by_default() {
    let config = Config::defaults().expect("shipped defaults are valid");
    assert_eq!(config.scan.max_tsconfig_depth, 5);
}

#[test]
fn the_depth_of_a_tsconfig_chain_must_be_positive() {
    assert_rejected(&[(
        "[scan]\nmax_tsconfig_depth = 0\n",
        "scan.max_tsconfig_depth",
        Violation::MustBePositive,
    )]);
}

#[test]
fn the_depth_of_a_tsconfig_chain_has_an_upper_limit() {
    assert_rejected(&[(
        "[scan]\nmax_tsconfig_depth = 33\n",
        "scan.max_tsconfig_depth",
        Violation::MustNotPass(32),
    )]);
}

#[test]
fn a_project_file_cannot_change_the_editor_or_the_ui() {
    let text = "[editor]\nurl_template = \"evil://{path}\"\nallowed_schemes = [\"evil\"]\n[ui]\ndir = \"/tmp/elsewhere\"\nlaunch_code_seconds = 3600\n";
    let from_project = Config::resolve(&[project(text)]).expect("the tables are dropped");
    let defaults = Config::defaults().expect("defaults");
    assert_eq!(
        from_project.editor.url_template,
        defaults.editor.url_template
    );
    assert_eq!(
        from_project.editor.allowed_schemes,
        defaults.editor.allowed_schemes
    );
    assert_eq!(from_project.ui.dir, defaults.ui.dir);
    assert_eq!(
        from_project.ui.launch_code_seconds,
        defaults.ui.launch_code_seconds
    );
    let from_user = Config::resolve(&[user("[ui]\ndir = \"/tmp/elsewhere\"\n")]).expect("valid");
    assert_eq!(from_user.ui.dir, "/tmp/elsewhere");
}

#[test]
fn a_project_file_cannot_switch_on_the_ai_explanation_but_the_user_file_can() {
    let text = "[explain.ai]\nenabled = true\nprovider = \"local\"\nlocal_endpoint = \"http://127.0.0.1:1\"\nmax_chars = 999999\n[explain.flow]\nmax_nodes = 7\n";
    let from_project = Config::resolve(&[project(text)]).expect("the table is dropped");
    let defaults = Config::defaults().expect("defaults");
    assert_eq!(from_project.explain.ai, defaults.explain.ai);
    assert!(!from_project.explain.ai.enabled);
    assert_eq!(from_project.explain.flow.max_nodes, 7);
    let from_user =
        Config::resolve(&[user("[explain.ai]\nenabled = true\nprovider = \"local\"\n")])
            .expect("valid");
    assert!(from_user.explain.ai.enabled);
    assert_eq!(
        from_user.explain.ai.provider,
        codeskimr_application::config::AiProvider::Local
    );
}

#[test]
fn schemes_that_run_code_or_read_files_are_never_editor_schemes() {
    assert_rejected(&[
        (
            "[editor]\nallowed_schemes = [\"vscode\", \"javascript\"]\n",
            "editor.allowed_schemes",
            Violation::MustNotRunCode,
        ),
        (
            "[editor]\nallowed_schemes = [\"file\"]\nurl_template = \"file://{path}\"\n",
            "editor.allowed_schemes",
            Violation::MustNotRunCode,
        ),
        (
            "[editor]\nallowed_schemes = [\"vbscript\", \"data\"]\n",
            "editor.allowed_schemes",
            Violation::MustNotRunCode,
        ),
    ]);
}

#[test]
fn the_project_file_keeps_an_exception_list_for_unused_symbols() {
    let defaults = Config::defaults().expect("defaults");
    assert_eq!(defaults.unused.ignore.len(), 0);
    let text = "[[unused.ignore]]\npaths = [\"Data/Migrations/**\"]\nreason = \"called by the migration tool\"\n\n[[unused.ignore]]\nsymbols = [\"*.DesignTimeFactory\"]\npaths = [\"Data/*\"]\nreason = \"only for dotnet ef\"\n";
    let config = Config::resolve(&[project(text)]).expect("valid list");
    let [first, second] = config.unused.ignore.as_slice() else {
        panic!("two entries");
    };
    assert!(first.covers(
        "Data/Migrations/20260101_Init.cs",
        "Data.Migrations.Init.Up"
    ));
    assert!(!first.covers("Api/Startup.cs", "Api.Startup.ConfigureServices"));
    assert!(second.covers("Data/DesignTimeFactory.cs", "Data.DesignTimeFactory"));
    assert!(!second.covers("Api/DesignTimeFactory.cs", "Api.DesignTimeFactory"));
}

#[test]
fn an_exception_needs_a_reason_and_a_pattern() {
    assert_rejected(&[
        (
            "[[unused.ignore]]\npaths = [\"a/**\"]\nreason = \"\"\n",
            "unused.ignore",
            Violation::MustBeUnusedIgnore,
        ),
        (
            "[[unused.ignore]]\nreason = \"why\"\n",
            "unused.ignore",
            Violation::MustBeUnusedIgnore,
        ),
        (
            "[[unused.ignore]]\nsymbols = [\" \"]\nreason = \"why\"\n",
            "unused.ignore",
            Violation::MustBeUnusedIgnore,
        ),
    ]);
}

#[test]
fn the_project_file_holds_architecture_rules() {
    let defaults = Config::defaults().expect("defaults");
    assert_eq!(defaults.rules.cycles, CycleRule::Off);
    assert_eq!(defaults.rules.forbid.len(), 0);
    let text = "[rules]\ncycles = \"deny\"\n\n[[rules.forbid]]\nfrom = \"A.Reports\"\nto = \"A.Checkout\"\nreason = \"split\"\n\n[[rules.public_api]]\nmodule = \"A.Data\"\ninternal = [\"A.Data.Internal\"]\n";
    let config = Config::resolve(&[project(text)]).expect("valid rules");
    assert_eq!(config.rules.cycles, CycleRule::Deny);
    assert_eq!(config.rules.forbid[0].reason.as_deref(), Some("split"));
    assert_eq!(config.rules.public_api[0].internal, ["A.Data.Internal"]);
}

#[test]
fn an_architecture_rule_needs_valid_prefixes_that_make_sense() {
    let bad = [
        "[[rules.forbid]]\nfrom = \"A\"\nto = \"A.B\"\n",
        "[[rules.forbid]]\nfrom = \"A.B\"\nto = \"A.B\"\n",
        "[[rules.forbid]]\nfrom = \"\"\nto = \"A\"\n",
        "[[rules.public_api]]\nmodule = \"A\"\ninternal = []\n",
        "[[rules.public_api]]\nmodule = \"A\"\ninternal = [\"A\"]\n",
        "[[rules.public_api]]\nmodule = \"A\"\ninternal = [\"B.Inner\"]\n",
        "[[rules.forbid]]\nfrom = \"A\"\nto = \"B\"\n\n[[rules.forbid]]\nfrom = \"A\"\nto = \"B\"\n",
        "[[rules.public_api]]\nmodule = \"A\"\ninternal = [\"A.X\"]\n\n[[rules.public_api]]\nmodule = \"A\"\ninternal = [\"A.Y\"]\n",
    ];
    let cases: Vec<_> = bad
        .iter()
        .map(|text| (*text, "rules", Violation::MustBeArchitectureRule))
        .collect();
    assert_rejected(&cases);
    assert!(Config::resolve(&[project("[rules]\ncycles = \"sometimes\"\n")]).is_err());
}

const BRIDGE_RULE: &str = "[[bridges.rule]]\nname = \"orders\"\nkind = \"route\"\ncontract = \"GET /api/orders/{id}\"\nreason = \"the client reads an order\"\n\n[bridges.rule.provider]\nlanguage = \"csharp\"\nsymbols = [\"Orders.Get*\"]\n\n[bridges.rule.consumer]\nlanguage = \"typescript\"\npaths = [\"web/**\"]\n";

#[test]
fn the_project_file_holds_bridge_rules() {
    let defaults = Config::defaults().expect("defaults");
    assert_eq!(defaults.bridges.rule.len(), 0);
    assert_eq!(defaults.bridges.max_links, 500);
    let config = Config::resolve(&[project(BRIDGE_RULE)]).expect("valid bridge");
    let rule = &config.bridges.rule[0];
    assert_eq!(rule.name, "orders");
    assert_eq!(rule.kind, BridgeKind::Route);
    assert!(
        rule.provider
            .covers("csharp", "Api/Orders.cs", "Orders.GetOne")
    );
    assert!(
        !rule
            .provider
            .covers("java", "Api/Orders.cs", "Orders.GetOne")
    );
    assert!(
        !rule
            .provider
            .covers("csharp", "Api/Orders.cs", "Orders.Create")
    );
    assert!(
        rule.consumer
            .covers("typescript", "web/api/orders.ts", "getOrder")
    );
    assert!(
        !rule
            .consumer
            .covers("typescript", "server/orders.ts", "getOrder")
    );
}

#[test]
fn a_bridge_rule_needs_a_name_a_contract_and_two_sides_with_a_condition() {
    let side = "[bridges.rule.provider]\nlanguage = \"rust\"\n\n[bridges.rule.consumer]\nlanguage = \"python\"\n";
    let head = "[[bridges.rule]]\nkind = \"name\"\n";
    let bad = [
        format!("{head}name = \"\"\ncontract = \"c\"\n\n{side}"),
        format!("{head}name = \"a\"\ncontract = \" \"\n\n{side}"),
        format!(
            "{head}name = \"a\"\ncontract = \"c\"\n\n[bridges.rule.provider]\n\n[bridges.rule.consumer]\nlanguage = \"python\"\n"
        ),
        format!(
            "{head}name = \"a\"\ncontract = \"c\"\n\n[bridges.rule.provider]\nsymbols = [\" \"]\n\n[bridges.rule.consumer]\nlanguage = \"python\"\n"
        ),
        format!(
            "{head}name = \"a\"\ncontract = \"c\"\n\n{side}\n{head}name = \"a\"\ncontract = \"d\"\n\n{side}"
        ),
    ];
    let cases: Vec<_> = bad
        .iter()
        .map(|text| (text.as_str(), "bridges", Violation::MustBeBridgeRule))
        .collect();
    assert_rejected(&cases);
    assert!(
        Config::resolve(&[project(
            "[[bridges.rule]]\nname = \"a\"\nkind = \"wire\"\ncontract = \"c\"\n"
        )])
        .is_err()
    );
    assert!(Config::resolve(&[project("[bridges]\nmax_links = 0\n")]).is_err());
}

#[test]
fn the_retired_snapshot_numbers_of_an_old_file_are_ignored() {
    // `snapshots.retention_count` and `snapshots.retention_max` went with ADR 0272: only the user
    // deletes snapshots. A file that still sets them must load, and nothing limits the snapshots.
    let old = "[snapshots]\nretention_count = 7\nretention_max = 30\nwarn_size_mb = 100\n";
    let config = Config::resolve(&[user(old)]).expect("an old file still loads");
    assert_eq!(config.snapshots.warn_size_mb, 100);
    let flag = ConfigLayer::from_overrides([("snapshots.retention_count", "7")]).expect("flag");
    assert!(Config::resolve(&[flag]).is_ok());
}

#[test]
fn the_defaults_of_the_mcp_log_keep_a_week_ten_thousand_calls_and_64_mb() {
    let config = Config::defaults().expect("defaults");
    assert_eq!(
        (
            config.mcp_log.keep_days,
            config.mcp_log.keep_count,
            config.mcp_log.keep_mb
        ),
        (7, 10_000, 64)
    );
}

#[test]
fn a_project_file_cannot_make_the_mcp_log_keep_more_but_the_user_file_can() {
    let text = "[mcp_log]\nkeep_days = 365\nkeep_count = 1000000\nkeep_mb = 4096\n";
    let from_project = Config::resolve(&[project(text)]).expect("the table is dropped");
    assert_eq!(
        from_project.mcp_log,
        Config::defaults().expect("defaults").mcp_log
    );
    let from_user = Config::resolve(&[user(text)]).expect("valid");
    assert_eq!(from_user.mcp_log.keep_days, 365);
    assert_eq!(from_user.mcp_log.keep_count, 1_000_000);
    assert_eq!(from_user.mcp_log.keep_mb, 4096);
}

#[test]
fn the_limits_of_the_mcp_log_refuse_zero_and_a_value_above_the_upper_bound() {
    for text in [
        "[mcp_log]\nkeep_days = 0\n",
        "[mcp_log]\nkeep_days = 366\n",
        "[mcp_log]\nkeep_count = 0\n",
        "[mcp_log]\nkeep_count = 1000001\n",
        "[mcp_log]\nkeep_mb = 0\n",
        "[mcp_log]\nkeep_mb = 4097\n",
    ] {
        let error = Config::resolve(&[user(text)]).expect_err(text);
        assert_eq!(error.code().id(), "CFG-101", "{text}");
    }
}

mod shared_namespace {
    use codeskimr_application::config::{ConfigError, LayerRule, with_layers};
    use codeskimr_application::error::CodedError;
    use codeskimr_codes::{
        Coded, DETAIL_LAYER, DETAIL_NAMESPACE, DETAIL_OTHER_LAYER, ErrorCode, ErrorDetail,
    };

    fn layer(name: &str, namespaces: &[&str]) -> LayerRule {
        LayerRule {
            name: name.to_owned(),
            namespaces: namespaces.iter().map(|one| (*one).to_owned()).collect(),
            may_use: None,
            level: None,
        }
    }

    #[test]
    fn two_layers_with_one_namespace_are_refused_with_the_namespace_and_both_names() {
        let wanted = vec![
            layer("ui", &["Demo.View"]),
            layer("core", &["Other", "Demo::View"]),
        ];
        let error = with_layers("", wanted).expect_err("a shared namespace");
        assert!(matches!(error, ConfigError::SharedNamespace { .. }));
        let coded = CodedError::caused_by(error);
        assert_eq!(coded.code(), ErrorCode::ConfigInvalidValue);
        assert_eq!(
            coded.details(),
            vec![
                ErrorDetail::new(DETAIL_NAMESPACE, "Demo::View"),
                ErrorDetail::new(DETAIL_LAYER, "ui"),
                ErrorDetail::new(DETAIL_OTHER_LAYER, "core"),
            ]
        );
    }

    #[test]
    fn the_names_of_the_details_are_the_ones_of_the_catalogue() {
        let wanted = vec![layer("ui", &["Demo.View"]), layer("core", &["Demo::View"])];
        let error = with_layers("", wanted).expect_err("a shared namespace");
        let names: Vec<&str> = CodedError::caused_by(error)
            .details()
            .iter()
            .map(|detail| detail.name)
            .collect();
        assert_eq!(names, ErrorCode::ConfigInvalidValue.detail_names());
    }

    #[test]
    fn a_plain_failure_carries_no_details() {
        assert_eq!(
            CodedError::new(ErrorCode::ConfigInvalidValue).details(),
            Vec::new()
        );
    }
}

#[test]
fn absolute_folders_are_accepted_as_roots_of_folder_sources() {
    let config = Config::resolve(&[user(
        "[work]\nfolder_roots = [\"/srv/agents\", \"D:\\\\work\\\\agents\"]\n",
    )])
    .expect("valid");
    assert_eq!(config.work.folder_roots.len(), 2);
}
