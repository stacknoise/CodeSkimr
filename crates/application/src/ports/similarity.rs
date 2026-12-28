//! Looking up similar functions among the stored fingerprints (adapter: `codeskimr_storage`).

use codeskimr_domain::{
    Fingerprints, LanguageId, QualifiedName, RelativePath, SnapshotId, Span, SymbolId, SymbolKind,
};

use crate::error::CodedError;

/// A stored function that resembles the code that was asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimilarHit {
    /// The function, method or constructor.
    pub symbol: SymbolId,
    /// Its qualified name.
    pub qualified_name: QualifiedName,
    /// Its kind.
    pub kind: SymbolKind,
    /// File that declares it.
    pub path: RelativePath,
    /// Declaration range, zero-based.
    pub span: Span,
    /// Jaccard similarity of the fingerprints in whole percent, rounded down. It is the measure of
    /// `Fingerprints::similarity` and of the duplicate check.
    pub percent: u32,
}

/// The stored fingerprints of one function with its place in the snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedFingerprints {
    /// The function, method or constructor.
    pub symbol: SymbolId,
    /// File that declares it.
    pub path: RelativePath,
    /// Declaration range, zero-based.
    pub span: Span,
    /// Its fingerprints in order of position.
    pub fingerprints: Fingerprints,
}

/// What `SimilarityIndex::similar` is asked.
#[derive(Debug, Clone, Copy)]
pub struct SimilarQuery<'a> {
    /// The fingerprints to look for.
    pub fingerprints: &'a Fingerprints,
    /// Smallest similarity in percent that counts.
    pub minimum_percent: u32,
    /// A symbol that is left out, so a function does not find itself.
    pub exclude: Option<SymbolId>,
    /// Files whose functions are left out of the hits (for example the checked files, whose
    /// stored versions are older); the work is saved before the ranking, not after it.
    pub exclude_paths: &'a [RelativePath],
    /// At most this many hits.
    pub limit: u32,
}

/// Queries on the fingerprints of the newest snapshots (blueprint 10.4: the same measure as the
/// duplicate check of `check_conventions`).
pub trait SimilarityIndex: Send + Sync {
    /// The stored fingerprints of one symbol, `None` if it has none (not a callable, or too
    /// short).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn fingerprints_of(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<Fingerprints>, CodedError>;

    /// The stored functions that are at least as similar to the query as it asks, most similar
    /// first (lowest symbol id first on a tie).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn similar(
        &self,
        snapshot: SnapshotId,
        query: &SimilarQuery<'_>,
    ) -> Result<Vec<SimilarHit>, CodedError>;

    /// The answer of `similar` for each query, in the order of the queries. An index may share
    /// work between them; the answers are the same as asking one by one.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn similar_each(
        &self,
        snapshot: SnapshotId,
        queries: &[SimilarQuery<'_>],
    ) -> Result<Vec<Vec<SimilarHit>>, CodedError> {
        queries
            .iter()
            .map(|query| self.similar(snapshot, query))
            .collect()
    }

    /// The files of the snapshot that hold at least one stored fingerprint, with their language,
    /// so a caller can tell that a comparison cannot find a hit outside the files it already
    /// knows. `None` if the index cannot say; then the caller compares everything.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn fingerprinted_files(
        &self,
        _snapshot: SnapshotId,
    ) -> Result<Option<Vec<(RelativePath, LanguageId)>>, CodedError> {
        Ok(None)
    }

    /// The stored fingerprints of every function of the snapshot with its place, so that a caller
    /// can compare the functions of unchanged files without analysing them (ADR 0303). `None` if
    /// the index cannot say; then the caller analyses the files.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn snapshot_fingerprints(
        &self,
        _snapshot: SnapshotId,
    ) -> Result<Option<Vec<PlacedFingerprints>>, CodedError> {
        Ok(None)
    }
}
