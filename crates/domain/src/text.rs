//! Reading the bytes of a source file as text (ADR 0214): UTF-8, UTF-16 with a byte order mark,
//! and Windows-1252 as the last resort. One decoder for the parser and for every screen that
//! shows code, so that a column means the same everywhere: bytes of the decoded UTF-8 text.

/// Byte order mark of UTF-8.
const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
/// Byte order mark of UTF-16, little endian.
const UTF16_LE_BOM: &[u8] = &[0xFF, 0xFE];
/// Byte order mark of UTF-16, big endian.
const UTF16_BE_BOM: &[u8] = &[0xFE, 0xFF];
/// Bytes of a UTF-16 unit.
const UTF16_UNIT_BYTES: usize = 2;
/// The first byte of Windows-1252 that differs from Latin-1.
const WINDOWS_1252_FIRST: u8 = 0x80;
/// The last byte of Windows-1252 that differs from Latin-1.
const WINDOWS_1252_LAST: u8 = 0x9F;
/// A byte that no text file holds.
const NUL: u8 = 0;

/// The characters of the bytes 0x80 to 0x9F in Windows-1252. Bytes it leaves undefined map to the
/// control character of the same value, as browsers do.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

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

/// The column in bytes of the decoded text for a column of the raw file, for a line read as
/// Windows-1252 (one raw byte per character). `None` if the column lies beyond the line.
#[must_use]
pub fn windows_1252_column(decoded_line: &str, raw_column: u32) -> Option<u32> {
    let wanted = usize::try_from(raw_column).ok()?;
    let mut chars = decoded_line.chars();
    let mut bytes = 0_usize;
    for _ in 0..wanted {
        bytes += chars.next()?.len_utf8();
    }
    u32::try_from(bytes).ok()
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

    #[test]
    fn a_raw_column_becomes_the_column_of_the_decoded_text() {
        assert_eq!(windows_1252_column("é x", 0), Some(0));
        assert_eq!(windows_1252_column("é x", 2), Some(3));
        assert_eq!(windows_1252_column("é x", 3), Some(4));
        assert_eq!(windows_1252_column("é x", 4), None);
    }
}
