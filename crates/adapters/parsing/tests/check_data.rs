//! The check data of a real analysis carries the marks of a reasoned exemption (ADR 0303).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::fs;

    use super::common::{changed_file, repository_analyzer};
    use codeskimr_application::conventions::{FileCheckData, Marks};
    use codeskimr_application::error::CodedError;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{AnalyzeRequest, Excerpt, FileAnalyzer, SourceText};
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{FolderPath, RelativePath, SnapshotId};

    const SOURCE: &str = "// codeskimr: allow CHK-102 maps the fields one to one\n\
        fn mapped(a: u32) -> u32 {\n    a\n}\n\n\
        // codeskimr: allow CHK-106 wires the parts together\n\
        fn wired(a: u32, b: u32, c: u32) -> u32 {\n    a + b + c\n}\n\n\
        // codeskimr: allow CHK-102 short\n\
        fn weak(a: u32) -> u32 {\n    a\n}\n\n\
        fn plain(a: u32) -> u32 {\n    a\n}\n";

    /// Reads lines of files below a folder, as the source adapter does.
    struct Files;

    impl SourceText for Files {
        fn excerpt(
            &self,
            root: &FolderPath,
            path: &RelativePath,
            (first, last): (u32, u32),
            (max_lines, _): (u32, u64),
        ) -> Result<Excerpt, CodedError> {
            let text = fs::read_to_string(format!("{}/{}", root.as_str(), path.as_str()))
                .map_err(|_| CodedError::new(ErrorCode::SourcePathNotFound))?;
            let lines: Vec<String> = text.lines().map(str::to_owned).collect();
            let from = usize::try_from(first).unwrap_or(usize::MAX) - 1;
            let to = usize::try_from(last).unwrap_or(usize::MAX).min(lines.len());
            let wanted = lines.get(from..to).unwrap_or_default();
            let kept = wanted
                .len()
                .min(usize::try_from(max_lines).unwrap_or(usize::MAX));
            Ok(Excerpt {
                lines: wanted[..kept].to_vec(),
                truncated: false,
            })
        }
    }

    #[test]
    fn the_marks_of_a_reasoned_exemption_are_read_from_the_file_once() {
        let folder = tempfile::tempdir().expect("folder");
        fs::write(folder.path().join("a.rs"), SOURCE).expect("written");
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        let discovered = changed_file("a.rs", "rust");
        let ids = IdSequence::starting_at(1);
        let facts = repository_analyzer()
            .analyze(&AnalyzeRequest {
                root: &root,
                snapshot: SnapshotId::new(1),
                file: &discovered,
                ids: &ids,
                starting_folder: None,
                packages: &[],
            })
            .expect("analyzes");
        let data = FileCheckData::of(&facts.file.path, &facts, Some((&Files, &root)));
        let by_name = |name: &str| {
            data.callables
                .iter()
                .find(|callable| callable.symbol.as_str().ends_with(name))
                .unwrap_or_else(|| panic!("no callable {name}"))
        };
        assert_eq!(data.callables.len(), 4);
        assert!(by_name("mapped").excused.copy);
        assert!(!by_name("mapped").excused.parameters);
        assert!(by_name("wired").excused.parameters);
        assert!(!by_name("weak").excused.copy, "a marker needs a reason");
        assert_eq!(by_name("plain").excused, Marks::default());
        let without = FileCheckData::of(&facts.file.path, &facts, None);
        assert!(
            without
                .callables
                .iter()
                .all(|c| c.excused == Marks::default())
        );
    }
}
