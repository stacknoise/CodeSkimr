//! The stored references that leave the functions of some files (adapter: `codeskimr_storage`).

use codeskimr_domain::{NamespaceGraph, QualifiedName, RelativePath, SnapshotId, Span};

use crate::error::CodedError;

/// One stored reference that a symbol makes to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceSite {
    /// File of the referring symbol.
    pub path: RelativePath,
    /// The referring symbol: usually a function, method or constructor.
    pub from: QualifiedName,
    /// Declaration range of the referring symbol, zero-based.
    pub span: Span,
    /// The symbol it refers to.
    pub to: QualifiedName,
}

/// The references from one file to another: how many certain references lead from the first to
/// the second (ADR 0193, the file level of the bundled edges and the matrix).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEdge {
    /// The file that holds the references.
    pub from: RelativePath,
    /// The file that holds the symbols they refer to.
    pub to: RelativePath,
    /// Number of references.
    pub count: u32,
}

/// The first symbol on the top level of a file: its namespace is the module the file belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOwner {
    /// The file.
    pub path: RelativePath,
    /// Qualified name of one of its top-level symbols; a file has one entry per symbol.
    pub symbol: QualifiedName,
}

/// Queries on the references of the newest snapshots (blueprint 10.4: layering for
/// `check_conventions`).
pub trait ReferenceSites: Send + Sync {
    /// The certain references that start in one of `files`, without those of kind `test` and
    /// without those whose name matches several symbols (the filter of the layer graph).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn references_from(
        &self,
        snapshot: SnapshotId,
        files: &[RelativePath],
    ) -> Result<Vec<ReferenceSite>, CodedError>;

    /// The namespaces of the snapshot, to tell the symbols of the module `(root)` from the others
    /// (ADR 0201). A store that does not know them answers an empty graph: then no symbol is
    /// of the root.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        let _ = snapshot;
        Ok(NamespaceGraph::default())
    }
}

/// One place where a symbol refers to another: the line of the reference, not the declaration
/// of the referring symbol (ADR 0104).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferencePlace {
    /// File that holds the reference.
    pub path: RelativePath,
    /// Range of the reference, zero-based.
    pub span: Span,
    /// The referring symbol.
    pub from: QualifiedName,
    /// The symbol it refers to.
    pub to: QualifiedName,
}

/// Every certain reference of a snapshot, one after the other, so that a rule can look at them
/// without holding millions of them (adapter: `codeskimr_storage`).
pub trait ReferencePlaces: Send + Sync {
    /// The naming rules the snapshot was scanned with; a store that does not record them says
    /// none (ADR 0036).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn naming_rules(&self, _snapshot: SnapshotId) -> Result<Option<String>, CodedError> {
        Ok(None)
    }

    /// Hands each certain reference that is not of kind `test` and does not match several
    /// symbols (the filter of the layer graph) to `visit`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn for_each_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError>;

    /// Hands each reference that the rules leave out because the resolver is not sure about it
    /// (`probable`), not of kind `test`, to `visit`: the part of the code the rules did not
    /// check (ADR 0140).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn for_each_uncertain_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError>;

    /// Hands each reference that is `probable` and not checked by level 2, of any kind, to
    /// `visit`, in the order of file, range and target: the rows from which the places of
    /// `RES-301` are made (`resolve::AmbiguousCollector`). A store that does not know them hands
    /// out none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn for_each_ambiguous_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        let _ = (snapshot, visit);
        Ok(())
    }

    /// The namespaces of the snapshot and the references between them, not collapsed: the
    /// modules of the cycle rule (ADR 0105).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;

    /// The certain references between two different files, counted for each pair of files, with
    /// the same filter as the layer graph (ADR 0193). A store that does not know them answers none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_edges(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError> {
        let _ = snapshot;
        Ok(Vec::new())
    }

    /// The pairs of different files with a certain or a probable reference between them (one
    /// edge each, count one), so that the change coupling counts every call in the code as a
    /// dependency (ADR 0220). A store that does not know them answers none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_links(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError> {
        let _ = snapshot;
        Ok(Vec::new())
    }

    /// The top-level symbols of every file (not namespaces or modules), so that a file finds its
    /// module by the majority of them.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_owners(&self, snapshot: SnapshotId) -> Result<Vec<FileOwner>, CodedError> {
        let _ = snapshot;
        Ok(Vec::new())
    }
}
