//! The permission model of Node.js as the ABAP pack asks for it (ADR 0180), against a real Node.
//!
//! The tests use the arguments of `languages/abap/language.toml` as they are, so a change of the
//! pack that loosens the grants shows here. Without Node.js 22.13 or newer they are skipped, unless
//! `CODESKIMR_REAL_ABAPLINT` names the folder of the global packages (the CI sets it): then a
//! missing Node.js fails the test. With that variable the real script runs with the pinned abaplint.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PROBE: &str = r#"
    const fs = require("fs");
    const outcome = (name, action) => {
      try { action(); console.log(name + "=ok"); } catch (error) { console.log(name + "=" + (error.code || "failed")); }
    };
    const [secret, elsewhere, inside, index] = process.argv.slice(2);
    outcome("read_outside", () => fs.readFileSync(secret));
    outcome("write_outside", () => fs.writeFileSync(elsewhere, "x"));
    outcome("read_inside", () => fs.readFileSync(inside));
    outcome("write_index", () => fs.writeFileSync(index, "x", { flag: "wx" }));
    outcome("spawn", () => { if (require("child_process").spawnSync("true").error) throw new Error("no"); });
    outcome("worker", () => new (require("worker_threads").Worker)("1", { eval: true }));
    outcome("package", () => require("fakepkg"));
    "#;

    fn node_version() -> Option<(u32, u32)> {
        let out = Command::new("node").arg("--version").output().ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let mut parts = text.trim().trim_start_matches('v').split('.');
        Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
    }

    /// Whether the tests can run; fails if the CI asked for them and there is no Node.js.
    fn node_available() -> bool {
        let required = std::env::var_os("CODESKIMR_REAL_ABAPLINT").is_some();
        let ok = node_version().is_some_and(|version| version >= (22, 13));
        assert!(ok || !required, "Node.js 22.13 or newer is required here");
        ok
    }

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    /// The `args` of the `[indexer]` table of the ABAP pack.
    fn pack_args() -> Vec<String> {
        let text = fs::read_to_string(repo().join("languages/abap/language.toml")).unwrap();
        let line = text
            .lines()
            .find(|line| line.starts_with("args = ["))
            .unwrap();
        line.split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect()
    }

    struct Layout {
        _dir: tempfile::TempDir,
        project: PathBuf,
        run: PathBuf,
        package: PathBuf,
        root: PathBuf,
    }

    fn layout() -> Layout {
        let dir = tempfile::tempdir().unwrap();
        // Node resolves to the plain form on Windows, so the grants must name that one.
        let base = PathBuf::from(
            fs::canonicalize(dir.path())
                .unwrap()
                .to_str()
                .unwrap()
                .trim_start_matches(r"\\?\"),
        );
        let project = base.join("project");
        let run = base.join("run");
        let root = base.join("global");
        let package = root.join("fakepkg");
        for folder in [&project, &run, &package, &base.join("other")] {
            fs::create_dir_all(folder).unwrap();
        }
        fs::write(
            package.join("package.json"),
            r#"{"name":"fakepkg","main":"i.js"}"#,
        )
        .unwrap();
        fs::write(package.join("i.js"), "module.exports = 1;").unwrap();
        fs::write(project.join("a.abap"), "x").unwrap();
        fs::write(base.join("other/secret"), "s").unwrap();
        Layout {
            _dir: dir,
            project,
            run,
            package,
            root,
        }
    }

    fn substituted(layout: &Layout, script: &Path, files: &Path, index: &Path) -> Vec<String> {
        let sep = std::path::MAIN_SEPARATOR.to_string();
        pack_args()
            .iter()
            .map(|arg| {
                arg.replace("{project}", layout.project.to_str().unwrap())
                    .replace("{script}", script.to_str().unwrap())
                    .replace("{files}", files.to_str().unwrap())
                    .replace("{package}", layout.package.to_str().unwrap())
                    .replace("{output}", index.to_str().unwrap())
                    .replace("{sep}", &sep)
            })
            .collect()
    }

    /// What the probe printed when it ran with the grants of the pack.
    fn probe_output(layout: &Layout) -> String {
        let script = layout.run.join("probe.cjs");
        let files = layout.run.join("files.txt");
        let index = layout.run.join("index.scip");
        fs::write(&script, PROBE).unwrap();
        fs::write(&files, "a.abap\n").unwrap();
        let mut args = substituted(layout, &script, &files, &index);
        // The probe takes the paths it tries as its own arguments after the script.
        args.truncate(
            args.iter()
                .position(|arg| arg == script.to_str().unwrap())
                .unwrap()
                + 1,
        );
        let other = layout.run.parent().unwrap().join("other");
        let output = Command::new("node")
            .args(&args)
            .args([
                other.join("secret").to_str().unwrap(),
                other.join("written").to_str().unwrap(),
                layout.project.join("a.abap").to_str().unwrap(),
                index.to_str().unwrap(),
            ])
            .env("NODE_PATH", &layout.root)
            .current_dir(&layout.project)
            .output()
            .unwrap();
        // The error stream is part of what is shown when a line is missing.
        let said = String::from_utf8_lossy(&output.stdout).into_owned();
        said + &String::from_utf8_lossy(&output.stderr)
    }

    #[test]
    fn node_may_only_read_what_the_pack_grants_and_write_the_index() {
        if !node_available() {
            return;
        }
        let layout = layout();
        let said = probe_output(&layout);
        let other = layout.run.parent().unwrap().join("other");
        for (name, expected) in [
            ("read_outside", "ERR_ACCESS_DENIED"),
            ("write_outside", "ERR_ACCESS_DENIED"),
            ("spawn", "ERR_ACCESS_DENIED"),
            ("worker", "ERR_ACCESS_DENIED"),
            ("read_inside", "ok"),
            ("write_index", "ok"),
            ("package", "ok"),
        ] {
            assert!(
                said.contains(&format!("{name}={expected}\n")),
                "{name}: {said}"
            );
        }
        assert!(!other.join("written").exists());
    }

    /// The real script with the pinned abaplint gives the index that is checked in.
    #[test]
    fn the_real_script_with_the_pinned_abaplint_gives_the_expected_index() {
        let Some(root) = std::env::var_os("CODESKIMR_REAL_ABAPLINT") else {
            return;
        };
        assert!(node_available());
        let tool = repo().join("tools/abaplint-scip");
        let layout = layout();
        let index = layout.run.join("index.scip");
        let script = tool.join("abaplint-scip.cjs");
        let files = tool.join("tests/files.txt");
        let fixture = tool.join("tests/fixture");
        let mut args = substituted(&layout, &script, &files, &index);
        // Project and package are the real ones of this run.
        for arg in &mut args {
            *arg = arg.replace(layout.project.to_str().unwrap(), fixture.to_str().unwrap());
        }
        let package = Path::new(&root).join("@abaplint/core");
        for arg in &mut args {
            *arg = arg.replace(layout.package.to_str().unwrap(), package.to_str().unwrap());
        }
        let output = Command::new("node")
            .args(&args)
            .env("NODE_PATH", &root)
            .current_dir(&fixture)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read(&index).unwrap(),
            fs::read(tool.join("tests/expected.scip")).unwrap()
        );
    }
}
