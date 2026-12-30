//! The pattern of the branches that are followed as work (ADR 0315).

use crate::ModelError;
use crate::consts::{
    BRANCH_PATTERN_EXTRA, BRANCH_PATTERN_FORBIDDEN, BRANCH_PATTERN_NO_END, BRANCH_PATTERN_NO_START,
    BRANCH_PATTERN_WILDCARD, MAX_BRANCH_PATTERN_CHARS,
};

/// A plain glob over the names of branches, for example `claude/*`. The only special character
/// is `*` (any run of characters); the rest is restricted to letters, digits and `. _ - /` and to
/// what a reference name allows, so a pattern can never form a hostile reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BranchPattern(String);

impl BranchPattern {
    /// Creates the pattern.
    ///
    /// # Errors
    /// [`ModelError::EmptyText`], [`ModelError::TooLong`] or [`ModelError::Inconsistent`] for a
    /// character, a start, an end or a part that a reference name does not allow.
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        let text = value.as_ref().trim();
        if text.is_empty() {
            return Err(ModelError::EmptyText);
        }
        if text.chars().count() > MAX_BRANCH_PATTERN_CHARS {
            return Err(ModelError::TooLong);
        }
        let allowed = |c: char| {
            c.is_ascii_alphanumeric()
                || c == BRANCH_PATTERN_WILDCARD
                || BRANCH_PATTERN_EXTRA.contains(&c)
        };
        let bad_edge = text.starts_with(BRANCH_PATTERN_NO_START)
            || text.ends_with(BRANCH_PATTERN_NO_END)
            || BRANCH_PATTERN_FORBIDDEN
                .iter()
                .any(|part| text.contains(part));
        if !text.chars().all(allowed) || bad_edge {
            return Err(ModelError::Inconsistent);
        }
        Ok(Self(text.to_owned()))
    }

    /// The pattern.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `name` matches. Runs in time linear to the product of the lengths at most, without
    /// backtracking blow-up, however many wildcards the pattern holds.
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        let pattern: Vec<char> = self.0.chars().collect();
        let text: Vec<char> = name.chars().collect();
        let (mut p, mut t) = (0, 0);
        let mut resume: Option<(usize, usize)> = None;
        while let Some(&current) = text.get(t) {
            match pattern.get(p) {
                Some(&BRANCH_PATTERN_WILDCARD) => {
                    resume = Some((p, t));
                    p += 1;
                }
                Some(&expected) if expected == current => {
                    p += 1;
                    t += 1;
                }
                _ => {
                    let Some((star, at)) = resume else {
                        return false;
                    };
                    resume = Some((star, at + 1));
                    p = star + 1;
                    t = at + 1;
                }
            }
        }
        pattern
            .iter()
            .skip(p)
            .all(|c| *c == BRANCH_PATTERN_WILDCARD)
    }
}

#[cfg(test)]
#[path = "work_pattern_tests.rs"]
mod tests;
