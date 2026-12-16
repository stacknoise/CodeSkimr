//! `codeskimr check` end to end, through the real binary.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::{Command, Output};

    use serde_json::Value;
    use tempfile::TempDir;

    /// Two methods with the same body, one of them in a file of its own.
    const FIRST: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Total(int[] values)\n    {\n        var sum = 0;\n        foreach (var value in values)\n        {\n            if (value > 0) { sum += value * value; } else { sum -= value; }\n        }\n        return sum;\n    }\n}\n";
    const SECOND: &str = "namespace Demo;\n\npublic class Ledger\n{\n    public int Balance(int[] amounts)\n    {\n        var sum = 0;\n        foreach (var value in amounts)\n        {\n            if (value > 0) { sum += value * value; } else { sum -= value; }\n        }\n        return sum;\n    }\n}\n";
    const OTHER: &str = "namespace Demo;\n\npublic class Greeter\n{\n    public string Hello(string name) { return name; }\n}\n";

    /// Two functions of one Python file: one with two literals, one with a single one.
    const PYTHON: &str =
        "def pair():\n    return 42 + 7\n\n\ndef single():\n    return \"x\" + str(0)\n";

    /// A Java class with two methods: one with two literals, one with a single one.
    const JAVA: &str = "package demo;\n\npublic class Limits {\n    public int pair() {\n        return 42 + 7;\n    }\n\n    public String single() {\n        return \"x\" + 0;\n    }\n}\n";

    /// A Rust file with one function with two literals and a test module with literals.
    const RUST: &str = "pub fn pair() -> u32 {\n    42 + 7\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn checks() {\n        assert_eq!(super::pair(), 49);\n    }\n}\n";

    /// A Kotlin function with six parameters and deep nesting, and two literals.
    const KOTLIN: &str = "package demo\n\nfun lines(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int): Int {\n    var n = 42\n    if (a > 0) {\n        for (i in 0 until b) {\n            if (c > i) {\n                while (d > n) {\n                    if (e > f && f > 7) {\n                        n++\n                    }\n                }\n            }\n        }\n    }\n    return n\n}\n";

    struct Project {
        root: TempDir,
    }

    impl Project {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let src = root.path().join("project/src");
            fs::create_dir_all(&src).unwrap();
            fs::write(src.join("Calculator.cs"), FIRST).unwrap();
            fs::write(src.join("Ledger.cs"), SECOND).unwrap();
            fs::write(src.join("Greeter.cs"), OTHER).unwrap();
            fs::write(root.path().join("empty-config.toml"), "").unwrap();
            Self { root }
        }

        fn check(&self, args: &[&str]) -> Output {
            self.check_in("en", args)
        }

        fn check_in(&self, language: &str, args: &[&str]) -> Output {
            let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages");
            Command::new(env!("CARGO_BIN_EXE_codeskimr"))
                .current_dir(self.root.path().join("project"))
                .env("CODESKIMR_LANG", language)
                .env("CODESKIMR_DATA_DIR", self.root.path().join("data"))
                .env("CODESKIMR_LANGUAGES_DIR", languages)
                .env(
                    "CODESKIMR_CONFIG",
                    self.root.path().join("empty-config.toml"),
                )
                .arg("check")
                .args(args)
                .output()
                .unwrap()
        }
    }

    fn report(output: &Output) -> Value {
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "no JSON: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        })
    }

    #[test]
    fn a_copied_method_is_reported_and_the_exit_code_says_so() {
        let project = Project::new();
        let output = project.check(&["--json"]);
        assert_eq!(output.status.code(), Some(1));
        let json = report(&output);
        assert_eq!(json["files_checked"], 3);
        let findings = json["findings"].as_array().unwrap();
        assert_eq!(findings.len(), 1, "{json}");
        assert_eq!(findings[0]["code"], "CHK-102");
        assert_eq!(findings[0]["path"], "src/Ledger.cs");
        assert_eq!(findings[0]["duplicate_of"]["path"], "src/Calculator.cs");
        assert!(findings[0]["line"].as_u64().unwrap() >= 1);
    }

    /// The project file that sets the severity of the copy rule (`CHK-102`).
    fn severity_file(project: &Project, key: &str) {
        let file = project.root.path().join("project/.codeskimr.toml");
        fs::write(file, format!("[conventions]\n{key} = [\"CHK-102\"]\n")).unwrap();
    }

    #[test]
    fn a_warning_does_not_fail_the_check_unless_it_is_strict() {
        let project = Project::new();
        severity_file(&project, "warning_rules");
        let plain = project.check(&["--json"]);
        assert_eq!(plain.status.code(), Some(0));
        assert_eq!(report(&plain)["findings"][0]["severity"], "warning");
        assert_eq!(project.check(&["--strict"]).status.code(), Some(1));
        let text = String::from_utf8_lossy(&project.check(&[]).stdout).into_owned();
        assert!(text.contains("src/Ledger.cs:5: warning CHK-102"), "{text}");
        let german = project.check_in("de", &[]);
        let german = String::from_utf8_lossy(&german.stdout).into_owned();
        assert!(german.contains("Warnung CHK-102"), "{german}");
    }

    #[test]
    fn a_note_never_fails_the_check_and_an_error_beside_it_still_does() {
        let project = Project::new();
        severity_file(&project, "info_rules");
        assert_eq!(project.check(&["--strict"]).status.code(), Some(0));
        let text = String::from_utf8_lossy(&project.check(&[]).stdout).into_owned();
        assert!(text.contains("note CHK-102"), "{text}");
        let json = report(&project.check(&["--json", "--set", "conventions.max_function_lines=3"]));
        let copy = json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|finding| finding["code"] == "CHK-102")
            .unwrap();
        assert_eq!(copy["severity"], "info");
        let mut errors = json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|finding| finding["code"] == "CHK-104");
        assert!(errors.clone().count() > 0 && errors.all(|f| f["severity"] == "error"));
        let output = project.check(&["--set", "conventions.max_function_lines=3"]);
        assert_eq!(output.status.code(), Some(1));
    }

    #[test]
    fn the_baseline_hides_known_findings_and_is_written_by_update_baseline() {
        let project = Project::new();
        let written = project.check(&["--update-baseline"]);
        assert!(written.status.success(), "{written:?}");
        let file = project
            .root
            .path()
            .join("project/.codeskimr-conventions-baseline.toml");
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("rule = \"CHK-102\""), "{text}");
        assert!(text.contains("path = \"src/Ledger.cs\""), "{text}");
        let json = report(&project.check(&["--json"]));
        assert_eq!(json["findings"], serde_json::json!([]));
        assert_eq!(json["known"], 1);
        assert!(json.get("known_findings").is_none());
        let shown = report(&project.check(&["--json", "--include-known"]));
        assert_eq!(shown["known_findings"][0]["path"], "src/Ledger.cs");
        fs::write(&file, "[[known]\n").unwrap();
        let broken = project.check(&["--json"]);
        assert!(!broken.status.success());
        assert!(String::from_utf8_lossy(&broken.stderr).contains("CFG-102"));
    }

    #[test]
    fn the_held_state_of_the_rules_is_left_alone() {
        let project = Project::new();
        let held = "held_on = \"2026-11-30\"\n\n[[entries]]\nrule = \"forbid\"\nfrom = \"a\"\nto = \"b\"\n";
        let rules = project.root.path().join("project/.codeskimr-baseline.toml");
        fs::write(&rules, held).unwrap();
        let written = project.check(&["--update-baseline"]);
        assert!(written.status.success(), "{written:?}");
        assert_eq!(fs::read_to_string(&rules).unwrap(), held);
        let json = report(&project.check(&["--json"]));
        assert_eq!(json["known"], 1);
    }

    #[test]
    fn the_baseline_cannot_be_updated_for_some_paths_only() {
        let project = Project::new();
        let refused = project.check(&["--update-baseline", "src/Ledger.cs"]);
        assert!(!refused.status.success());
        assert!(
            !project
                .root
                .path()
                .join("project/.codeskimr-conventions-baseline.toml")
                .exists()
        );
    }

    #[test]
    fn a_path_selects_files_and_a_clean_selection_exits_with_zero() {
        let project = Project::new();
        let output = project.check(&["--json", "src/Ledger.cs", "src/Greeter.cs"]);
        assert!(output.status.success());
        let json = report(&output);
        assert_eq!(json["files_checked"], 2);
        assert_eq!(json["findings"], serde_json::json!([]));
        assert_eq!(json["not_checked"], serde_json::json!(["CHK-103"]));
    }

    #[test]
    fn the_length_limit_comes_from_the_configuration() {
        let project = Project::new();
        let output = project.check(&["--json", "--set", "conventions.max_function_lines=3"]);
        let json = report(&output);
        let long: Vec<&Value> = json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|finding| finding["code"] == "CHK-104")
            .collect();
        assert_eq!(long.len(), 2, "{json}");
        assert_eq!(long[0]["limit"], 3);
    }

    #[test]
    fn the_text_report_follows_the_language() {
        let project = Project::new();
        let english = String::from_utf8_lossy(&project.check(&[]).stdout).into_owned();
        assert!(english.contains("src/Ledger.cs:5: CHK-102"), "{english}");
        assert!(english.contains("3 files checked, 1 finding."), "{english}");
        let german = String::from_utf8_lossy(&project.check_in("de", &[]).stdout).into_owned();
        assert!(german.contains("3 Dateien geprüft, 1 Fund."), "{german}");
        assert!(german.contains("kopiert"), "{german}");
    }

    /// The symbol and the number of literals of every `CHK-101` finding of a JSON report.
    fn literal_counts(json: &Value) -> Vec<(&str, u64)> {
        json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|finding| finding["code"] == "CHK-101")
            .map(|finding| {
                (
                    finding["symbol"].as_str().unwrap(),
                    finding["literals"].as_u64().unwrap(),
                )
            })
            .collect()
    }

    fn python_project() -> Project {
        let project = Project::new();
        fs::write(project.root.path().join("project/src/limits.py"), PYTHON).unwrap();
        project
    }

    #[test]
    fn literals_in_a_python_function_are_counted_in_the_json() {
        let json = report(&python_project().check(&["--json", "src/limits.py"]));
        let counts = literal_counts(&json);
        assert_eq!(counts, [("src.limits.pair", 2), ("src.limits.single", 1)]);
        assert!(
            !json["not_checked"]
                .as_array()
                .unwrap()
                .contains(&Value::from("CHK-101"))
        );
    }

    #[test]
    fn literals_in_a_java_method_are_counted_in_the_json() {
        let project = Project::new();
        fs::write(project.root.path().join("project/src/Limits.java"), JAVA).unwrap();
        let json = report(&project.check(&["--json", "src/Limits.java"]));
        let counts = literal_counts(&json);
        assert_eq!(counts, [("demo.Limits.pair", 2), ("demo.Limits.single", 1)]);
    }

    #[test]
    fn literals_in_a_rust_function_count_and_its_test_module_does_not() {
        let project = Project::new();
        fs::write(project.root.path().join("project/src/lib.rs"), RUST).unwrap();
        fs::write(project.root.path().join("project/build.rs"), RUST).unwrap();
        let json = report(&project.check(&["--json", "src/lib.rs", "build.rs"]));
        assert_eq!(literal_counts(&json), [("pair", 2)]);
    }

    #[test]
    fn a_kotlin_function_is_measured_for_complexity_parameters_and_literals() {
        let project = Project::new();
        fs::write(project.root.path().join("project/src/Lines.kt"), KOTLIN).unwrap();
        let json = report(&project.check(&["--json", "src/Lines.kt"]));
        let codes: Vec<&str> = json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|finding| finding["code"].as_str().unwrap())
            .collect();
        assert_eq!(codes, ["CHK-101", "CHK-105", "CHK-106"]);
        assert_eq!(json["not_checked"], serde_json::json!(["CHK-103"]));
    }

    #[test]
    fn literals_are_worded_in_both_languages() {
        let project = python_project();
        let text = |language: &str| {
            let output = project.check_in(language, &["src/limits.py"]);
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let english = text("en");
        assert!(
            english.contains("src.limits.pair contains 2 literals"),
            "{english}"
        );
        assert!(
            english.contains("src.limits.single contains one literal"),
            "{english}"
        );
        let german = text("de");
        assert!(
            german.contains("src.limits.pair enthält 2 Literale"),
            "{german}"
        );
        assert!(
            german.contains("src.limits.single enthält ein Literal"),
            "{german}"
        );
    }

    #[test]
    fn a_path_that_matches_no_file_fails_the_check() {
        let project = Project::new();
        let output = project.check(&["--json", "src/typo"]);
        assert_eq!(output.status.code(), Some(1));
        let json = report(&output);
        assert_eq!(json["files_checked"], 0);
        assert_eq!(json["unmatched"][0], "src/typo");
    }
}
