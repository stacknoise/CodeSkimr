//! Fixed values of this crate.

/// Language used when the requested one is unknown or lacks a message (blueprint 13, I18N-201).
pub const DEFAULT_LANGUAGE: &str = "en";

/// Attribute of an error message that is used instead of its value when the error carries details
/// (ADR 0296): `error-CFG-101 = ...` plus `.with-details = ...`.
pub const WITH_DETAILS_ATTRIBUTE: &str = "with-details";
