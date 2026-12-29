//! Tree-sitter parsing and the language-pack interpreter.
//!
//! [`TreeSitterAnalyzer`] implements the `FileAnalyzer` port: it parses one file, runs the queries
//! of the matching language pack (blueprint 8.1) and returns symbols, unresolved occurrences and
//! the lines of code. The syntax tree stays inside this crate (ADR 0013).
//!
//! # Query vocabulary
//!
//! `symbols.scm` marks a whole declaration with `@symbol.<kind>` (a symbol kind label such as
//! `class` or `enum_member`) and its simple name with `@name`. Optional captures: `@visibility`,
//! `@static`, `@doc` (repeatable) and `@signature`. `references.scm` marks an occurrence with
//! `@reference.<kind>` (a reference kind label); the target is the `@name` capture if present,
//! otherwise the marked node.
//!
//! Further captures of `symbols.scm`: `@modifier` (repeatable; every modifier keyword, the pack
//! decides in `language.toml` which ones set visibility, `static_keywords` or a kind through
//! `modifier_kinds`) and `@scope_end` (the node whose end closes the scope of a declaration that
//! does not enclose its members, such as a file-scoped namespace). Several matches of one
//! declaration are merged, so a query may repeat captures freely. `language.toml` may set
//! `doc_summary` tags to keep only the summary of a documentation comment and
//! `visibility.parent_defaults` for the visibility of declarations without a keyword.

mod allowed_literals;
mod analyzer;
mod annotation_macro;
mod argument_range;
mod blanking;
mod captures;
mod conditional_directives;
mod consts;
mod content_hash;
mod digest;
mod encoding;
mod entry_points;
mod error;
mod exempt_calls;
mod export_macro;
mod fast_hash;
mod fingerprints;
mod flow;
mod function_export_macro;
mod function_type_annotation;
mod generics;
mod grammar;
mod highlight;
mod import_filter;
mod indexer;
mod lines;
mod location;
mod macro_line;
mod manifest;
#[cfg(test)]
mod manifest_signature_tests;
mod markup;
mod metrics;
mod modules;
#[cfg(test)]
mod modules_tests;
mod null_conditional;
mod pack;
mod package;
mod packs;
mod pattern_languages;
mod references;
mod scopes;
mod signature_languages;
mod symbols;
mod syntax_problems;
mod test_code;
mod tools;
mod value_names;
mod visibility;
mod workspace;

pub use analyzer::TreeSitterAnalyzer;
pub use digest::Blake3Digest;
pub use error::ParsingError;
pub use flow::TreeSitterFlowReader;
pub use highlight::TreeSitterHighlighter;
pub use manifest::Tier;
pub use pack::LanguagePack;
pub use packs::{LanguagePacks, PackSummary, tiers};
pub use pattern_languages::PackPatternLanguages;
pub use signature_languages::PackSignatureLanguages;
pub use tools::PackTools;
