//! Masks secrets in the branch and tag of a scan before they go on (ADR 0263, blueprint S-01).
//!
//! Both names come from a foreign repository and are stored and shown, so a token that someone
//! put into a branch name must not travel with them.

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FetchedSource, SourceProvider, SubPlacement};
use codeskimr_domain::{ProjectSource, RefLabel, ScanRefs};

use crate::consts::MAX_REF_LABEL_CHARS;
use crate::redact::redact;

/// A source provider whose answers carry names without secrets.
pub struct RedactedRefs<P> {
    inner: P,
}

impl<P> RedactedRefs<P> {
    /// Wraps `inner`.
    #[must_use]
    pub fn new(inner: P) -> Self {
        Self { inner }
    }
}

/// The label with every recognised secret masked first and then cut to its length, so that no
/// secret is cut in half; `None` if nothing is left.
fn masked(label: Option<RefLabel>) -> Option<RefLabel> {
    label.and_then(|name| {
        let masked: String = redact(name.as_str())
            .chars()
            .take(MAX_REF_LABEL_CHARS)
            .collect();
        RefLabel::new(masked).ok()
    })
}

fn cleaned(mut fetched: FetchedSource) -> FetchedSource {
    fetched.refs = ScanRefs {
        branch: masked(fetched.refs.branch),
        tag: masked(fetched.refs.tag),
    };
    fetched
}

impl<P: SourceProvider> SourceProvider for RedactedRefs<P> {
    fn fetch(
        &self,
        source: &ProjectSource,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError> {
        self.inner.fetch(source, cancel).map(cleaned)
    }

    fn fetch_placed(
        &self,
        source: &ProjectSource,
        placed: &SubPlacement,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError> {
        self.inner.fetch_placed(source, placed, cancel).map(cleaned)
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_application::ports::SourceHold;
    use codeskimr_domain::FolderPath;

    use super::*;

    struct Fixed(ScanRefs);

    impl SourceProvider for Fixed {
        fn fetch(&self, _: &ProjectSource, _: &CancelToken) -> Result<FetchedSource, CodedError> {
            Ok(FetchedSource {
                root: FolderPath::new("/tmp").unwrap(),
                commit: None,
                refs: self.0.clone(),
                hold: SourceHold::default(),
            })
        }
    }

    const CANARY_TOKEN: &str = "ghp_CANARYaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn a_token_at_the_place_where_the_name_is_cut_is_masked_whole() {
        let name = format!("{}{CANARY_TOKEN}", "a".repeat(MAX_REF_LABEL_CHARS - 8));
        let refs = ScanRefs {
            branch: RefLabel::new(name).ok(),
            tag: None,
        };
        let source = ProjectSource::Folder(FolderPath::new("/tmp").unwrap());
        let fetched = RedactedRefs::new(Fixed(refs))
            .fetch(&source, &CancelToken::new())
            .unwrap();
        let kept = fetched.refs.branch.unwrap();
        assert!(!kept.as_str().contains("ghp_"), "{kept}");
        assert!(kept.as_str().chars().count() <= MAX_REF_LABEL_CHARS);
    }

    #[test]
    fn a_token_in_a_branch_or_tag_name_is_masked() {
        let refs = ScanRefs {
            branch: RefLabel::new(format!("fix-{CANARY_TOKEN}")).ok(),
            tag: RefLabel::new("v1.0").ok(),
        };
        let source = ProjectSource::Folder(FolderPath::new("/tmp").unwrap());
        let fetched = RedactedRefs::new(Fixed(refs))
            .fetch(&source, &CancelToken::new())
            .unwrap();
        assert!(!fetched.refs.branch.unwrap().as_str().contains("CANARY"));
        assert_eq!(fetched.refs.tag.unwrap().as_str(), "v1.0");
    }
}
