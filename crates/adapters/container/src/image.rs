//! The reference of an image: only a digest, never a tag (ADR 0138, point 3).

use crate::consts::{
    DIGEST_HEX_LEN, DIGEST_SEPARATOR, IMAGE_ERROR_BAD_DIGEST, IMAGE_ERROR_BAD_NAME,
    IMAGE_ERROR_NOT_PINNED, SHA256_PREFIX,
};

/// Why a text is not an image reference that may be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImageError {
    /// There is no `@sha256:<digest>` at the end: a tag would let the engine pull another image.
    #[error("{}", IMAGE_ERROR_NOT_PINNED)]
    NotPinned,
    /// The digest is not 64 hexadecimal characters.
    #[error("{}", IMAGE_ERROR_BAD_DIGEST)]
    BadDigest,
    /// The name before the digest is empty or holds a character that is not allowed.
    #[error("{}", IMAGE_ERROR_BAD_NAME)]
    BadName,
}

/// An image that is named by its digest, such as `ghcr.io/scip-code/scip-java@sha256:…`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef(String);

impl ImageRef {
    /// Checks `text` and keeps it. Anything but `name@sha256:<64 hex>` is refused, so a run
    /// never names an image by a tag and the engine has nothing to pull.
    ///
    /// # Errors
    /// [`ImageError`] when the text is not such a reference.
    pub fn parse(text: &str) -> Result<Self, ImageError> {
        let (name, digest) = text
            .split_once(DIGEST_SEPARATOR)
            .ok_or(ImageError::NotPinned)?;
        let hex = digest
            .strip_prefix(SHA256_PREFIX)
            .ok_or(ImageError::NotPinned)?;
        if hex.len() != DIGEST_HEX_LEN || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ImageError::BadDigest);
        }
        if !valid_name(name) {
            return Err(ImageError::BadName);
        }
        Ok(Self(text.to_owned()))
    }

    /// The reference as the engine takes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn valid_name(name: &str) -> bool {
    let starts_well = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric());
    starts_well
        && !name.contains(crate::consts::PARENT_SEGMENT)
        && name.chars().all(|c| {
            c.is_ascii_lowercase()
                || c.is_ascii_digit()
                || crate::consts::IMAGE_NAME_PUNCTUATION.contains(c)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = "ad989c1152c1e7ff0d307f1bbed4ecda03604ca3e60a044297eac10a66c1c51b";

    #[test]
    fn the_image_of_the_egress_proxy_is_named_by_a_digest() {
        let image = ImageRef::parse(crate::consts::EGRESS_PROXY_IMAGE).unwrap();
        assert!(
            image
                .as_str()
                .starts_with("ghcr.io/stacknoise/codeskimr-egress@sha256:")
        );
    }

    #[test]
    fn a_digest_reference_is_accepted() {
        let text = format!("ghcr.io/scip-code/scip-java@sha256:{HEX}");
        assert_eq!(ImageRef::parse(&text).unwrap().as_str(), text);
    }

    #[test]
    fn a_tag_or_a_name_alone_is_refused() {
        assert_eq!(
            ImageRef::parse("ghcr.io/scip-code/scip-java:latest"),
            Err(ImageError::NotPinned)
        );
        assert_eq!(ImageRef::parse("scip-java"), Err(ImageError::NotPinned));
        let tag_and_digest = format!("scip-java:latest@sha256:{HEX}");
        assert_eq!(ImageRef::parse(&tag_and_digest), Err(ImageError::BadName));
    }

    #[test]
    fn another_algorithm_or_a_short_digest_is_refused() {
        assert_eq!(
            ImageRef::parse(&format!("a/b@sha512:{HEX}")),
            Err(ImageError::NotPinned)
        );
        assert_eq!(
            ImageRef::parse("a/b@sha256:abc"),
            Err(ImageError::BadDigest)
        );
        let not_hex = "g".repeat(64);
        assert_eq!(
            ImageRef::parse(&format!("a/b@sha256:{not_hex}")),
            Err(ImageError::BadDigest)
        );
    }

    #[test]
    fn an_option_or_a_path_trick_is_no_name() {
        for name in ["-v/x", "a b", "a/b;c", "", "A/B", "a/../b"] {
            let result = ImageRef::parse(&format!("{name}@sha256:{HEX}"));
            assert_eq!(result, Err(ImageError::BadName), "{name}");
        }
    }
}
