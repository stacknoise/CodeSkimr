//! Reading the bytes of a source file as text (ADR 0214): UTF-8, UTF-16 with a byte order mark,
//! and Windows-1252 as the last resort. One decoder for the parser and for every screen that
//! shows code, so that a column means the same everywhere: bytes of the decoded UTF-8 text.

use crate::consts::{
    NUL, UTF8_BOM, UTF16_BE_BOM, UTF16_LE_BOM, UTF16_UNIT_BYTES, WINDOWS_1252_FIRST,
    WINDOWS_1252_HIGH, WINDOWS_1252_LAST,
};

/// How the bytes of a file were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    /// UTF-8, with or without a byte order mark.
    Utf8,
    /// UTF-16 with a byte order mark.
    Utf16,
    /// Windows-1252: the fallback for a file that is neither of the above.
    Windows1252,
}

/// A file read as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedText {
    /// The text, in UTF-8.
    pub text: String,
    /// How the bytes were read.
    pub encoding: TextEncoding,
}

/// Reads `bytes` as text: UTF-8 (a BOM is dropped), UTF-16 with a BOM, else Windows-1252 if there
/// is no NUL byte. `None` for bytes that are text in none of these (probably binary).
#[must_use]
pub fn decode_source(bytes: &[u8]) -> Option<DecodedText> {
    if let Some(rest) = bytes.strip_prefix(UTF16_LE_BOM) {
        return decode_utf16(rest, u16::from_le_bytes);
    }
    if let Some(rest) = bytes.strip_prefix(UTF16_BE_BOM) {
        return decode_utf16(rest, u16::from_be_bytes);
    }
    let body = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(body) {
        return Some(DecodedText {
            text: text.to_owned(),
            encoding: TextEncoding::Utf8,
        });
    }
    (!body.contains(&NUL)).then(|| DecodedText {
        text: body.iter().map(|byte| windows_1252(*byte)).collect(),
        encoding: TextEncoding::Windows1252,
    })
}

fn windows_1252(byte: u8) -> char {
    let place = usize::from(byte.wrapping_sub(WINDOWS_1252_FIRST));
    match WINDOWS_1252_HIGH.get(place) {
        Some(mapped) if byte <= WINDOWS_1252_LAST => *mapped,
        _ => char::from(byte),
    }
}

fn decode_utf16(bytes: &[u8], unit: fn([u8; UTF16_UNIT_BYTES]) -> u16) -> Option<DecodedText> {
    let mut units = Vec::with_capacity(bytes.len() / UTF16_UNIT_BYTES);
    for pair in bytes.chunks(UTF16_UNIT_BYTES) {
        units.push(unit(pair.try_into().ok()?));
    }
    Some(DecodedText {
        text: String::from_utf16(&units).ok()?,
        encoding: TextEncoding::Utf16,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_with_and_without_bom_is_read_as_it_is() {
        let plain = decode_source("café".as_bytes()).unwrap();
        assert_eq!(plain.text, "café");
        assert_eq!(plain.encoding, TextEncoding::Utf8);
        let marked = decode_source(&[&[0xEF, 0xBB, 0xBF][..], b"x"].concat()).unwrap();
        assert_eq!(marked.text, "x");
    }

    #[test]
    fn utf16_with_a_bom_is_read_in_both_orders() {
        let little = decode_source(&[0xFF, 0xFE, b'h', 0, b'i', 0]).unwrap();
        let big = decode_source(&[0xFE, 0xFF, 0, b'h', 0, b'i']).unwrap();
        assert_eq!(
            (little.text.as_str(), little.encoding),
            ("hi", TextEncoding::Utf16)
        );
        assert_eq!(big.text, "hi");
        assert!(decode_source(&[0xFF, 0xFE, b'h']).is_none());
    }

    #[test]
    fn windows_1252_is_the_fallback_and_maps_the_high_range() {
        let read = decode_source(&[b'c', b'a', b'f', 0xE9, b' ', 0x80, 0x93, 0x81]).unwrap();
        assert_eq!(read.text, "café €\u{201C}\u{81}");
        assert_eq!(read.encoding, TextEncoding::Windows1252);
    }

    #[test]
    fn bytes_with_a_nul_that_are_no_utf8_are_not_text() {
        assert!(decode_source(&[0xE9, 0x00, 0x41]).is_none());
    }
}
