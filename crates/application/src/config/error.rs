//! Errors of the configuration (error group `CFG`, blueprint section 11).

use codeskimr_codes::{
    Coded, DETAIL_LAYER, DETAIL_NAMESPACE, DETAIL_OTHER_LAYER, ErrorCode, ErrorDetail,
};

/// Which layer of the override chain a problem comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerSource {
    /// `config/default.toml`, embedded in the binary.
    Default,
    /// The user config file.
    User,
    /// The settings the UI saved in the data folder (ADR 0103); between the user file and the
    /// project file.
    Ui,
    /// `.codeskimr.toml` in the repository.
    Project,
    /// Command line flags.
    Cli,
}

/// Why a value was rejected. Typed so that the texts live in the Fluent files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    /// The value must be greater than zero.
    MustBePositive,
    /// The value must be below the named other key.
    MustBeBelow(&'static str),
    /// The value must be above the named other key.
    MustBeAbove(&'static str),
    /// The value must not be below the named other key.
    MustNotBeBelow(&'static str),
    /// The value must not exceed the named other key.
    MustNotExceed(&'static str),
    /// The value must be at least this much.
    MustReach(u32),
    /// The value must not be more than this.
    MustNotPass(u64),
    /// The value must lie between 0 and 1.
    MustBeShare,
    /// The value must lie between 0 and 100.
    MustBePercent,
    /// The list must not be empty.
    MustNotBeEmpty,
    /// The entry must be a single folder name, not a path or an empty text.
    MustBeFolderName,
    /// The text must be a URL scheme: a letter, then letters, digits, `+`, `-` or `.`.
    MustBeUrlScheme,
    /// The scheme runs code or reads local files in a browser and is never an editor scheme.
    MustNotRunCode,
    /// The template must start with one of the allowed schemes.
    MustUseAllowedScheme(&'static str),
    /// The template must contain the placeholder for the file path.
    MustContainPath,
    /// A layer needs a valid name that no other layer has, and at least one valid namespace.
    MustBeLayerRule,
    /// An entry of the exception list needs a reason and at least one path or symbol pattern.
    MustBeUnusedIgnore,
    /// An architecture rule needs valid prefixes: a `forbid` rule two that do not contain each
    /// other, a `public_api` rule a module and an inside below it.
    MustBeArchitectureRule,
    /// A bridge rule needs a name that no other has, a contract and two sides that each name at
    /// least one condition.
    MustBeBridgeRule,
    /// An entry of `conventions.disabled_rules` must be the code of a convention rule that the
    /// project can switch off.
    MustBeCheckRule,
    /// An entry of `conventions.test_patterns` must be a valid glob.
    MustBeGlob,
    /// An entry of `conventions.exempt_calls` must be a name, optionally with one `*` at its end.
    MustBeCallName,
    /// An entry of `conventions.allowed_numbers` must be a number: digits with an optional point
    /// and an optional minus sign in front.
    MustBeNumber,
    /// The text must be `auto` or the id of a language: lower-case letters, digits, `+`, `-`,
    /// `_`.
    MustBeLanguageId,
    /// `conventions` must be a table.
    MustBeConventionsTable,
    /// The entry must be a file below the project folder: relative, with `/` as separator, no
    /// `.` or `..` part, and a name that ends in `.json`.
    MustBeProjectFile,
    /// The entry must be an absolute folder below a drive or the root, not the root itself, with
    /// no `..` part and no control character.
    MustBeFolderRoot,
}

/// Errors that loading or validating the configuration can produce.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A layer is not valid TOML.
    #[error("{}", ErrorCode::ConfigParseFailed.description())]
    ParseFailed {
        /// The layer that failed.
        source_layer: LayerSource,
        /// The parser error.
        #[source]
        cause: toml::de::Error,
    },
    /// A layer sets a key that does not exist.
    #[error("{}", ErrorCode::ConfigUnknownKey.description())]
    UnknownKey {
        /// The layer that failed.
        source_layer: LayerSource,
        /// Dotted path of the unknown key.
        key: String,
    },
    /// The merged configuration has a value of the wrong type.
    #[error("{}", ErrorCode::ConfigInvalidValue.description())]
    WrongType {
        /// The deserialiser error.
        #[source]
        cause: toml::de::Error,
    },
    /// The layers are written as an inline array, which the editor cannot replace.
    #[error("{}", ErrorCode::LayersNotReplaceable.description())]
    LayersInline,
    /// A value is outside its allowed range.
    #[error("{}", ErrorCode::ConfigInvalidValue.description())]
    OutOfRange {
        /// Dotted path of the key.
        key: &'static str,
        /// The rule that was broken.
        violation: Violation,
    },
    /// Two layers list the same namespace (CFG-101, ADR 0281, ADR 0296).
    #[error("{}", ErrorCode::ConfigInvalidValue.description())]
    SharedNamespace {
        /// The namespace, as the second layer (`other_layer`) lists it.
        namespace: String,
        /// The layer that lists it first.
        layer: String,
        /// The other layer that lists it.
        other_layer: String,
    },
}

impl Coded for ConfigError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::ParseFailed { .. } => ErrorCode::ConfigParseFailed,
            Self::UnknownKey { .. } => ErrorCode::ConfigUnknownKey,
            Self::LayersInline => ErrorCode::LayersNotReplaceable,
            Self::WrongType { .. } | Self::OutOfRange { .. } | Self::SharedNamespace { .. } => {
                ErrorCode::ConfigInvalidValue
            }
        }
    }

    fn details(&self) -> Vec<ErrorDetail> {
        match self {
            Self::SharedNamespace {
                namespace,
                layer,
                other_layer,
            } => vec![
                ErrorDetail::new(DETAIL_NAMESPACE, namespace),
                ErrorDetail::new(DETAIL_LAYER, layer),
                ErrorDetail::new(DETAIL_OTHER_LAYER, other_layer),
            ],
            _ => Vec::new(),
        }
    }
}
