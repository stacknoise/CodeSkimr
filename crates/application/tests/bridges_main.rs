//! The pass of the bridge rules of a main project over its sub projects (ADR 0256, point 5).

#[cfg(test)]
mod tests {
    use codeskimr_application::bridge_main_report::{flows_of, oldest_when_stale};
    use codeskimr_application::bridges_main::{
        MainEnd, MainOutcome, SubSymbols, check_sides, link_main, links_of,
    };
    use codeskimr_application::config::{Bridges, Config, ConfigLayer, LayerSource};
    use codeskimr_application::ports::StoredSymbol;
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{ProjectId, SnapshotId, SymbolId};

    fn bridges(max_links: u32, provider: &str, consumer: &str) -> Bridges {
        let text = format!(
            "[bridges]\nmax_links = {max_links}\n\n[[bridges.rule]]\nname = \"orders\"\nkind = \"route\"\ncontract = \"GET /api/orders\"\n\n[bridges.rule.provider]\n{provider}\nsymbols = [\"Orders.Get*\"]\n\n[bridges.rule.consumer]\n{consumer}\nsymbols = [\"getOrder\"]\n"
        );
        let layer = ConfigLayer::parse(LayerSource::Project, &text).expect("parse");
        Config::resolve(&[layer]).expect("valid").bridges
    }

    fn sub(id: u64, name: &str, symbols: &[(u64, &str)]) -> SubSymbols {
        SubSymbols {
            project: ProjectId::new(id),
            name: name.to_owned(),
            path: name.to_owned(),
            snapshot: Some(SnapshotId::new(id * 10)),
            symbols: symbols
                .iter()
                .map(|(symbol, qualified_name)| StoredSymbol {
                    id: SymbolId::new(*symbol),
                    language: "any".to_owned(),
                    path: "file".to_owned(),
                    qualified_name: (*qualified_name).to_owned(),
                })
                .collect(),
        }
    }

    fn subs() -> Vec<SubSymbols> {
        vec![
            sub(1, "backend", &[(1, "Orders.GetOne"), (2, "Orders.GetAll")]),
            sub(2, "web", &[(1, "getOrder")]),
            sub(3, "other", &[(1, "getOrder"), (2, "Orders.GetOne")]),
        ]
    }

    fn end(project: u64, symbol: u64) -> MainEnd {
        MainEnd {
            project: ProjectId::new(project),
            symbol: SymbolId::new(symbol),
        }
    }

    /// The links of the one rule that linked, as pairs of consumer and provider.
    fn pairs_of(outcomes: &[MainOutcome]) -> Vec<(MainEnd, MainEnd)> {
        match outcomes {
            [MainOutcome::Linked(links)] => links.iter().map(|link| (link.from, link.to)).collect(),
            _ => panic!("one linked rule"),
        }
    }

    #[test]
    fn a_rule_links_the_symbols_of_the_named_sub_projects_and_no_other() {
        let rules = bridges(10, "project = \"backend\"", "project = \"web\"");
        let pairs = pairs_of(&link_main(&rules, &subs()));
        assert_eq!(
            pairs,
            [(end(2, 1), end(1, 1)), (end(2, 1), end(1, 2))],
            "the same symbol id in another sub project is another symbol"
        );
    }

    #[test]
    fn a_star_means_all_sub_projects_and_a_symbol_never_links_to_itself() {
        let rules = bridges(10, "project = \"*\"", "project = \"*\"");
        let mut both = subs();
        both[1].symbols[0].qualified_name = "Orders.GetOne".to_owned();
        let pairs = pairs_of(&link_main(&rules, &both));
        assert_ne!(pairs, Vec::new());
        assert!(pairs.iter().all(|(from, to)| from != to));
    }

    #[test]
    fn a_rule_that_would_link_too_many_places_links_none() {
        let rules = bridges(1, "project = \"backend\"", "project = \"web\"");
        let outcomes = link_main(&rules, &subs());
        assert_eq!(outcomes, [MainOutcome::TooWide(2)]);
        assert_eq!(links_of(&outcomes[0]), 2);
        assert_eq!(outcomes[0].code(), Some(ErrorCode::BridgeRuleTooWide));
    }

    #[test]
    fn a_sub_project_without_a_scan_links_nothing() {
        let rules = bridges(10, "project = \"backend\"", "project = \"web\"");
        let mut waiting = subs();
        waiting[1].snapshot = None;
        waiting[1].symbols.clear();
        let outcomes = link_main(&rules, &waiting);
        assert_eq!(outcomes, [MainOutcome::Linked(Vec::new())]);
    }

    #[test]
    fn a_side_must_name_a_sub_project_of_the_main_project() {
        let names = ["backend", "web"];
        let good = bridges(10, "project = \"backend\"", "project = \"*\"");
        assert!(check_sides(&good, &names).is_ok());
        for wrong in [
            bridges(10, "project = \"elsewhere\"", "project = \"web\""),
            bridges(10, "project = \"backend\"", "language = \"typescript\""),
        ] {
            let error = check_sides(&wrong, &names).unwrap_err();
            assert_eq!(error.code(), ErrorCode::BridgeProjectUnknown);
        }
    }

    #[test]
    fn a_rule_names_the_folder_of_a_sub_project_not_its_name() {
        let rules = bridges(10, "project = \"backend\"", "project = \"web\"");
        let mut renamed = subs();
        renamed[0].name = "Shop API".to_owned();
        renamed[1].name = "Web".to_owned();
        assert!(check_sides(&rules, &["backend", "web"]).is_ok());
        assert_eq!(pairs_of(&link_main(&rules, &renamed)).len(), 2);
        let by_name = bridges(10, "project = \"Shop API\"", "project = \"web\"");
        assert!(check_sides(&by_name, &["backend", "web"]).is_err());
        let capitals = bridges(10, "project = \"Backend\"", "project = \"web\"");
        assert!(check_sides(&capitals, &["backend", "web"]).is_ok());
    }

    #[test]
    fn scans_further_apart_than_the_hint_name_the_oldest_sub_project() {
        let rules = bridges(10, "project = \"backend\"", "project = \"web\"");
        let day = 86_400;
        let all = subs();
        let times = [Some(10 * day), Some(12 * day), Some(30 * day)];
        // "other" is named by no rule, so it does not count.
        assert_eq!(
            oldest_when_stale(&all, &times, (&rules, 1)),
            Some("backend".to_owned())
        );
        assert_eq!(oldest_when_stale(&all, &times, (&rules, 2)), None);
        let unscanned = [Some(10 * day), None, None];
        assert_eq!(oldest_when_stale(&all, &unscanned, (&rules, 1)), None);
    }

    #[test]
    fn the_arrows_count_the_links_by_consumer_and_provider_sub_project() {
        let rules = bridges(10, "project = \"backend\"", "project = \"web\"");
        let flows = flows_of(&rules, &link_main(&rules, &subs()));
        let counted: Vec<_> = flows
            .iter()
            .map(|flow| (flow.consumer, flow.provider, flow.count))
            .collect();
        assert_eq!(counted, [(2, 1, 2)]);
        let inside = bridges(10, "project = \"web\"", "project = \"web\"");
        assert_eq!(flows_of(&inside, &link_main(&inside, &subs())), []);
    }
}
