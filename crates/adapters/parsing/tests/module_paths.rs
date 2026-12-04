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

    use super::resolving::resolve_files;
    use codeskimr_domain::{Confidence, ReferenceKind};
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
        let (facts, found) = resolve_files(
            &root.to_string_lossy(),
            "typescript",
            &[
                "src/config/settings.ts",
                "src/other/settings.ts",
                "src/main.ts",
            ],
        );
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
        let uses: Vec<(String, Confidence)> = found
            .iter()
            .filter(|found| matches!(found.kind, ReferenceKind::Import | ReferenceKind::Call))
            .map(|found| (name_of(found.to), found.confidence))
            .collect();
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
}
