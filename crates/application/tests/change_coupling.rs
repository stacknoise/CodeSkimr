//! Change coupling from the scans (ADR 0220).

#[cfg(test)]
mod tests {
    use codeskimr_application::change_coupling::{CouplingScope, HARD_MAX_FILES, change_coupling};
    use codeskimr_application::ports::{FileEdge, ScanChange};
    use codeskimr_domain::RelativePath;

    fn scan(at: i64, paths: &[&str]) -> ScanChange {
        ScanChange {
            snapshot: u64::try_from(at).unwrap(),
            created: at,
            changed: u32::try_from(paths.len()).unwrap(),
            after_update: false,
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        }
    }

    fn scope() -> CouplingScope {
        CouplingScope {
            min_shared: 2,
            max_files: 30,
            skip_updates: true,
            only_hidden: false,
            limit: 10,
        }
    }

    fn edge(from: &str, to: &str) -> FileEdge {
        FileEdge {
            from: RelativePath::new(from).unwrap(),
            to: RelativePath::new(to).unwrap(),
            count: 1,
        }
    }

    #[test]
    fn a_pair_needs_the_minimum_of_shared_scans_and_is_measured_by_the_less_changed_file() {
        let scans = [
            scan(1, &["a.rs", "b.rs"]),
            scan(2, &["a.rs", "b.rs"]),
            scan(3, &["a.rs"]),
            scan(4, &["a.rs", "c.rs"]),
        ];
        let report = change_coupling(&scans, &[], &scope());
        assert_eq!(report.scans, 4);
        assert_eq!(report.pairs.len(), 1);
        let pair = &report.pairs[0];
        assert_eq!((pair.a.as_str(), pair.b.as_str()), ("a.rs", "b.rs"));
        assert_eq!((pair.shared, pair.changes_a, pair.changes_b), (2, 4, 2));
        assert_eq!(pair.coupling, 100);
        assert_eq!(pair.last, 2);
    }

    #[test]
    fn a_reference_in_either_direction_makes_a_pair_visible_in_the_code() {
        let scans = [scan(1, &["a.rs", "b.rs"]), scan(2, &["a.rs", "b.rs"])];
        let hidden = change_coupling(&scans, &[], &scope());
        assert!(hidden.pairs[0].hidden);
        assert_eq!(hidden.hidden, 1);
        let linked = change_coupling(&scans, &[edge("b.rs", "a.rs")], &scope());
        assert!(!linked.pairs[0].hidden);
        let only = CouplingScope {
            only_hidden: true,
            ..scope()
        };
        let linked = change_coupling(&scans, &[edge("a.rs", "b.rs")], &only);
        assert_eq!(linked.pairs.len(), 0, "a linked pair is not hidden");
    }

    #[test]
    fn mass_edits_and_scans_after_an_update_are_skipped() {
        let mut update = scan(3, &["a.rs", "b.rs"]);
        update.after_update = true;
        let mut mass = scan(4, &["a.rs", "b.rs"]);
        mass.changed = 31;
        let scans = [
            scan(1, &["a.rs", "b.rs"]),
            scan(2, &["a.rs", "b.rs"]),
            update,
            mass,
        ];
        let report = change_coupling(&scans, &[], &scope());
        assert_eq!((report.scans, report.skipped), (2, 2));
        assert_eq!(report.pairs[0].shared, 2);
        let keep = CouplingScope {
            max_files: 0,
            skip_updates: false,
            ..scope()
        };
        assert_eq!(change_coupling(&scans, &[], &keep).pairs[0].shared, 4);
    }

    #[test]
    fn no_scan_above_the_hard_limit_is_read_even_if_every_scan_is_asked_for() {
        let many: Vec<String> = (0..=HARD_MAX_FILES).map(|at| format!("f{at}.rs")).collect();
        let names: Vec<&str> = many.iter().map(String::as_str).collect();
        let scans = [scan(1, &names), scan(2, &names), scan(3, &["a.rs", "b.rs"])];
        let all = CouplingScope {
            max_files: 0,
            ..scope()
        };
        let report = change_coupling(&scans, &[], &all);
        assert_eq!((report.scans, report.skipped), (1, 2));
        assert_eq!(report.pairs.len(), 0);
    }

    #[test]
    fn the_pairs_are_sorted_by_coupling_and_cut_at_the_limit_and_name_the_newest_scans() {
        let scans = [
            scan(1, &["a.rs", "b.rs", "c.rs"]),
            scan(2, &["a.rs", "b.rs", "c.rs"]),
            scan(3, &["a.rs", "b.rs"]),
            scan(4, &["a.rs", "b.rs"]),
            scan(5, &["a.rs", "b.rs", "d.rs"]),
        ];
        let cut = CouplingScope {
            limit: 1,
            ..scope()
        };
        let report = change_coupling(&scans, &[], &cut);
        assert_eq!(report.total, 3);
        assert_eq!(report.pairs.len(), 1);
        let first = &report.pairs[0];
        assert_eq!(
            (first.a.as_str(), first.b.as_str(), first.shared),
            ("a.rs", "b.rs", 5)
        );
        let recent: Vec<i64> = first.recent.iter().map(|scan| scan.created).collect();
        assert_eq!(recent, vec![5, 4, 3]);
    }
}
