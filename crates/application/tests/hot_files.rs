//! Which files count as hotspots for the level of attention of a change (ADR 0291, ADR 0194).

#[cfg(test)]
mod hot {
    use std::sync::Arc;

    use codeskimr_application::error::CodedError;
    use codeskimr_application::hotspot_rank::JudgedHotFiles;
    use codeskimr_application::ports::{
        FileHistory, FilePoint, HotFiles, HotspotFile, Hotspots, ScanChange,
    };
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{LanguageId, ProjectId};

    /// Always the same files and number of scans, or a failure.
    struct History {
        found: Option<Hotspots>,
    }

    fn file(path: &str, changes: u32, complexity: u32) -> HotspotFile {
        HotspotFile {
            path: path.to_owned(),
            changes,
            complexity,
            complexity_before: None,
            loc: 10,
            first_type: None,
        }
    }

    impl FileHistory for History {
        fn hotspots(
            &self,
            _: ProjectId,
            _: u32,
            _: u32,
            _: Option<&LanguageId>,
        ) -> Result<Hotspots, CodedError> {
            self.found
                .clone()
                .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotFound))
        }

        fn file_series(&self, _: ProjectId, _: &str, _: u32) -> Result<Vec<FilePoint>, CodedError> {
            Ok(Vec::new())
        }

        fn scan_changes(
            &self,
            _: ProjectId,
            _: u32,
            _: Option<&LanguageId>,
        ) -> Result<Vec<ScanChange>, CodedError> {
            Ok(Vec::new())
        }

        fn first_types(
            &self,
            _: ProjectId,
            _: &[String],
        ) -> Result<Vec<(String, u64)>, CodedError> {
            Ok(Vec::new())
        }
    }

    fn judged(found: Option<Hotspots>, limit: u32) -> JudgedHotFiles {
        JudgedHotFiles::new(Arc::new(History { found }), limit)
    }

    fn hotspots(scans: u32) -> Hotspots {
        Hotspots {
            scans,
            files: vec![
                file("src/busy.cs", 10, 20),
                file("src/calm.cs", 1, 20),
                file("src/simple.cs", 10, 5),
                file("src/edge.cs", 10, 15),
            ],
            total: 4,
        }
    }

    #[test]
    fn only_a_file_that_changes_often_and_is_more_complex_than_the_limit_is_hot() {
        let hot = judged(Some(hotspots(30)), 15)
            .hot_paths(ProjectId::new(1))
            .unwrap();
        assert_eq!(hot.len(), 1, "{hot:?}");
        assert!(hot.contains("src/busy.cs"));
    }

    #[test]
    fn with_too_few_scans_no_file_is_hot() {
        let hot = judged(Some(hotspots(1)), 15)
            .hot_paths(ProjectId::new(1))
            .unwrap();
        assert!(hot.is_empty());
    }

    #[test]
    fn a_failure_of_the_history_is_not_hidden() {
        let failed = judged(None, 15).hot_paths(ProjectId::new(1));
        assert!(failed.is_err());
    }
}
