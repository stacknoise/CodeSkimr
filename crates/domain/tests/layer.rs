//! Which layer owns a qualified name.

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        Layer, LayerName, NamespaceGraph, QualifiedName, SymbolId, SymbolKind, layer_position_in,
        namespace_graph,
    };

    fn graph_with_root() -> NamespaceGraph {
        let names: Vec<(u64, SymbolKind, QualifiedName)> = vec![
            (1, SymbolKind::Namespace, "App.Domain"),
            (2, SymbolKind::Class, "App.Domain.Piece"),
            (3, SymbolKind::Class, "Loose"),
            (4, SymbolKind::Method, "Loose.Run"),
        ]
        .into_iter()
        .map(|(id, kind, text)| (id, kind, QualifiedName::new(text).unwrap()))
        .collect();
        let symbols = names
            .iter()
            .map(|(id, kind, name)| (SymbolId::new(*id), *kind, name));
        namespace_graph(symbols, [(SymbolId::new(4), SymbolId::new(2))])
    }

    fn root_layer() -> Layer {
        Layer {
            may_use: None,
            name: LayerName::new("Loose code").unwrap(),
            namespaces: vec![QualifiedName::new("(root)").unwrap()],
            level: None,
        }
    }

    #[test]
    fn a_layer_that_lists_the_root_owns_the_symbols_outside_every_namespace() {
        let graph = graph_with_root();
        let owners = graph.owners();
        let root = root_layer();
        assert!(root.lists_root());
        assert!(!layer().lists_root());
        assert!(root.owns_in("Loose", |n| owners.is_root(n)));
        assert!(root.owns_in("Loose.Run", |n| owners.is_root(n)));
        assert!(!root.owns_in("App.Domain.Piece", |n| owners.is_root(n)));
        assert!(!root.owns("Loose"));
    }

    #[test]
    fn the_first_layer_that_owns_a_root_symbol_wins() {
        let graph = graph_with_root();
        let layers = [layer(), root_layer()];
        let owners = graph.owners();
        assert_eq!(
            layer_position_in(&layers, "Loose.Run", |n| owners.is_root(n)),
            Some(1)
        );
        assert_eq!(
            layer_position_in(&layers, "App.Domain.Piece", |n| owners.is_root(n)),
            Some(0)
        );
        assert_eq!(
            layer_position_in(&layers, "Else.Where", |n| owners.is_root(n)),
            Some(1)
        );
    }

    fn layer() -> Layer {
        Layer {
            may_use: None,
            name: LayerName::new("Domain").unwrap(),
            namespaces: vec![QualifiedName::new("App.Domain").unwrap()],
            level: None,
        }
    }

    #[test]
    fn owns_the_namespace_and_everything_below_it() {
        assert!(layer().owns("App.Domain"));
        assert!(layer().owns("App.Domain.Order.Total"));
    }

    #[test]
    fn does_not_own_a_name_that_only_shares_the_prefix_text() {
        assert!(!layer().owns("App.DomainX.Order"));
        assert!(!layer().owns("App"));
    }

    #[test]
    fn owns_what_lies_below_it_in_module_paths_too() {
        let layer = Layer {
            may_use: None,
            name: LayerName::new("Domain").unwrap(),
            namespaces: vec![QualifiedName::new("crates::domain").unwrap()],
            level: None,
        };
        assert!(layer.owns("crates::domain::order::Order"));
        assert!(!layer.owns("crates::domain_extra::order"));
    }

    #[test]
    fn an_abap_package_owns_its_subpackages_and_their_objects() {
        let layer = Layer {
            may_use: None,
            name: LayerName::new("Orders").unwrap(),
            namespaces: vec![QualifiedName::new("zfoo").unwrap()],
            level: None,
        };
        assert!(layer.owns("zfoo"));
        assert!(layer.owns("zfoo.zbar"));
        assert!(layer.owns("zfoo::zcl_box=>run"));
        assert!(layer.owns("zfoo.zbar::zcl_box=>run"));
        assert!(!layer.owns("zfoox::zcl_box"));
        assert!(!layer.owns("zbar::zcl_box"));
    }

    #[test]
    fn a_layer_named_by_namespace_owns_the_declarations_of_a_namespaced_language() {
        let layer = Layer {
            may_use: None,
            name: LayerName::new("Demo").unwrap(),
            namespaces: vec![QualifiedName::new("Demo").unwrap()],
            level: None,
        };
        assert!(layer.owns("Demo.Calculator.Add"));
        assert!(!layer.owns("app/Calculator.cs"));
    }

    #[test]
    fn allows_every_layer_without_a_limit_and_only_the_listed_ones_with_one() {
        let name = |text: &str| LayerName::new(text).unwrap();
        let mut layer = layer();
        assert!(layer.allows(&name("Infra")));
        layer.may_use = Some(vec![name("Core")]);
        assert!(layer.allows(&name("Core")));
        assert!(!layer.allows(&name("Infra")));
        assert!(layer.allows(&layer.name.clone()));
        layer.may_use = Some(Vec::new());
        assert!(!layer.allows(&name("Core")));
    }
}
