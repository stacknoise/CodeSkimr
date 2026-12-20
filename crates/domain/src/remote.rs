//! The normalised remote address of a Git repository (ADR 0261, decision 5): the form that the
//! editor extension and the core compare to find the project of a working copy. It has no scheme,
//! no credentials, no port, no `.git` and no case, so `https://u:p@GitHub.com/A/B.git`, the scp form
//! `git@github.com:a/b` and `ssh://git@github.com:22/a/b/` all give `github.com/a/b`.

use crate::consts::{
    REMOTE_GIT_SUFFIX, REMOTE_NO_PATH, REMOTE_PATH_SEPARATOR, REMOTE_PORT_SEPARATOR,
    URL_AUTHORITY_END, URL_SCHEME_MARKER, URL_USERINFO_END,
};
use crate::secret_url::without_userinfo;

/// The normalised remote of `address`: credentials, scheme, port and a trailing `.git` or `/` are
/// removed and the case is folded. Text that is no address comes back folded and trimmed, never as
/// an error: a project whose address is odd is simply not found by a working copy.
#[must_use]
pub fn normalised_remote(address: &str) -> String {
    let address = without_userinfo(address.trim());
    let (host, path) = match address.split_once(URL_SCHEME_MARKER) {
        Some((_, rest)) => split_authority(rest),
        None => split_scp(&address),
    };
    let host = host
        .rsplit(URL_USERINFO_END)
        .next()
        .unwrap_or_default()
        .split(REMOTE_PORT_SEPARATOR)
        .next()
        .unwrap_or_default();
    let mut joined = String::from(host);
    joined.push(REMOTE_PATH_SEPARATOR);
    joined.push_str(path.trim_matches(REMOTE_PATH_SEPARATOR));
    let joined = joined
        .trim_end_matches(REMOTE_PATH_SEPARATOR)
        .to_lowercase();
    let without_suffix = joined.strip_suffix(REMOTE_GIT_SUFFIX).unwrap_or(&joined);
    without_suffix
        .trim_end_matches(REMOTE_PATH_SEPARATOR)
        .to_owned()
}

/// The authority and the path of what follows `scheme://`.
fn split_authority(rest: &str) -> (&str, &str) {
    let end = rest.find(URL_AUTHORITY_END).unwrap_or(rest.len());
    rest.split_at(end)
}

/// The host and the path of an scp-style address (`git@host:path`); text without a colon is all
/// host.
fn split_scp(address: &str) -> (&str, &str) {
    address
        .split_once(REMOTE_PORT_SEPARATOR)
        .unwrap_or((address, REMOTE_NO_PATH))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_one_repository_gives_one_remote() {
        for address in [
            "https://github.com/Stacknoise/CodeSkimr.git",
            "https://user:secret@GitHub.com/stacknoise/codeskimr",
            "https://x-token@github.com/stacknoise/codeskimr/",
            "git@github.com:stacknoise/codeskimr.git",
            "ssh://git@github.com:22/stacknoise/codeskimr.git",
            "  http://github.com/stacknoise/codeskimr.GIT  ",
        ] {
            assert_eq!(
                normalised_remote(address),
                "github.com/stacknoise/codeskimr"
            );
        }
    }

    #[test]
    fn a_host_without_a_path_stays_a_host() {
        assert_eq!(normalised_remote("https://Example.org"), "example.org");
        assert_eq!(normalised_remote("example.org"), "example.org");
    }

    #[test]
    fn nothing_of_the_credentials_is_left() {
        let remote = normalised_remote("https://user:pa55word@host.example/a/b.git");
        assert!(!remote.contains("pa55word") && !remote.contains("user"));
    }
}
