//! The structure of a snapshot for the explorer tree (adapter: `codeskimr_storage`).

use codeskimr_domain::{
    LanguageId, QualifiedName, SnapshotId, SymbolId, SymbolKind, SymbolName, Visibility,
};

use crate::error::CodedError;

/// A namespace, module or type of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineNode {
    /// The symbol.
    pub id: SymbolId,
    /// Its simple name.
    pub name: SymbolName,
    /// Its qualified name.
    pub qualified_name: QualifiedName,
    /// Its kind.
    pub kind: SymbolKind,
    /// Enclosing symbol, absent for top-level nodes.
    pub parent: Option<SymbolId>,
    /// Number of direct members.
    pub members: u32,
    /// Language of the file that declares it.
    pub language: LanguageId,
    /// Whether its qualified name is the path of the file that declares it: the module of a file
    /// that no package or namespace names (ADR 0036, ADR 0119).
    pub named_by_file: bool,
    /// The start of the qualified names of the symbols inside a module, if that is not its own
    /// qualified name: a module keeps the whole path of its file while what stands inside it
    /// starts with the shortened path (ADR 0052). `None` for any other symbol, for a module
    /// without a symbol inside it and where the two are the same.
    pub member_scope: Option<String>,
}

/// One row of the member table of a symbol.
#[derive(Debug, Clone, PartialEq)]
pub struct MemberRow {
    /// The member.
    pub id: SymbolId,
    /// Its simple name.
    pub name: SymbolName,
    /// Its qualified name: with its kind it is the key that annotations name it by (ADR 0068).
    pub qualified_name: QualifiedName,
    /// Its kind.
    pub kind: SymbolKind,
    /// Visibility, if the language has one.
    pub visibility: Option<Visibility>,
    /// Signature as written, if any.
    pub signature: Option<String>,
    /// Cyclomatic complexity, if measured.
    pub complexity: Option<f64>,
    /// Number of places that use it.
    pub usages: u32,
    /// First line of its declaration, counted from 0.
    pub first_line: u32,
    /// Last line of its declaration, counted from 0.
    pub last_line: u32,
}

/// Reads the structure of a snapshot.
pub trait CodeOutline: Send + Sync {
    /// All namespaces, modules and types of a snapshot, ordered by qualified name.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn outline(&self, snapshot: SnapshotId) -> Result<Vec<OutlineNode>, CodedError>;

    /// The direct members of a symbol as table rows, in declaration order (by start line, then column).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn member_rows(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Vec<MemberRow>, CodedError>;
}
