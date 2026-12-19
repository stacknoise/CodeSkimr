//! The three states of a field of a change that a caller may leave out, clear or set.

use codeskimr_application::annotations::Field;
use serde::{Deserialize, Deserializer};

/// A field that may be left out (keep), `null` (clear) or given (set).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Nullable<T> {
    /// The key is missing: the stored value stays.
    #[default]
    Keep,
    /// The value is `null`: the stored value is removed.
    Clear,
    /// A new value.
    Set(T),
}

impl<T> Nullable<T> {
    /// The change of the application layer this asks for, with the value converted.
    pub fn into_field<U>(self, convert: impl FnOnce(T) -> U) -> Field<U> {
        match self {
            Self::Keep => Field::Keep,
            Self::Clear => Field::Clear,
            Self::Set(value) => Field::Set(convert(value)),
        }
    }
}

/// Reads a key that is present as `Clear` for `null` and `Set` for a value; a key that is missing
/// takes the default, `Keep`.
///
/// # Errors
/// The error of the deserializer for a value that is not a `T`.
pub fn nullable<'de, D, T>(deserializer: D) -> Result<Nullable<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.map_or(Nullable::Clear, Nullable::Set))
}
