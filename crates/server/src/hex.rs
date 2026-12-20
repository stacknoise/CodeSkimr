//! Lower-case hexadecimal text of random bytes, kept in memory that is wiped on drop.

use zeroize::Zeroizing;

use crate::consts::{HEX_DIGIT_BITS, HEX_DIGITS_PER_BYTE, HEX_LOW_MASK, HEX_RADIX};

/// The hexadecimal digits of `bytes`, two per byte. The text is wiped when it is dropped, because
/// it is used for secrets.
pub(crate) fn encode(bytes: &[u8]) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(bytes.len() * HEX_DIGITS_PER_BYTE));
    for byte in bytes {
        text.extend(char::from_digit(
            u32::from(byte >> HEX_DIGIT_BITS),
            HEX_RADIX,
        ));
        text.extend(char::from_digit(u32::from(byte & HEX_LOW_MASK), HEX_RADIX));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn every_byte_gives_two_lower_case_digits() {
        assert_eq!(encode(&[0x00, 0x0f, 0xa5, 0xff]).as_str(), "000fa5ff");
        assert_eq!(encode(&[]).as_str(), "");
    }
}
