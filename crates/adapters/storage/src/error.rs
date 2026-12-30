//! Errors of the storage adapter and their mapping onto registered codes.

use std::error::Error;
use std::fmt;
use std::io;

use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, DETAIL_HELD, DETAIL_LIMIT, ErrorCode, ErrorDetail};
use codeskimr_domain::ModelError;
use rusqlite::ErrorCode as SqliteCode;

/// Why a storage operation failed.
#[derive(Debug)]
pub(crate) enum StorageError {
    /// `SQLite` reported a failure.
    Sqlite(rusqlite::Error),
    /// A schema migration could not be applied.
    Migration(rusqlite::Error),
    /// The database was written by a newer version of the program.
    SchemaTooNew,
    /// The database file or its folder could not be prepared.
    Io(io::Error),
    /// Stored data violates the domain model.
    Model(ModelError),
    /// A number does not fit the range of its column or type.
    OutOfRange,
    /// A reference points at a symbol or file that the snapshot does not hold.
    DanglingReference,
    /// The project does not exist.
    ProjectNotFound,
    /// Another project already has this source.
    ProjectExists,
    /// The symbol of an annotation is not in the newest snapshot of its project.
    TargetNotFound,
    /// The fields of an annotation do not fit its kind, or the annotation is not of the kind that
    /// the operation needs.
    AnnotationInvalid,
    /// The annotation does not exist.
    AnnotationNotFound,
    /// The alert does not exist.
    AlertNotFound,
    /// The symbol already has a critical annotation.
    CriticalExists,
    /// The disk has not the room that shrinking the file needs.
    NotEnoughSpaceToCompact,
    /// The instruction or the proposal does not exist (ADR 0153).
    InstructionNotFound,
    /// The revision of an instruction or a proposal is not the one the caller read (ADR 0153).
    InstructionConflict,
    /// The project holds the most instructions or proposals that are allowed (ADR 0153); the
    /// numbers are the limit that was reached and what is held of that kind.
    InstructionLimit {
        /// The most that is allowed of the kind that is full.
        limit: u32,
        /// What the project holds of it.
        held: u32,
    },
    /// A rule of main projects and sub projects refused the request (ADR 0256); the code says which.
    GroupRule(ErrorCode),
    /// A rule of the editor keys refused the request (ADR 0261); the code says which.
    EditorRule(ErrorCode),
    /// A rule of the names of releases refused the request (ADR 0290); the code says which.
    ReleaseRule(ErrorCode),
    /// A rule of the reviews refused the request (ADR 0291); the code says which.
    ReviewRule(ErrorCode),
    /// A rule of the pieces of work refused the request (ADR 0315); the code says which.
    WorkRule(ErrorCode),
}

impl StorageError {
    /// Whether another connection holds a lock that this one waited for in vain.
    pub(crate) fn is_blocked(&self) -> bool {
        self.code() == ErrorCode::TransactionConflict
    }

    /// A failed migration; busy, locked and full-disk failures keep their own codes.
    pub(crate) fn migration(cause: rusqlite::Error) -> Self {
        if sqlite_code(&cause) == ErrorCode::DatabaseFailed {
            Self::Migration(cause)
        } else {
            Self::Sqlite(cause)
        }
    }
}

fn sqlite_code(error: &rusqlite::Error) -> ErrorCode {
    match error.sqlite_error_code() {
        Some(SqliteCode::DatabaseBusy | SqliteCode::DatabaseLocked) => {
            ErrorCode::TransactionConflict
        }
        Some(SqliteCode::DiskFull) => ErrorCode::DiskFull,
        _ => ErrorCode::DatabaseFailed,
    }
}

impl Coded for StorageError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Sqlite(error) => sqlite_code(error),
            Self::Migration(_) | Self::SchemaTooNew => ErrorCode::SchemaMigrationFailed,
            Self::Io(error) if error.kind() == io::ErrorKind::StorageFull => ErrorCode::DiskFull,
            Self::Io(_) => ErrorCode::DatabaseFailed,
            Self::Model(_) | Self::OutOfRange | Self::DanglingReference => {
                ErrorCode::StoredDataInvalid
            }
            Self::ProjectNotFound => ErrorCode::ProjectNotFound,
            Self::ProjectExists => ErrorCode::ProjectAlreadyRegistered,
            Self::TargetNotFound => ErrorCode::AnnotationTargetNotFound,
            Self::AnnotationInvalid => ErrorCode::AnnotationInvalid,
            Self::AnnotationNotFound => ErrorCode::AnnotationNotFound,
            Self::AlertNotFound => ErrorCode::AlertNotFound,
            Self::CriticalExists => ErrorCode::CriticalAlreadyMarked,
            Self::NotEnoughSpaceToCompact => ErrorCode::NotEnoughSpaceToCompact,
            Self::InstructionNotFound => ErrorCode::InstructionNotFound,
            Self::InstructionConflict => ErrorCode::InstructionConflict,
            Self::InstructionLimit { .. } => ErrorCode::InstructionTooMany,
            Self::GroupRule(code)
            | Self::EditorRule(code)
            | Self::ReleaseRule(code)
            | Self::ReviewRule(code)
            | Self::WorkRule(code) => *code,
        }
    }

    fn details(&self) -> Vec<ErrorDetail> {
        match self {
            Self::InstructionLimit { limit, held } => vec![
                ErrorDetail::new(DETAIL_LIMIT, &limit.to_string()),
                ErrorDetail::new(DETAIL_HELD, &held.to_string()),
            ],
            _ => Vec::new(),
        }
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code().description())
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sqlite(error) | Self::Migration(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Model(error) => Some(error),
            Self::SchemaTooNew
            | Self::OutOfRange
            | Self::DanglingReference
            | Self::ProjectNotFound
            | Self::ProjectExists
            | Self::TargetNotFound
            | Self::AnnotationInvalid
            | Self::AnnotationNotFound
            | Self::AlertNotFound
            | Self::CriticalExists
            | Self::NotEnoughSpaceToCompact
            | Self::InstructionNotFound
            | Self::InstructionConflict
            | Self::InstructionLimit { .. }
            | Self::GroupRule(_)
            | Self::EditorRule(_)
            | Self::ReleaseRule(_)
            | Self::ReviewRule(_)
            | Self::WorkRule(_) => None,
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ModelError> for StorageError {
    fn from(error: ModelError) -> Self {
        Self::Model(error)
    }
}

impl From<StorageError> for CodedError {
    fn from(error: StorageError) -> Self {
        Self::caused_by(error)
    }
}

/// Result of a storage operation.
pub(crate) type StorageResult<T> = Result<T, StorageError>;
