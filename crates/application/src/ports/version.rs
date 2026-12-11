//! Versions of external tools, read from their `--version` output.

use std::cmp::Ordering;
use std::fmt;

use codeskimr_domain::Ceiling;

use crate::consts::{
    DATE_MIN_DIGITS, DATE_SEPARATORS, FEATURE_BAND_SIZE, GO_VERSION_PREFIX, PRERELEASE_MARK,
    PRERELEASE_STAGES, VERSION_DECORATION, VERSION_SEPARATOR, VERSION_WORD,
};

/// The prerelease part of a version such as `-preview.1`: the stage (position in
/// `PRERELEASE_STAGES`, older first) and its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Prerelease {
    stage: usize,
    number: u32,
}

/// A version of up to three numbers and an optional prerelease part. Missing numbers are zero.
/// A prerelease is older than the release with the same numbers (ADR 0177).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToolVersion {
    major: u32,
    minor: u32,
    patch: u32,
    pre: Option<Prerelease>,
}

impl Ord for ToolVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        let key = |v: &Self| (v.major, v.minor, v.patch, v.pre.is_none(), v.pre);
        key(self).cmp(&key(other))
    }
}

impl PartialOrd for ToolVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl ToolVersion {
    /// Reads `text` such as `1.97.0`, `v20.11` or `17.0.9_2`: numbers separated by dots, each
    /// number counted up to its first non-digit; anything after the third number is ignored. It
    /// needs at least one dot, so that a date or an id is not taken for a version.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::read(text, true)
    }

    /// The first version in the output of a tool. Every word is tried in turn (`go1.24.7` of
    /// `go version` too: the prefix of Go is dropped); failing that, the
    /// word after `version` may be a single number, as in `openjdk version "21"`, which the JDK
    /// prints for the first release of a line (`17-ea` and `21` too).
    #[must_use]
    pub fn find_in(output: &str) -> Option<Self> {
        let word_version = |word: &str| {
            Self::parse(word).or_else(|| Self::parse(word.strip_prefix(GO_VERSION_PREFIX)?))
        };
        output
            .split_whitespace()
            .find_map(word_version)
            .or_else(|| {
                let mut words = output.split_whitespace();
                words.find(|word| word.eq_ignore_ascii_case(VERSION_WORD))?;
                let word = words.next()?;
                (!looks_like_date(word)).then(|| Self::read(word, false))?
            })
    }

    /// Whether `found` lies within what a project that names `self` lets through under `ceiling`.
    /// A version below `self` is not judged here (that is the minimum's business).
    #[must_use]
    pub fn allows(self, ceiling: Ceiling, found: Self) -> bool {
        let same_minor = found.major == self.major && found.minor == self.minor;
        let band = |version: Self| version.patch.checked_div(FEATURE_BAND_SIZE);
        match ceiling {
            Ceiling::Any => true,
            Ceiling::SameMajor => found.major == self.major,
            Ceiling::SameMinor => same_minor,
            Ceiling::SameBand => same_minor && band(found) == band(self),
            Ceiling::Exact => found <= self,
        }
    }

    /// Whether this is a prerelease (`9.0.100-preview.1`).
    #[must_use]
    pub const fn is_prerelease(self) -> bool {
        self.pre.is_some()
    }

    /// The version a project requires, from the text of a file such as `.nvmrc` or `global.json`.
    /// Unlike [`Self::parse`] a single number is enough (`20`). `None` if the text does not start
    /// with a number (`stable`, `lts/*`, `pypy3.10`, `>=8`): that asks for nothing comparable.
    #[must_use]
    pub fn parse_requirement(text: &str) -> Option<Self> {
        let trimmed = text.trim().trim_start_matches(VERSION_DECORATION);
        if !trimmed.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        Self::read(trimmed, false)
    }

    fn read(text: &str, needs_separator: bool) -> Option<Self> {
        let trimmed = text.trim_matches(VERSION_DECORATION);
        if needs_separator && !trimmed.contains(VERSION_SEPARATOR) {
            return None;
        }
        let mut numbers = trimmed.split(VERSION_SEPARATOR).map(leading_number);
        let major = numbers.next()??;
        let minor = numbers.next().flatten().unwrap_or_default();
        let patch = numbers.next().flatten().unwrap_or_default();
        Some(Self {
            major,
            minor,
            patch,
            pre: prerelease_of(trimmed),
        })
    }
}

/// The prerelease part after the first mark: `preview.1`, `rc.2`, `alpha` (number 0). A suffix
/// whose stage is not in `PRERELEASE_STAGES` (`ea`, a build id) is not a prerelease.
fn prerelease_of(text: &str) -> Option<Prerelease> {
    let (_, suffix) = text.split_once(PRERELEASE_MARK)?;
    let mut parts = suffix.split(VERSION_SEPARATOR);
    let name = parts.next()?;
    let stage = PRERELEASE_STAGES
        .iter()
        .position(|known| known.eq_ignore_ascii_case(name))?;
    let number = parts.next().and_then(leading_number).unwrap_or_default();
    Some(Prerelease { stage, number })
}

/// Whether a single word is a date or an id: digits, then a date separator and another digit, or
/// a very long number. The release of a JDK line (`17-ea`) is not.
fn looks_like_date(word: &str) -> bool {
    let trimmed = word.trim_matches(VERSION_DECORATION);
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let rest = trimmed.get(digits..).unwrap_or_default();
    let after_separator = rest
        .strip_prefix(DATE_SEPARATORS)
        .and_then(|tail| tail.chars().next());
    digits >= DATE_MIN_DIGITS || after_separator.is_some_and(|next| next.is_ascii_digit())
}

fn leading_number(part: &str) -> Option<u32> {
    let end = part
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(part.len());
    part.get(..end)?.parse().ok()
}

impl fmt::Display for ToolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = VERSION_SEPARATOR;
        write!(f, "{}{sep}{}{sep}{}", self.major, self.minor, self.patch)?;
        match self.pre {
            Some(pre) => {
                let name = PRERELEASE_STAGES
                    .get(pre.stage)
                    .copied()
                    .unwrap_or_default();
                write!(f, "{PRERELEASE_MARK}{name}{sep}{}", pre.number)
            }
            None => Ok(()),
        }
    }
}
