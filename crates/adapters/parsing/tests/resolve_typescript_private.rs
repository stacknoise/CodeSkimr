//! Accesses to `#name` members of a TypeScript class are occurrences of those members, so that
//! `find_unused` does not call a member unused that its own class uses.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::common::analyze_file;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_domain::FolderPath;
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const SOURCE: &str = "export class Client {\n  #token = '';\n  #unused() { return 0; }\n  \
        #call(path: string) { return path; }\n  get(path: string) { return this.#call(path); }\n  \
        put(path: string) { this.#token = path; return this.#call(path); }\n  \
        peek() { return this.#token; }\n}\n";

    /// The sorted names that the analysis of `SOURCE` as `language` reports as occurrences.
    fn occurrences(language: &str, file: &str) -> Vec<String> {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let packs = LanguagePacks::load(&languages).expect("packs");
        let analyzer = TreeSitterAnalyzer::new(packs, Duration::from_secs(10));
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join(file), SOURCE).expect("source");
        let root = FolderPath::new(dir.path().to_string_lossy()).expect("root");
        let facts = analyze_file(
            &analyzer,
            &IdSequence::starting_at(1),
            &root,
            file,
            language,
        );
        let mut names: Vec<String> = facts
            .pending
            .iter()
            .map(|pending| pending.target.to_string())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    #[test]
    fn private_members_used_inside_their_class_are_occurrences() {
        for (language, file) in [
            ("typescript", "client.ts"),
            ("tsx", "client.tsx"),
            ("javascript", "client.js"),
        ] {
            let found = occurrences(language, file);
            let has = |name: &str| found.iter().any(|target| target.ends_with(name));
            assert!(has("#call"), "{language}: {found:?}");
            assert!(has("#token"), "{language}: {found:?}");
            assert!(!has("#unused"), "{language}: {found:?}");
        }
    }
}
