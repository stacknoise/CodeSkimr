//! The `[indexer]` table of the language packs (ADR 0033): what level 2 runs per language.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use codeskimr_application::ports::{IndexerSpec, PLACEHOLDER_OUTPUT};
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_parsing::LanguagePacks;

    fn languages() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    /// The indexer of the pack `id`.
    fn indexer_of(packs: &LanguagePacks, id: &str) -> IndexerSpec {
        let pack = packs
            .iter()
            .find(|pack| pack.id().to_string() == id)
            .expect("pack");
        pack.indexer().expect("indexer").clone()
    }

    #[test]
    fn the_shipped_packs_name_an_indexer_for_the_languages_that_have_one() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let with: Vec<String> = {
            let mut ids: Vec<String> = packs
                .iter()
                .filter(|pack| pack.indexer().is_some())
                .map(|pack| pack.id().to_string())
                .collect();
            ids.sort();
            ids
        };
        assert_eq!(
            with,
            [
                "abap",
                "c",
                "cpp",
                "csharp",
                "go",
                "java",
                "javascript",
                "kotlin",
                "php",
                "python",
                "rust",
                "tsx",
                "typescript"
            ]
        );
    }

    #[test]
    fn every_indexer_has_what_the_runner_needs() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        for pack in packs.iter() {
            let Some(spec) = pack.indexer() else { continue };
            let id = pack.id();
            assert!(!spec.name.is_empty(), "{id}");
            assert!(!spec.install_hint.is_empty(), "{id}");
            assert!(!spec.indexer.version_args.is_empty(), "{id}");
            assert!(
                spec.args.iter().any(|a| a.contains(PLACEHOLDER_OUTPUT)),
                "{id}"
            );
            // The toolchain of scip-clang is part of its image (ADR 0186).
            let in_image = spec
                .container
                .as_ref()
                .is_some_and(|plan| !plan.compile_db.is_empty());
            assert!(
                in_image || !spec.toolchain.is_empty(),
                "{id}: the toolchain is checked too"
            );
            let all_args = spec.args.join(" ");
            assert!(!all_args.contains("npx"), "{id}: never npx");
        }
    }

    /// `go` would fetch and run the toolchain that a `go.mod` names and load missing modules from
    /// the network (ADR 0207): the pack fixes the environment, and the user's cannot change it.
    #[test]
    fn the_go_indexer_never_fetches_a_toolchain_or_a_module() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let pack = packs.iter().find(|pack| pack.id().as_str() == "go");
        let spec = pack.and_then(|pack| pack.indexer()).expect("an indexer");
        for (name, value) in [
            ("GOTOOLCHAIN", "local"),
            ("GOPROXY", "off"),
            ("GOFLAGS", "-mod=readonly"),
        ] {
            let fixed = spec.env.iter().find(|(key, _)| key == name);
            assert_eq!(
                fixed.map(|(_, value)| value.as_str()),
                Some(value),
                "{name}"
            );
            assert!(!spec.env_allow.iter().any(|key| key == name), "{name}");
        }
    }

    fn pack_with(extra: &str) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "codeskimr-indexer-packs-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let dir = root.join("rust");
        fs::create_dir_all(&dir).expect("temp dir");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/languages/rust");
        for file in ["language.toml", "symbols.scm"] {
            fs::copy(source.join(file), dir.join(file)).expect("copy");
        }
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        fs::write(dir.join("language.toml"), format!("{manifest}\n{extra}")).expect("write");
        root
    }

    const TOOL: &str =
        "[indexer.tool]\nprogram = \"x\"\nversion_args = [\"-v\"]\nmin_version = \"1.0.0\"\n";

    #[test]
    fn a_pack_with_a_bad_indexer_is_invalid() {
        for head in ["args = [\"index\"]", "args = [\"{output}\", \"{nothing}\"]"] {
            let text = format!("[indexer]\nname = \"x\"\ninstall_hint = \"y\"\n{head}\n{TOOL}");
            let root = pack_with(&text);
            let error = LanguagePacks::load(&root).err().expect("invalid");
            assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{head}");
            fs::remove_dir_all(root).ok();
        }
        for tool in [
            "program = \"/usr/bin/x\"\nversion_args = [\"-v\"]\nmin_version = \"1.0.0\"",
            "program = \"x\"\nversion_args = [\"-v\"]\nmin_version = \"latest\"",
        ] {
            let text = format!(
                "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\n[indexer.tool]\n{tool}\n"
            );
            let root = pack_with(&text);
            let error = LanguagePacks::load(&root).err().expect("invalid");
            assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{tool}");
            fs::remove_dir_all(root).ok();
        }
    }

    #[test]
    fn a_home_folder_of_a_pack_must_lie_below_the_home() {
        for folder in ["../.ssh", "/etc", "", ".cargo/../../x"] {
            let text = format!(
                "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\nhome_dirs = {{ X_HOME = \"{folder}\" }}\n{TOOL}"
            );
            let root = pack_with(&text);
            let error = LanguagePacks::load(&root).err().expect("invalid");
            assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{folder:?}");
            fs::remove_dir_all(root).ok();
        }
        let text = format!(
            "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\nhome_dirs = {{ X_HOME = \".nuget/packages\" }}\n{TOOL}"
        );
        let root = pack_with(&text);
        assert!(LanguagePacks::load(&root).is_ok());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_scratch_file_of_a_pack_is_one_file_name() {
        for name in ["", "..", ".", "../x", "/etc/x", "a/b", "a\\\\b", "C:x"] {
            let text = format!(
                "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\nscratch_files = [\"{name}\"]\n{TOOL}"
            );
            let root = pack_with(&text);
            let error = LanguagePacks::load(&root).err().expect("invalid");
            assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{name:?}");
            fs::remove_dir_all(root).ok();
        }
        let text = format!(
            "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\nscratch_files = [\"tsconfig.json\"]\n{TOOL}"
        );
        let root = pack_with(&text);
        assert!(LanguagePacks::load(&root).is_ok());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn the_rust_pack_names_the_kinds_level_two_may_create() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let pack = packs
            .iter()
            .find(|p| p.id().to_string() == "rust")
            .expect("rust pack");
        let spec = pack.indexer().expect("indexer");
        let mut names: Vec<&str> = spec.symbol_kinds.iter().map(|(n, _)| n.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["Enum", "EnumMember", "Struct", "Trait", "TypeAlias"]
        );
        assert_eq!(spec.separator, "::");
        assert_eq!(spec.library_root, "lib.rs");
    }

    #[test]
    fn the_csharp_pack_names_the_folders_its_build_tool_writes_into() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let writes = |id: &str| indexer_of(&packs, id).writes_folders;
        assert_eq!(writes("csharp"), ["obj", "bin"]);
        assert_eq!(writes("rust"), Vec::<String>::new());
    }

    #[test]
    fn the_indexer_knows_whether_its_pack_names_symbols_after_the_file() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        assert!(indexer_of(&packs, "typescript").names_after_file);
        assert!(!indexer_of(&packs, "csharp").names_after_file);
    }

    /// Loading a pack with this manifest text fails with `LanguagePackInvalid`.
    fn assert_pack_invalid(text: &str) {
        let root = pack_with(text);
        let error = LanguagePacks::load(&root).err().expect("invalid");
        assert_eq!(error.code(), ErrorCode::LanguagePackInvalid);
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_unknown_kind_to_create_makes_the_pack_invalid() {
        let text = format!(
            "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\n[indexer.symbol_kinds]\nStruct = \"nonsense\"\n{TOOL}"
        );
        assert_pack_invalid(&text);
    }

    #[test]
    fn the_abap_indexer_runs_an_embedded_script_with_a_package_and_a_restricted_node() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let pack = packs
            .iter()
            .find(|pack| pack.id().to_string() == "abap")
            .expect("abap");
        let spec = pack.indexer().expect("an indexer");
        assert_eq!(spec.indexer.program, "node");
        assert_eq!(spec.script, "abaplint-scip");
        let package = spec
            .toolchain
            .iter()
            .find(|tool| tool.npm_package == "@abaplint/core")
            .expect("the package is a tool of the toolchain");
        assert_eq!(package.program, "abaplint");
        // The permission model is on, and the only place Node may write is the index file.
        assert_eq!(spec.args.first().map(String::as_str), Some("--permission"));
        let writes: Vec<&String> = spec
            .args
            .iter()
            .filter(|arg| arg.starts_with("--allow-fs-write="))
            .collect();
        assert_eq!(writes, ["--allow-fs-write={output}"]);
    }

    #[test]
    fn the_rust_indexer_has_one_further_run_for_the_other_system() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let pack = packs
            .iter()
            .find(|pack| pack.id().to_string() == "rust")
            .expect("rust");
        let runs = pack.second_runs();
        assert_eq!(runs.len(), 1);
        let expected = if std::env::consts::OS == "windows" {
            "rust-target-linux"
        } else {
            "rust-target-windows"
        };
        assert_eq!(runs[0].script, expected);
        assert!(runs[0].args.iter().any(|arg| arg == "{script}"));
        // It is the same indexer: same program and name, only the arguments and the script differ.
        let first = pack.indexer().expect("an indexer");
        assert_eq!(
            (&runs[0].name, &runs[0].indexer),
            (&first.name, &first.indexer)
        );
    }

    #[test]
    fn the_ecmascript_packs_have_a_run_for_the_files_that_no_other_run_covered() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        for name in ["typescript", "tsx", "javascript"] {
            let pack = packs
                .iter()
                .find(|pack| pack.id().to_string() == name)
                .expect("a pack");
            let runs = pack.second_runs();
            assert_eq!(runs.len(), 1, "{name}");
            assert!(runs[0].rest_run, "{name}");
            assert!(runs[0].config.contains("{files_json}"), "{name}");
            assert!(runs[0].args.iter().any(|arg| arg == "{config}"), "{name}");
            assert!(!pack.indexer().expect("an indexer").rest_run, "{name}");
        }
    }

    #[test]
    fn the_scripts_of_node_are_a_family_of_their_own_and_other_files_keep_the_family_of_the_pack() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        let family = |name: &str, path: &str| {
            let id = packs
                .iter()
                .find(|pack| pack.id().to_string() == name)
                .expect("a pack")
                .id()
                .clone();
            packs.get(&id).expect("loads").file_family(path).to_owned()
        };
        assert_eq!(family("javascript", "tools/run.mjs"), "node");
        assert_eq!(family("javascript", "tools/run.cjs"), "node");
        assert_eq!(family("javascript", "web/app.js"), "ecmascript");
        assert_eq!(family("javascript", "makefile"), "ecmascript");
        assert_eq!(family("typescript", "web/app.ts"), "ecmascript");
    }

    #[test]
    fn a_further_run_without_an_output_makes_the_pack_invalid() {
        let text = format!(
            "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\n\
             [[indexer.second_run]]\nargs = [\"index\"]\nscript = \"s\"\nskip_on = []\n{TOOL}"
        );
        assert_pack_invalid(&text);
    }

    #[test]
    fn a_further_run_is_left_out_on_the_systems_it_names() {
        let text = format!(
            "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{{output}}\"]\n\
             [[indexer.second_run]]\nargs = [\"{{output}}\"]\nscript = \"s\"\nskip_on = [\"{}\"]\n{TOOL}",
            std::env::consts::OS
        );
        let root = pack_with(&text);
        let packs = LanguagePacks::load(&root).expect("packs load");
        let pack = packs.iter().next().expect("a pack");
        assert_eq!(pack.second_runs().len(), 0);
        fs::remove_dir_all(root).ok();
    }

    const DIGEST: &str =
        "img@sha256:0000000000000000000000000000000000000000000000000000000000000000";

    #[test]
    fn only_the_abap_and_clang_packs_switch_the_network_off() {
        let packs = LanguagePacks::load(&languages()).expect("packs load");
        for pack in packs.iter().filter(|pack| pack.indexer().is_some()) {
            let id = pack.id().to_string();
            let off = pack.indexer().expect("indexer").network_off;
            assert_eq!(off, ["abap", "c", "cpp"].contains(&id.as_str()), "{id}");
        }
    }

    #[test]
    fn the_network_key_takes_off_and_refuses_everything_else_and_off_with_hosts() {
        let head = "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{output}\"]\n";
        let container = format!("[indexer.container]\nimage = \"{DIGEST}\"\n");
        let hosts = format!("{container}allowed_hosts = [\"example.org\"]\n");
        let cases = [
            (format!("{head}network = \"off\"\n{TOOL}"), true),
            (format!("{head}network = \"off\"\n{TOOL}{container}"), true),
            (format!("{head}network = \"on\"\n{TOOL}"), false),
            (format!("{head}network = \"off\"\n{TOOL}{hosts}"), false),
        ];
        for (text, valid) in cases {
            let root = pack_with(&text);
            assert_eq!(LanguagePacks::load(&root).is_ok(), valid, "{text}");
            fs::remove_dir_all(root).ok();
        }
    }

    #[test]
    fn the_database_of_a_container_is_a_plain_file_name() {
        let head = "[indexer]\nname = \"x\"\ninstall_hint = \"y\"\nargs = [\"{output}\"]\n";
        let container = format!("[indexer.container]\nimage = \"{DIGEST}\"\n");
        let cases = [
            ("compile_db = \"compile_commands.json\"\n", true),
            ("", true),
            ("compile_db = \"build/compile_commands.json\"\n", false),
            ("compile_db = \"..\\\\x\"\n", false),
        ];
        for (line, valid) in cases {
            let text = format!("{head}{TOOL}{container}{line}");
            let root = pack_with(&text);
            assert_eq!(LanguagePacks::load(&root).is_ok(), valid, "{text}");
            fs::remove_dir_all(root).ok();
        }
    }
}
