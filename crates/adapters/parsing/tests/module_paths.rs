//! Imports that name the file they come from (ADR 0146): relative paths and the aliases of a
//! `tsconfig.json`, on small invented projects.

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::common::repository_analyzer;
    use super::resolving::resolve_files;
    use codeskimr_domain::{Confidence, ReferenceKind};

    use codeskimr_application::ports::FileAnalyzer;
    use codeskimr_parsing::LanguagePacks;

    fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().expect("folder")).expect("folders");
        fs::write(path, text).expect("file");
    }

    /// The qualified names that the imports of `file` name, ordered.
    fn imported(root: &Path, file: &str, language: &str) -> Vec<String> {
        let (facts, _) = resolve_files(&root.to_string_lossy(), language, &[file]);
        let mut names: Vec<String> = facts
            .iter()
            .flat_map(|facts| facts.pending.iter())
            .filter(|pending| pending.kind == ReferenceKind::Import)
            .map(|pending| pending.target.to_string())
            .collect();
        names.sort();
        names
    }

    /// The qualified names that the resolved references of the given kinds point at, with how
    /// sure they are, for the `files` of one project.
    fn resolved_uses(
        root: &Path,
        language: &str,
        files: &[&str],
        kinds: &[ReferenceKind],
    ) -> Vec<(String, Confidence)> {
        let (facts, found) = resolve_files(&root.to_string_lossy(), language, files);
        let symbols: Vec<_> = facts
            .iter()
            .flat_map(|facts| facts.symbols.iter())
            .collect();
        let name_of = |id| {
            symbols
                .iter()
                .find(|symbol| symbol.id == id)
                .map(|symbol| symbol.qualified_name.to_string())
                .unwrap_or_default()
        };
        found
            .iter()
            .filter(|found| kinds.contains(&found.kind))
            .map(|found| (name_of(found.to), found.confidence))
            .collect()
    }

    /// Two files that declare `settings` and a third that imports one of them.
    fn write_decoys(root: &Path) {
        write(root, "tsconfig.json", CONFIG);
        write(
            root,
            "src/config/settings.ts",
            "export function settings() { return 1; }",
        );
        write(
            root,
            "src/other/settings.ts",
            "export function settings() { return 2; }",
        );
        write(
            root,
            "src/main.ts",
            "import { settings } from \"@/config/settings\";\nexport function run() { return settings(); }\n",
        );
    }

    const CONFIG: &str = r#"{
        // comments and trailing commas are allowed in a tsconfig
        "compilerOptions": {
            "baseUrl": ".",
            "paths": { "@/*": ["src/*"], "~util": ["src/lib/index.ts"], },
        },
    }"#;

    #[test]
    fn an_alias_and_a_relative_path_name_the_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "tsconfig.json", CONFIG);
        write(root, "src/config/settings.ts", "export const settings = 1;");
        write(root, "src/lib/index.ts", "export const helper = 1;");
        write(root, "src/pages/home.ts", "export const home = 1;");
        write(
            root,
            "src/pages/main.ts",
            "import { settings } from \"@/config/settings\";\nimport { helper } from \"~util\";\nimport { home } from \"./home\";\n",
        );
        assert_eq!(
            imported(root, "src/pages/main.ts", "typescript"),
            ["src.config.settings", "src.lib.index", "src.pages.home"]
        );
    }

    #[test]
    fn what_names_no_file_of_the_project_stays_a_plain_name() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "tsconfig.json", CONFIG);
        write(
            root,
            "src/main.ts",
            "import { render } from \"react\";\nimport { gone } from \"@/missing\";\nimport { out } from \"../../outside\";\n",
        );
        assert_eq!(
            imported(root, "src/main.ts", "typescript"),
            ["gone", "out", "render"]
        );
    }

    #[test]
    fn the_configuration_it_extends_gives_the_aliases() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(
            root,
            "base.json",
            r##"{ "compilerOptions": { "baseUrl": ".", "paths": { "#/*": ["src/*"] } } }"##,
        );
        write(root, "app/tsconfig.json", r#"{ "extends": "../base" }"#);
        write(root, "src/shared.ts", "export const shared = 1;");
        write(
            root,
            "app/main.ts",
            "import { shared } from \"#/shared\";\n",
        );
        assert_eq!(imported(root, "app/main.ts", "typescript"), ["src.shared"]);
    }

    #[test]
    fn a_javascript_extension_in_the_import_finds_the_typescript_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/util.ts", "export const util = 1;");
        write(root, "src/main.ts", "import { util } from \"./util.js\";\n");
        assert_eq!(imported(root, "src/main.ts", "typescript"), ["src.util"]);
    }

    #[test]
    fn a_name_that_two_files_declare_is_certain_through_the_file_it_is_imported_from() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write_decoys(root);
        let uses = resolved_uses(
            root,
            "typescript",
            &[
                "src/config/settings.ts",
                "src/other/settings.ts",
                "src/main.ts",
            ],
            &[ReferenceKind::Import, ReferenceKind::Call],
        );
        assert_eq!(
            uses,
            [
                ("src.config.settings".to_owned(), Confidence::Certain),
                (
                    "src.config.settings.settings".to_owned(),
                    Confidence::Certain
                ),
            ]
        );
    }

    /// Two modules that declare `load` and a third that imports one of them (ADR 0202).
    fn write_python_decoys(root: &Path) {
        write(root, "src/app/__init__.py", "");
        write(root, "src/app/a.py", "def load():\n    return 1\n");
        write(root, "src/app/b.py", "def load():\n    return 2\n");
        write(
            root,
            "src/app/main.py",
            "from .a import load\nfrom os import path\n\n\ndef run():\n    return load()\n",
        );
    }

    #[test]
    fn a_python_import_names_the_file_and_makes_the_name_certain() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write_python_decoys(root);
        let uses = resolved_uses(
            root,
            "python",
            &["src/app/a.py", "src/app/b.py", "src/app/main.py"],
            &[ReferenceKind::Import, ReferenceKind::Call],
        );
        assert_eq!(
            uses,
            [
                ("src.app.a".to_owned(), Confidence::Certain),
                ("src.app.a.load".to_owned(), Confidence::Certain),
            ]
        );
        assert!(imported(root, "src/app/main.py", "python").contains(&"path".to_owned()));
    }

    #[test]
    fn a_default_and_a_namespace_import_name_the_file_too() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "tsconfig.json", CONFIG);
        write(root, "src/config/settings.ts", "export default 1;");
        write(root, "src/lib/index.ts", "export const helper = 1;");
        write(
            root,
            "src/main.ts",
            "import settings from \"@/config/settings\";\nimport * as lib from \"~util\";\nimport react from \"react\";\n",
        );
        assert_eq!(
            imported(root, "src/main.ts", "typescript"),
            ["react", "src.config.settings", "src.lib.index"]
        );
    }

    #[test]
    fn the_three_import_forms_name_the_file_in_javascript_too() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/a.js", "export default 1;");
        write(root, "src/b.js", "export const b = 1;");
        write(
            root,
            "src/main.js",
            "import a from \"./a\";\nimport * as all from \"./b.js\";\nimport { b } from \"./b\";\n",
        );
        assert_eq!(
            imported(root, "src/main.js", "javascript"),
            ["src.a", "src.b", "src.b"]
        );
    }

    /// The fingerprint of the configuration files of the project `root`.
    fn config_state(root: &Path) -> String {
        repository_analyzer().module_config_state(root)
    }

    #[test]
    fn the_state_of_the_configuration_files_changes_with_them_and_with_nothing_else() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        assert_eq!(config_state(root), "", "no configuration, no state");
        write(
            root,
            "base.json",
            r#"{ "compilerOptions": { "baseUrl": "." } }"#,
        );
        write(root, "app/tsconfig.json", r#"{ "extends": "../base" }"#);
        write(root, "node_modules/pkg/tsconfig.json", "{}");
        let first = config_state(root);
        assert_ne!(first, "");
        write(root, "app/main.ts", "export const x = 1;");
        assert_eq!(
            config_state(root),
            first,
            "a source file is not a configuration"
        );
        write(
            root,
            "base.json",
            r#"{ "compilerOptions": { "baseUrl": "src" } }"#,
        );
        let second = config_state(root);
        assert_ne!(second, first, "a file that is extended counts");
        write(root, "node_modules/pkg/tsconfig.json", r#"{ "x": 1 }"#);
        assert_eq!(
            config_state(root),
            second,
            "a package folder is not entered"
        );
        write(root, "app/tsconfig.json", "{ broken");
        assert_ne!(
            config_state(root),
            second,
            "an unreadable file still counts"
        );
    }

    #[test]
    fn a_configuration_that_cannot_be_read_is_named_as_a_problem() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        let problems = |root: &Path| {
            repository_analyzer()
                .module_config_problems(root)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        write(root, "good/tsconfig.json", "{ \"compilerOptions\": {} }");
        assert!(problems(root).is_empty(), "a valid file is no problem");
        write(root, "broken/tsconfig.json", "{ not json");
        write(root, "app/tsconfig.json", "{ \"extends\": \"../missing\" }");
        assert_eq!(problems(root), ["broken/tsconfig.json"]);
    }

    #[test]
    fn a_broken_configuration_in_an_excluded_folder_is_not_named_as_a_problem() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "app/tsconfig.json", "{ not json");
        write(root, "generated/tsconfig.json", "{ not json");
        let excluded = vec!["generated".to_owned()];
        let found = repository_analyzer()
            .with_excluded_folders(&excluded)
            .module_config_problems(root);
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found, ["app/tsconfig.json"]);
    }

    #[test]
    fn an_excluded_folder_is_not_searched_for_configuration_files() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "app/tsconfig.json", "{}");
        write(root, "generated/tsconfig.json", "{}");
        let excluded = vec!["generated".to_owned()];
        let analyzer = repository_analyzer().with_excluded_folders(&excluded);
        let before = analyzer.module_config_state(root);
        assert_ne!(before, "");
        write(root, "generated/tsconfig.json", r#"{ "x": 1 }"#);
        assert_eq!(
            analyzer.module_config_state(root),
            before,
            "a file in an excluded folder does not count"
        );
        assert_ne!(
            repository_analyzer().module_config_state(root),
            repository_analyzer()
                .with_excluded_folders(&excluded)
                .module_config_state(root),
            "without the exclusion it does"
        );
    }

    use codeskimr_domain::{LanguageId, RelativePath};

    fn path(text: &str) -> RelativePath {
        RelativePath::new(text).expect("path")
    }

    /// The files of `candidates` whose imports could name the `moved` file.
    fn naming(root: &Path, moved: &str, candidates: &[&str]) -> Vec<String> {
        let language = LanguageId::new("typescript").expect("language");
        let candidates: Vec<RelativePath> = candidates.iter().map(|file| path(file)).collect();
        repository_analyzer()
            .files_naming_moved(root, &language, &[path(moved)], &candidates)
            .iter()
            .map(|file| file.as_str().to_owned())
            .collect()
    }

    #[test]
    fn only_files_that_mention_the_new_file_are_analysed_again() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/a.ts", r#"import { x } from "./Settings";"#);
        write(root, "src/b.ts", r#"import { y } from "./other";"#);
        write(root, "src/c.ts", r#"import { z } from "./foo.service";"#);
        let files = ["src/a.ts", "src/b.ts", "src/c.ts"];
        assert_eq!(naming(root, "src/settings.ts", &files), ["src/a.ts"]);
        assert_eq!(naming(root, "src/foo.service.ts", &files), ["src/c.ts"]);
        assert_eq!(
            naming(root, "src/settings.d.ts", &files),
            ["src/a.ts"],
            "a declaration file is named without `.d`"
        );
    }

    #[test]
    fn an_index_file_that_comes_or_goes_names_every_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/ui/sub/a.ts", r#"import { x } from "..";"#);
        write(root, "src/b.ts", "const b = 1;");
        let files = ["src/ui/sub/a.ts", "src/b.ts"];
        assert_eq!(naming(root, "src/ui/index.ts", &files), files);
    }

    #[test]
    fn a_file_of_a_kind_the_pack_does_not_know_names_every_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/a.ts", "const a = 1;");
        assert_eq!(naming(root, "src/data.json", &["src/a.ts"]), ["src/a.ts"]);
    }

    #[test]
    fn an_alias_without_a_star_counts_as_a_word_of_every_moved_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(
            root,
            "tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "tool": ["lib/impl.ts"] } } }"#,
        );
        write(root, "src/a.ts", r#"import { x } from "tool";"#);
        write(root, "src/b.ts", r#"import { y } from "./other";"#);
        assert_eq!(
            naming(root, "lib/impl.ts", &["src/a.ts", "src/b.ts"]),
            ["src/a.ts"]
        );
    }

    #[test]
    fn an_alias_whose_target_hides_the_file_name_names_every_file() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(
            root,
            "tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@x/*": ["x/*/main.ts"] } } }"#,
        );
        write(root, "src/a.ts", "const a = 1;");
        assert_eq!(naming(root, "x/foo/main.ts", &["src/a.ts"]), ["src/a.ts"]);
    }

    /// The naming rules of a folder with only the TypeScript manifest, whose `index` is `index`.
    fn naming_rules_with(index: &str) -> String {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/typescript");
        let manifest = fs::read_to_string(source.join("language.toml")).expect("manifest");
        let folder = tempfile::tempdir().expect("folder");
        write(
            folder.path(),
            "typescript/language.toml",
            &manifest.replace("index = \"index\"", &format!("index = \"{index}\"")),
        );
        LanguagePacks::load(folder.path())
            .expect("packs")
            .naming_rules()
    }

    #[test]
    fn a_change_of_the_module_rules_makes_the_next_scan_a_full_one() {
        assert_ne!(naming_rules_with("index"), naming_rules_with("main"));
    }

    /// `#include "x.h"` of C and C++ names a file of the project (ADR 0174).
    #[test]
    fn a_quoted_include_names_the_file_next_to_it_or_in_an_include_folder() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/util.h", "int util(void);\n");
        write(root, "src/sub/deep.h", "int deep(void);\n");
        write(root, "include/api.h", "int api(void);\n");
        write(root, "top.h", "int top(void);\n");
        write(
            root,
            "src/main.c",
            "#include \"util.h\"\n#include \"sub/deep.h\"\n#include \"api.h\"\n#include \"top.h\"\n#include \"../include/api.h\"\n#include <stdio.h>\n#include \"missing.h\"\n",
        );
        assert_eq!(
            imported(root, "src/main.c", "c"),
            [
                "include.api",
                "include.api",
                "missing.h",
                "src.sub.deep",
                "src.util",
                "top"
            ]
        );
    }

    #[test]
    fn a_header_that_two_folders_have_is_found_through_the_file_that_includes_it() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "a/config.h", "#define LIMIT 10\n");
        write(root, "b/config.h", "#define LIMIT 20\n");
        write(
            root,
            "a/main.c",
            "#include \"config.h\"\nint run(void) { return LIMIT; }\n",
        );
        let files = ["a/config.h", "b/config.h", "a/main.c"];
        let uses = resolved_uses(root, "c", &files, &[ReferenceKind::Read]);
        assert_eq!(uses, [("a.config.LIMIT".to_owned(), Confidence::Certain)]);
    }

    /// What lies outside the project folder is never named: not by `..`, not by an absolute path,
    /// not through a link (ADR 0146, S-05). The imports then stay plain names, as written.
    #[test]
    fn an_include_never_names_a_file_outside_the_project() {
        let outer = tempfile::tempdir().expect("folder");
        let root = outer.path().join("project");
        write(outer.path(), "outside.h", "int outside(void);\n");
        let absolute = outer.path().join("outside.h").display().to_string();
        let text = format!(
            "#include \"../../outside.h\"\n#include \"{absolute}\"\n#include \"escape/outside.h\"\n"
        );
        write(&root, "src/main.c", &text);
        fs::create_dir_all(root.join("include")).expect("folder");
        #[cfg(unix)]
        std::os::unix::fs::symlink(outer.path(), root.join("include/escape")).expect("link");
        let mut wanted = vec![
            "../../outside.h".to_owned(),
            absolute,
            "escape/outside.h".to_owned(),
        ];
        wanted.sort();
        assert_eq!(imported(&root, "src/main.c", "c"), wanted);
    }

    #[test]
    fn a_cpp_include_may_leave_out_the_extension() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/box.hpp", "struct Box {};\n");
        write(
            root,
            "src/main.cpp",
            "#include \"box\"\n#include \"box.hpp\"\n",
        );
        assert_eq!(
            imported(root, "src/main.cpp", "cpp"),
            ["src::box", "src::box"]
        );
    }

    #[test]
    fn an_imported_function_wins_over_a_class_of_the_same_name_that_is_not_imported() {
        // A component and an unrelated class share a name (issue #611, point 2): the import of
        // the file says which one `<Card />` means.
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/model.tsx", "export class Card { id = 1; }\n");
        write(
            root,
            "src/card.tsx",
            "export function Card() { return <div />; }\n",
        );
        write(
            root,
            "src/main.tsx",
            "import { Card } from \"./card\";\nexport function Page() { return <Card />; }\n",
        );
        let uses = resolved_uses(
            root,
            "tsx",
            &["src/model.tsx", "src/card.tsx", "src/main.tsx"],
            &[
                ReferenceKind::Call,
                ReferenceKind::Read,
                ReferenceKind::TypeUse,
            ],
        );
        assert_eq!(
            uses,
            [("src.card.Card".to_owned(), Confidence::Certain)],
            "{uses:?}"
        );
    }
}
