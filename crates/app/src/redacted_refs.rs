//! Masks secrets in the branch and tag of a scan before they go on (ADR 0263, blueprint S-01).
//!
//! Both names come from a foreign repository and are stored and shown, so a token that someone
//! put into a branch name must not travel with them.

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FetchedSource, SourceProvider, SubPlacement};
use codeskimr_domain::{ProjectSource, RefLabel, ScanRefs};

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

/// The label with every recognised secret masked; the label stays as it is if nothing is left.
fn masked(label: Option<RefLabel>) -> Option<RefLabel> {
    label.and_then(|name| RefLabel::new(redact(name.as_str())).ok())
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
