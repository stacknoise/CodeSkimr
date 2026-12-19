//! Errors of the SCIP import, each mapped to one registered code.

use codeskimr_codes::{Coded, ErrorCode};

use crate::consts::{
    COUNT_SEPARATOR, COUNTED_LABEL, COUNTS_CLOSE, COUNTS_JOINER, COUNTS_OPEN, LEFT_OUT_LABEL,
    MAPPED_LABEL, MATCHED_LABEL, UNMATCHED_LABEL,
};

/// What is wrong with the bytes of an index. The detail is for the log; the user sees one code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corruption {
    /// The input ends inside a value.
    Truncated,
    /// A varint is longer than ten bytes.
    VarintTooLong,
    /// A field uses a wire type that its definition does not allow.
    WireType,
    /// Skipped groups are nested deeper than allowed.
    TooDeep,
    /// A text field is not valid UTF-8.
    NotUtf8,
    /// A text field is longer than allowed.
    TextTooLong,
    /// A number is outside the range of its field.
    NumberOutOfRange,
    /// A range has neither three nor four numbers, or ends before it starts.
    BadRange,
    /// A path is empty, absolute or leaves the project folder.
    UnsafePath,
    /// The index holds more distinct symbols than allowed.
    TooManySymbols,
    /// The index holds more documents than allowed.
    TooManyDocuments,
    /// The index holds more occurrences than allowed.
    TooManyOccurrences,
}

/// Why an index could not be imported.
#[derive(Debug, thiserror::Error)]
pub enum ScipError {
    /// The bytes are not a well-formed index.
    #[error("{}", ErrorCode::ScipIndexInvalid.description())]
    Corrupt(Corruption),
    /// The index file could not be read.
    #[error("{}", ErrorCode::ScipIndexInvalid.description())]
    Unreadable(#[source] std::io::Error),
    /// The index is larger than the configured limit.
    #[error("{}", ErrorCode::ScipIndexTooLarge.description())]
    TooLarge {
        /// Size of the index in bytes (at least this much, if it was not read to the end).
        size: u64,
        /// The limit from `level2.max_index_bytes`.
        limit: u64,
    },
    /// Too few occurrences map onto project symbols (or no document matches a project file).
    #[error("{}", mapping_detail((*mapped, *total, *others), (*matched, *unmatched), sample))]
    MappingTooLow {
        /// Occurrences that were mapped.
        mapped: u64,
        /// Occurrences that were counted, mapped or not.
        total: u64,
        /// Occurrences left out of the share: libraries, skipped folders and ignored ones.
        others: u64,
        /// Documents of the index that matched a file of the snapshot.
        matched: u64,
        /// Documents of the index that matched no file of the snapshot.
        unmatched: u64,
        /// Paths of both sides, for the log: documents without a file, then files of the snapshot.
        sample: String,
    },
    /// The index holds fewer uses of project symbols than `level2.min_project_uses`: too little
    /// material for a verdict, which is no failure of the index (ADR 0170).
    #[error("{}", ErrorCode::ScipTooLittleMaterial.description())]
    TooLittleMaterial {
        /// Uses of project symbols that the index holds, mapped or not.
        total: u64,
    },
    /// The index wants more symbols created than `level2.max_created_symbols` allows.
    #[error("{}", ErrorCode::ScipTooManyCreatedSymbols.description())]
    TooManyCreatedSymbols {
        /// How many symbols the index asks for.
        wanted: usize,
        /// The limit from `level2.max_created_symbols`.
        limit: usize,
    },
    /// The index would produce more references than allowed.
    #[error("{}", ErrorCode::ScipIndexTooLarge.description())]
    TooManyReferences {
        /// The limit of references per import.
        limit: usize,
    },
}

/// The text of `RES-302` for the log: the description and the counts behind the share.
fn mapping_detail(
    (mapped, total, others): (u64, u64, u64),
    (matched, unmatched): (u64, u64),
    sample: &str,
) -> String {
    let counts = [
        (MAPPED_LABEL, mapped),
        (COUNTED_LABEL, total),
        (LEFT_OUT_LABEL, others),
        (MATCHED_LABEL, matched),
        (UNMATCHED_LABEL, unmatched),
    ]
    .map(|(label, count)| [label, COUNT_SEPARATOR, &count.to_string()].concat())
    .join(COUNTS_JOINER);
    [
        ErrorCode::ScipMappingTooLow.description(),
        COUNTS_OPEN,
        &counts,
        COUNTS_CLOSE,
        sample,
    ]
    .concat()
}

impl Coded for ScipError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Corrupt(_) | Self::Unreadable(_) => ErrorCode::ScipIndexInvalid,
            Self::TooLarge { .. } | Self::TooManyReferences { .. } => ErrorCode::ScipIndexTooLarge,
            Self::MappingTooLow { .. } => ErrorCode::ScipMappingTooLow,
            Self::TooLittleMaterial { .. } => ErrorCode::ScipTooLittleMaterial,
            Self::TooManyCreatedSymbols { .. } => ErrorCode::ScipTooManyCreatedSymbols,
        }
    }
}

impl From<Corruption> for ScipError {
    fn from(detail: Corruption) -> Self {
        Self::Corrupt(detail)
    }
}
