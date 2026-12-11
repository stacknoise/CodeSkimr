//! Decoding of file bytes into text (UTF-8, UTF-16 with BOM, Windows-1252 as fallback, ADR 0214).

use codeskimr_domain::{DecodedText, decode_source};

use crate::error::ParsingError;

/// Decodes `bytes` into text.
///
/// # Errors
/// [`ParsingError::EncodingUnsupported`] if the bytes are text in none of the supported encodings.
pub fn decode(bytes: &[u8]) -> Result<DecodedText, ParsingError> {
    decode_source(bytes).ok_or(ParsingError::EncodingUnsupported)
}
