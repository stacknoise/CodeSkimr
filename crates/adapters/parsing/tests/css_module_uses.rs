//! The classes of a CSS module are reached from scripts and from other CSS modules (ADR 0313), on
//! small invented projects.

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::resolving::resolve_mixed;
    use codeskimr_domain::{Confidence, ReferenceKind};

    /// Writes the `files` (path and text) below `root`, with the folders on the way.
    fn write_all(root: &Path, files: &[(&str, &str)]) {
        for (file, text) in files {
            let target = root.join(file);
            fs::create_dir_all(target.parent().unwrap_or(root)).expect("folders");
            fs::write(target, text).expect("file written");
        }
    }

    fn write(root: &Path, file: &str, text: &str) {
        write_all(root, &[(file, text)]);
    }

    /// The qualified names that the reads of the files point at, with their lines, ordered.
    fn reads(root: &Path, files: &[(&str, &str)]) -> Vec<(String, Confidence)> {
        let (facts, found) = resolve_mixed(&root.to_string_lossy(), files);
        let symbols: Vec<_> = facts.iter().flat_map(|f| f.symbols.iter()).collect();
        let mut uses: Vec<(String, Confidence)> = found
            .iter()
            .filter(|found| found.kind == ReferenceKind::Read)
            .filter_map(|found| {
                let target = symbols.iter().find(|symbol| symbol.id == found.to)?;
                Some((target.qualified_name.to_string(), found.confidence))
            })
            .collect();
        uses.sort();
        uses
    }

    fn certain(names: &[&str]) -> Vec<(String, Confidence)> {
        names
            .iter()
            .map(|name| ((*name).to_owned(), Confidence::Certain))
            .collect()
    }

    const CARD: &str =
        ".card { color: red; }\n.title { margin: 0; }\n.title.big { margin: 1px; }\n";

    #[test]
    fn a_member_of_the_default_import_of_a_css_module_is_its_class() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/card.module.css", CARD);
        write(
            root,
            "src/other.module.css",
            ".card { color: blue; }\n.unrelated { margin: 0; }\n",
        );
        write(
            root,
            "src/Card.tsx",
            "import styles from \"./card.module.css\";\nexport function Card() {\n  return <div className={styles.card}><b className={styles[\"title\"]}>x</b></div>;\n}\n",
        );
        let files = [
            ("src/card.module.css", "css"),
            ("src/other.module.css", "css"),
            ("src/Card.tsx", "tsx"),
        ];
        assert_eq!(
            reads(root, &files),
            certain(&["src.card.module.card", "src.card.module.title"])
        );
    }

    #[test]
    fn a_member_of_a_namespace_import_is_its_class_and_an_unknown_name_is_nothing() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/card.module.css", CARD);
        write(
            root,
            "src/other.ts",
            "import * as s from \"./card.module.css\";\nexport const a = s.big;\nexport const b = s.missing;\n",
        );
        let files = [
            ("src/card.module.css", "css"),
            ("src/other.ts", "typescript"),
        ];
        assert_eq!(reads(root, &files), certain(&["src.card.module.big"]));
    }

    #[test]
    fn a_computed_key_and_a_key_of_another_object_are_no_class() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/card.module.css", CARD);
        write(
            root,
            "src/other.ts",
            "import styles from \"./card.module.css\";\nconst table = { card: 1 };\nexport const a = styles[key];\nexport const b = table[\"card\"];\n",
        );
        let files = [
            ("src/card.module.css", "css"),
            ("src/other.ts", "typescript"),
        ];
        assert_eq!(reads(root, &files), certain(&["src.other.table"]));
    }

    #[test]
    fn a_bare_name_never_reaches_a_class_of_a_css_module() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/card.module.css", CARD);
        write(
            root,
            "src/other.ts",
            "let card = 1;\nexport const a = () => card;\nexport function f(title) { return title; }\n",
        );
        let files = [
            ("src/card.module.css", "css"),
            ("src/other.ts", "typescript"),
        ];
        assert!(
            reads(root, &files)
                .iter()
                .all(|(name, _)| !name.starts_with("src.card.module"))
        );
    }

    #[test]
    fn a_script_with_a_dot_in_its_name_is_no_binding() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write_all(
            root,
            &[
                ("src/api.client.ts", "export const card = 1;\n"),
                ("src/user.service.ts", "export const title = 1;\n"),
                (
                    "src/other.ts",
                    "import api from \"./api.client\";\nimport * as users from \"./user.service\";\nexport const a = api[\"card\"];\nexport const b = users[\"title\"];\n",
                ),
            ],
        );
        let files = [
            ("src/api.client.ts", "typescript"),
            ("src/user.service.ts", "typescript"),
            ("src/other.ts", "typescript"),
        ];
        assert_eq!(reads(root, &files), Vec::new());
    }

    #[test]
    fn a_parameter_named_like_the_import_is_no_module() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/card.module.css", CARD);
        write(
            root,
            "src/other.ts",
            "import styles from \"./card.module.css\";\nexport function f(styles) { return styles.card; }\n",
        );
        let files = [
            ("src/card.module.css", "css"),
            ("src/other.ts", "typescript"),
        ];
        assert_eq!(reads(root, &files), Vec::new());
    }

    #[test]
    fn a_string_key_behind_the_import_of_a_script_is_no_reference() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(root, "src/util.ts", "export const card = 1;\n");
        write(
            root,
            "src/other.ts",
            "import * as util from \"./util\";\nexport const a = util[\"card\"];\n",
        );
        let files = [
            ("src/util.ts", "typescript"),
            ("src/other.ts", "typescript"),
        ];
        assert_eq!(reads(root, &files), Vec::new());
    }

    #[test]
    fn composes_from_another_module_reads_its_class() {
        let folder = tempfile::tempdir().expect("folder");
        let root = folder.path();
        write(
            root,
            "src/base.module.css",
            ".base { color: blue; }\n.extra { color: red; }\n",
        );
        write(
            root,
            "src/card.module.css",
            ".card { composes: base extra from \"./base.module.css\"; }\n.local { composes: card; }\n",
        );
        let files = [
            ("src/base.module.css", "css"),
            ("src/card.module.css", "css"),
        ];
        assert_eq!(
            reads(root, &files),
            certain(&["src.base.module.base", "src.base.module.extra"])
        );
    }
}
