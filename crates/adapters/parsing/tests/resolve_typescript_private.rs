//! Accesses to `#name` members of a TypeScript class are usages of those members (`find_unused`
//! must not call a member unused that its own class uses).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::common::analyze_file;
    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{Reach, ReferenceResolver};
    use codeskimr_application::resolve::ScopedResolver;
    use codeskimr_domain::FolderPath;
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const SOURCE: &str = "export class Client {\n  #token = '';\n  #unused() { return 0; }\n  \
        #call(path: string) { return path; }\n  get(path: string) { return this.#call(path); }\n  \
        put(path: string) { this.#token = path; return this.#call(path); }\n  \
        peek() { return this.#token; }\n}\n";

    /// The names of the symbols that at least one resolved reference points at.
    fn used_names(language: &str, file: &str) -> Vec<String> {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        );
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join(file), SOURCE).expect("source");
        let root = FolderPath::new(dir.path().to_string_lossy()).expect("root");
        let ids = IdSequence::starting_at(1);
        let facts = analyze_file(&analyzer, &ids, &root, file, language);
        let found = ScopedResolver::default()
            .resolve(
                &facts.symbols,
                &facts.pending,
                &Reach::default(),
                (&ids, &CancelToken::new()),
            )
            .expect("resolves")
            .references;
        let mut names: Vec<String> = found
            .iter()
            .filter_map(|r| facts.symbols.iter().find(|s| s.id == r.to))
            .map(|s| s.name.to_string())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    #[test]
    fn private_members_used_inside_their_class_are_used() {
        for (language, file) in [
            ("typescript", "client.ts"),
            ("tsx", "client.tsx"),
            ("javascript", "client.js"),
        ] {
            let names = used_names(language, file);
            assert!(names.contains(&"#call".to_owned()), "{language}: {names:?}");
            assert!(
                names.contains(&"#token".to_owned()),
                "{language}: {names:?}"
            );
            assert!(
                !names.contains(&"#unused".to_owned()),
                "{language}: {names:?}"
            );
        }
    }
}
