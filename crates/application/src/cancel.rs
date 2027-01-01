//! Cooperative cancellation of a scan (blueprint 7: cancellable at every stage boundary).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A flag that one side raises and the other side polls. Clones share the same flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
    /// The flag of the token this one follows: when it is raised, this token counts as cancelled.
    parent: Option<Arc<AtomicBool>>,
}

impl CancelToken {
    /// Creates a token that is not cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A token that is cancelled when `parent` is, and that can also be cancelled on its own
    /// without touching `parent`.
    #[must_use]
    pub fn child_of(parent: &Self) -> Self {
        Self {
            flag: Arc::default(),
            parent: Some(Arc::clone(&parent.flag)),
        }
    }

    /// Raises the flag for every clone of this token.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }

    /// Whether `cancel` has been called on any clone, or on the token this one follows.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
            || self
                .parent
                .as_ref()
                .is_some_and(|parent| parent.load(Ordering::Acquire))
    }
}

#[cfg(test)]
mod tests {
    use super::CancelToken;

    #[test]
    fn a_child_follows_its_parent_but_not_the_other_way() {
        let parent = CancelToken::new();
        let child = CancelToken::child_of(&parent);
        child.cancel();
        assert!(child.is_cancelled());
        assert!(!parent.is_cancelled(), "the child does not stop the parent");
        let second = CancelToken::child_of(&parent);
        parent.cancel();
        assert!(second.is_cancelled(), "the parent stops every child");
    }
}
