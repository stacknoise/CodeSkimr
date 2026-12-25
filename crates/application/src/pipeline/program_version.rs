//! Which of two program versions is newer (`2.0.0-rc.8` against `2.0.0-rc.10`), so that an older
//! version does not write over a project that a newer one scanned (`STO-303`).

use std::cmp::Ordering;

use crate::consts::{
    VERSION_CORE_SEPARATOR, VERSION_PRE_RELEASE_SEPARATOR, VERSION_PRE_RELEASE_SPLIT,
};

/// The parts of a version: the numbers before the first `-` and the segments after it.
struct Parsed<'a> {
    core: Vec<u64>,
    pre_release: Vec<&'a str>,
}

fn parse(version: &str) -> Option<Parsed<'_>> {
    let (core, pre) = version
        .split_once(VERSION_PRE_RELEASE_SEPARATOR)
        .map_or((version, None), |(core, pre)| (core, Some(pre)));
    let numbers: Option<Vec<u64>> = core
        .split(VERSION_CORE_SEPARATOR)
        .map(|part| part.parse().ok())
        .collect();
    Some(Parsed {
        core: numbers?,
        pre_release: pre.map_or_else(Vec::new, |text| {
            text.split(VERSION_PRE_RELEASE_SPLIT).collect()
        }),
    })
}

/// Segment by segment: a number is smaller than a word, numbers compare as numbers.
fn compare_segment(left: &str, right: &str) -> Ordering {
    match (left.parse::<u64>(), right.parse::<u64>()) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => left.cmp(right),
    }
}

fn compare_pre_release(left: &[&str], right: &[&str]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => left
            .iter()
            .zip(right)
            .map(|(a, b)| compare_segment(a, b))
            .find(|order| order.is_ne())
            .unwrap_or_else(|| left.len().cmp(&right.len())),
    }
}

/// Whether `stored` names a newer version than `own`; a text that is no version is not newer.
pub(crate) fn is_newer(stored: &str, own: &str) -> bool {
    let (Some(stored), Some(own)) = (parse(stored), parse(own)) else {
        return false;
    };
    stored
        .core
        .cmp(&own.core)
        .then_with(|| compare_pre_release(&stored.pre_release, &own.pre_release))
        .is_gt()
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn versions_are_ordered_like_semantic_versions() {
        assert!(is_newer("2.0.0-rc.8", "2.0.0-rc.7"));
        assert!(is_newer("2.0.0-rc.10", "2.0.0-rc.9"));
        assert!(is_newer("2.0.0", "2.0.0-rc.99"));
        assert!(is_newer("2.1.0-rc.1", "2.0.9"));
        assert!(is_newer("2.0.0-rc.1", "2.0.0-beta"));
        assert!(is_newer("2.0.0-rc.1.1", "2.0.0-rc.1"));
        assert!(!is_newer("2.0.0-rc.7", "2.0.0-rc.8"));
        assert!(!is_newer("2.0.0-rc.8", "2.0.0-rc.8"));
        assert!(!is_newer("1.0.0", "2.0.0-rc.1"));
    }

    #[test]
    fn a_text_that_is_no_version_is_never_newer() {
        assert!(!is_newer("dev", "2.0.0"));
        assert!(!is_newer("2.0.0", "dev"));
        assert!(!is_newer("", "2.0.0"));
    }
}
