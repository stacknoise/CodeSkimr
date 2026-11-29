//! The pass of the bridge rules (ADR 0126): who is linked to whom, and when a rule is too wide.

#[cfg(test)]
mod tests {
    use codeskimr_application::bridges::{BridgeSymbol, RuleOutcome, link_bridges};
    use codeskimr_application::config::{Config, ConfigLayer, LayerSource};
    use codeskimr_domain::SymbolId;

    fn config(max_links: u32, extra: &str) -> Config {
        let text = format!(
            "[bridges]\nmax_links = {max_links}\n\n[[bridges.rule]]\nname = \"orders\"\nkind = \"route\"\ncontract = \"GET /api/orders\"\n\n[bridges.rule.provider]\nlanguage = \"csharp\"\nsymbols = [\"Orders.Get*\"]\n\n[bridges.rule.consumer]\nlanguage = \"typescript\"\npaths = [\"web/**\"]\n{extra}"
        );
        let layer = ConfigLayer::parse(LayerSource::Project, &text).expect("parse");
        Config::resolve(&[layer]).expect("valid")
    }

    fn symbol(
        id: u64,
        language: &'static str,
        path: &'static str,
        name: &'static str,
    ) -> BridgeSymbol<'static> {
        BridgeSymbol {
            id: SymbolId::new(id),
            language,
            path,
            qualified_name: name,
        }
    }

    fn sample() -> Vec<BridgeSymbol<'static>> {
        vec![
            symbol(1, "csharp", "Api/Orders.cs", "Orders.GetOne"),
            symbol(2, "csharp", "Api/Orders.cs", "Orders.GetAll"),
            symbol(3, "csharp", "Api/Orders.cs", "Orders.Create"),
            symbol(4, "typescript", "web/api.ts", "getOrder"),
            symbol(5, "typescript", "server/api.ts", "getOrder"),
        ]
    }

    #[test]
    fn a_rule_links_every_consumer_to_every_provider() {
        let outcomes = link_bridges(&config(10, "").bridges, &sample());
        let [RuleOutcome::Linked(links)] = outcomes.as_slice() else {
            panic!("one linked rule");
        };
        let pairs: Vec<_> = links.iter().map(|link| (link.from, link.to)).collect();
        assert_eq!(
            pairs,
            [
                (SymbolId::new(4), SymbolId::new(1)),
                (SymbolId::new(4), SymbolId::new(2))
            ]
        );
        assert!(links.iter().all(|link| link.rule == "orders"));
    }

    #[test]
    fn a_rule_that_would_link_too_many_places_links_none() {
        let outcomes = link_bridges(&config(1, "").bridges, &sample());
        assert_eq!(
            outcomes,
            [RuleOutcome::TooWide {
                rule: "orders".to_owned(),
                links: 2
            }]
        );
    }

    #[test]
    fn a_rule_with_an_empty_side_links_nothing() {
        let only_providers = &sample()[..3];
        let outcomes = link_bridges(&config(10, "").bridges, only_providers);
        assert_eq!(outcomes, [RuleOutcome::Linked(Vec::new())]);
    }

    #[test]
    fn a_symbol_never_links_to_itself() {
        let both = "\n[[bridges.rule]]\nname = \"loop\"\nkind = \"name\"\ncontract = \"event\"\n\n[bridges.rule.provider]\nsymbols = [\"Orders.*\"]\n\n[bridges.rule.consumer]\nsymbols = [\"Orders.GetOne\"]\n";
        let outcomes = link_bridges(&config(10, both).bridges, &sample());
        let RuleOutcome::Linked(links) = &outcomes[1] else {
            panic!("linked");
        };
        let pairs: Vec<_> = links.iter().map(|link| link.to).collect();
        assert_eq!(pairs, [SymbolId::new(2), SymbolId::new(3)]);
    }
}
