//! The file level of the dependency matrix and of the bundled view (ADR 0193).

use codeskimr_application::error::CodedError;
use codeskimr_application::file_report::{FileScope, file_report};
use codeskimr_application::ports::{FileEdge, FileOwner, ReferencePlace, ReferencePlaces};
use codeskimr_domain::{
    Layer, LayerName, ModelError, NamespaceGraph, NamespaceNode, QualifiedName, RelativePath,
    SnapshotId,
};

const SNAPSHOT: SnapshotId = SnapshotId::new(1);

struct Store {
    graph: NamespaceGraph,
    owners: Vec<FileOwner>,
    edges: Vec<FileEdge>,
}

impl ReferencePlaces for Store {
    fn for_each_reference(
        &self,
        _at: SnapshotId,
        _each: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn for_each_uncertain_reference(
        &self,
        at: SnapshotId,
        each: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.for_each_reference(at, each)
    }

    fn namespaces(&self, _at: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Ok(self.graph.clone())
    }

    fn file_edges(&self, _snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError> {
        Ok(self.edges.clone())
    }

    fn file_owners(&self, _snapshot: SnapshotId) -> Result<Vec<FileOwner>, CodedError> {
        Ok(self.owners.clone())
    }
}

fn edge(from: &str, to: &str, count: u32) -> Result<FileEdge, ModelError> {
    Ok(FileEdge {
        from: RelativePath::new(from)?,
        to: RelativePath::new(to)?,
        count,
    })
}

fn owner(path: &str, symbol: &str) -> Result<FileOwner, ModelError> {
    Ok(FileOwner {
        path: RelativePath::new(path)?,
        symbol: QualifiedName::new(symbol)?,
    })
}

fn store() -> Result<Store, ModelError> {
    let mut graph = NamespaceGraph::default();
    for name in ["App.Ui", "App.Core"] {
        graph
            .namespaces
            .push(NamespaceNode::counted(QualifiedName::new(name)?, 1, 1));
    }
    Ok(Store {
        graph,
        owners: vec![
            owner("ui/board.cs", "App.Ui.Board")?,
            owner("core/my item.cs", "App.Core.Item")?,
            owner("core/order.cs", "App.Core.Order")?,
        ],
        edges: vec![
            edge("core/my item.cs", "core/order.cs", 2)?,
            edge("core/order.cs", "core/my item.cs", 1)?,
            edge("core/order.cs", "ui/board.cs", 3)?,
            edge("ui/board.cs", "core/my item.cs", 5)?,
        ],
    })
}

fn layers() -> Result<Vec<Layer>, ModelError> {
    let make = |name: &str, space: &str, may: Option<&[&str]>| -> Result<Layer, ModelError> {
        Ok(Layer {
            name: LayerName::new(name)?,
            namespaces: vec![QualifiedName::new(space)?],
            may_use: match may {
                Some(names) => Some(
                    names
                        .iter()
                        .map(|one| LayerName::new(*one))
                        .collect::<Result<_, _>>()?,
                ),
                None => None,
            },
            level: None,
        })
    };
    Ok(vec![
        make("ui", "App.Ui", None)?,
        make("core", "App.Core", Some(&[]))?,
    ])
}

#[test]
fn files_carry_module_layer_rings_and_violations() -> Result<(), ModelError> {
    let layers = layers()?;
    let scope = FileScope {
        layers: &layers,
        depth: 0,
        max: 10,
    };
    let report = file_report(&store()?, SNAPSHOT, &scope).unwrap();
    assert_eq!(report.files.len(), 3);
    assert_eq!(report.files_more, 0);
    assert_eq!(report.cycles, 1);
    let order = report
        .files
        .iter()
        .find(|file| file.path == "core/order.cs")
        .unwrap();
    assert_eq!(order.module.as_deref(), Some("App.Core"));
    assert_eq!(order.layer.as_deref(), Some("core"));
    assert_eq!((order.incoming, order.outgoing), (2, 4));
    assert!(order.in_cycle);
    assert_eq!(order.violations, 1);
    let against = report
        .links
        .iter()
        .find(|link| link.from == "core/order.cs" && link.to == "ui/board.cs")
        .unwrap();
    assert!(against.violates_layering);
    assert!(against.in_cycle);
    let pair = report
        .links
        .iter()
        .find(|link| link.from == "core/my item.cs" && link.to == "core/order.cs")
        .unwrap();
    assert!(!pair.violates_layering);
    assert!(pair.in_cycle);
    Ok(())
}

#[test]
fn the_most_referenced_files_stay_and_the_rest_is_counted() -> Result<(), ModelError> {
    let layers = layers()?;
    let scope = FileScope {
        layers: &layers,
        depth: 0,
        max: 2,
    };
    let report = file_report(&store()?, SNAPSHOT, &scope).unwrap();
    assert_eq!(report.files.len(), 2);
    assert_eq!(report.files_more, 1);
    assert!(report.links.iter().all(
        |link| report.files.iter().any(|file| file.path == link.from)
            && report.files.iter().any(|file| file.path == link.to)
    ));
    Ok(())
}

#[test]
fn a_file_belongs_to_the_module_of_most_of_its_symbols() -> Result<(), ModelError> {
    let mut held = store()?;
    held.owners.push(owner("ui/board.cs", "App.Core.Extra")?);
    held.owners.push(owner("ui/board.cs", "App.Core.More")?);
    let layers = layers()?;
    let scope = FileScope {
        layers: &layers,
        depth: 0,
        max: 10,
    };
    let report = file_report(&held, SNAPSHOT, &scope).unwrap();
    let board = report
        .files
        .iter()
        .find(|file| file.path == "ui/board.cs")
        .unwrap();
    assert_eq!(board.module.as_deref(), Some("App.Core"));
    Ok(())
}
