//! What counts as a ticket in a commit subject, and where a ticket number leads (ADR 0263,
//! point 9 and 12 h).
//!
//! A project may set its own patterns. They run on a linear-time engine with a size limit, so a
//! pattern from the settings cannot make a read slow. The program never calls a tracker: the link
//! template only builds an address, and the user interface does it.

use regex::{Regex, RegexBuilder};

use crate::consts::{
    MAX_TICKET_CHARS, MAX_TICKET_LINK_CHARS, MAX_TICKET_PATTERN_CHARS, MAX_TICKET_PATTERNS,
    MAX_TICKETS_PER_COMMIT, TICKET_LINK_HOST_END, TICKET_LINK_PLACEHOLDER, TICKET_LINK_SCHEMES,
    TICKET_LINK_USERINFO, TICKET_PATTERN_SIZE_LIMIT,
};
use crate::git_changes::tickets_in;

/// The patterns that find the tickets of a commit subject.
///
/// Without a pattern of the project the built-in rule applies: `#123` and `KEY-123`.
#[derive(Debug, Clone, Default)]
pub struct TicketRules {
    patterns: Vec<Regex>,
}

impl TicketRules {
    /// The rules of the sources of the patterns; `None` if there are too many, one is too long,
    /// blank, does not compile or is too big for the engine's size limit.
    #[must_use]
    pub fn compile(sources: &[String]) -> Option<Self> {
        if sources.len() > MAX_TICKET_PATTERNS {
            return None;
        }
        let patterns = sources
            .iter()
            .map(|source| compiled(source))
            .collect::<Option<Vec<_>>>()?;
        Some(Self { patterns })
    }

    /// The tickets of a subject, each once, in the order they stand, at most
    /// `MAX_TICKETS_PER_COMMIT`. A match with a group gives the text of the first group, any other
    /// match its whole text.
    #[must_use]
    pub fn tickets(&self, subject: &str) -> Vec<String> {
        if self.patterns.is_empty() {
            return tickets_in(subject);
        }
        let mut found: Vec<String> = Vec::new();
        for pattern in &self.patterns {
            for captures in pattern.captures_iter(subject) {
                let text = captures.get(1).or_else(|| captures.get(0));
                let ticket = text.map(|matched| matched.as_str()).unwrap_or_default();
                let fits = !ticket.is_empty()
                    && ticket.chars().count() <= MAX_TICKET_CHARS
                    && !ticket.chars().any(|c| c.is_whitespace() || c.is_control());
                if fits && !found.iter().any(|known| known == ticket) {
                    found.push(ticket.to_owned());
                }
            }
        }
        found.truncate(MAX_TICKETS_PER_COMMIT);
        found
    }
}

fn compiled(source: &str) -> Option<Regex> {
    let one_line = !source.chars().any(char::is_control);
    let usable =
        one_line && !source.trim().is_empty() && source.chars().count() <= MAX_TICKET_PATTERN_CHARS;
    if !usable {
        return None;
    }
    RegexBuilder::new(source)
        .size_limit(TICKET_PATTERN_SIZE_LIMIT)
        .dfa_size_limit(TICKET_PATTERN_SIZE_LIMIT)
        .build()
        .ok()
}

/// What a project chose for its tickets: the patterns and the template of the link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitTicketSettings {
    /// The patterns, at most `MAX_TICKET_PATTERNS`; none means the built-in rule.
    pub patterns: Vec<String>,
    /// The template of the link with `{id}` for the ticket; empty means no link.
    pub link: String,
}

impl GitTicketSettings {
    /// The rules of the patterns; `None` if the settings are not valid.
    #[must_use]
    pub fn rules(&self) -> Option<TicketRules> {
        link_template_is_valid(&self.link)
            .then(|| TicketRules::compile(&self.patterns))
            .flatten()
    }
}

/// Whether a link template is one the product accepts: it starts with a scheme of the fixed
/// list, holds the place for the ticket, is not long and has no blank or control character.
/// An empty template is valid: there is no link then.
#[must_use]
pub fn link_template_is_valid(template: &str) -> bool {
    if template.is_empty() {
        return true;
    }
    let lowered = template.to_lowercase();
    let after_scheme = TICKET_LINK_SCHEMES
        .iter()
        .find_map(|scheme| lowered.strip_prefix(scheme));
    let clean = !template
        .chars()
        .any(|c| c.is_whitespace() || c.is_control());
    after_scheme.is_some_and(|rest| clean && has_place_after_host(rest))
        && template.chars().count() <= MAX_TICKET_LINK_CHARS
}

/// Whether the text after the scheme names a host without credentials and holds the place of the
/// ticket only after it: a ticket comes from a foreign repository and must not pick the host, and
/// a template is shown to every agent that may read the settings, so it holds no password.
fn has_place_after_host(rest: &str) -> bool {
    let end = rest.find(TICKET_LINK_HOST_END).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    !host.is_empty()
        && !host.contains(TICKET_LINK_USERINFO)
        && !host.contains(TICKET_LINK_PLACEHOLDER)
        && path.contains(TICKET_LINK_PLACEHOLDER)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(patterns: &[&str]) -> Option<TicketRules> {
        TicketRules::compile(&patterns.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn without_a_pattern_the_built_in_rule_applies() {
        let none = rules(&[]).expect("no patterns compile");
        assert_eq!(none.tickets("fix #12 and SHOP-7"), vec!["#12", "SHOP-7"]);
    }

    #[test]
    fn a_pattern_gives_its_group_or_its_whole_match_once() {
        let custom = rules(&[r"BUG(\d+)", "T-[0-9]+"]).expect("compile");
        let found = custom.tickets("BUG12 T-5 BUG12 and #99");
        assert_eq!(
            found,
            vec!["12", "T-5"],
            "only the patterns count, no repeat"
        );
    }

    #[test]
    fn a_ticket_with_a_blank_or_a_control_character_is_left_out() {
        let custom = rules(&["SHOP [0-9]+", "T[0-9]+"]).expect("compile");
        assert_eq!(custom.tickets("SHOP 12 and T7"), vec!["T7"]);
    }

    #[test]
    fn a_pattern_that_is_broken_blank_long_or_too_many_is_refused() {
        assert!(rules(&["("]).is_none());
        assert!(rules(&["  "]).is_none());
        assert!(rules(&[&"a".repeat(MAX_TICKET_PATTERN_CHARS + 1)]).is_none());
        assert!(
            rules(&["(a{1000}){1000}"]).is_none(),
            "too big for the size limit"
        );
        assert!(rules(&["a"; MAX_TICKET_PATTERNS + 1]).is_none());
    }

    #[test]
    fn a_pattern_that_looks_for_a_lot_stays_fast() {
        let custom = rules(&["(a+)+b"]).expect("linear time, so it compiles");
        assert_eq!(
            custom
                .tickets(&"a".repeat(MAX_TICKET_PATTERN_CHARS * 50))
                .len(),
            0
        );
    }

    #[test]
    fn the_settings_are_valid_only_with_good_patterns_and_a_good_template() {
        let mut settings = GitTicketSettings::default();
        assert!(settings.rules().is_some());
        settings.link = "https://t.example/{id}".to_owned();
        assert!(settings.rules().is_some());
        settings.link = "ftp://t.example/{id}".to_owned();
        assert!(settings.rules().is_none());
        settings.link.clear();
        settings.patterns = vec!["a\nb".to_owned()];
        assert!(settings.rules().is_none(), "a pattern has one line");
    }

    #[test]
    fn a_link_template_needs_a_safe_scheme_and_the_place_of_the_ticket() {
        assert!(link_template_is_valid(""));
        assert!(link_template_is_valid(
            "https://tracker.example/browse/{id}"
        ));
        assert!(!link_template_is_valid("javascript://x/{id}"));
        assert!(!link_template_is_valid("file:///etc/{id}"));
        assert!(!link_template_is_valid("https://tracker.example/browse/"));
        assert!(!link_template_is_valid("https://tracker.example/a b/{id}"));
        assert!(!link_template_is_valid(
            "https://user:token@tracker.example/{id}"
        ));
        assert!(!link_template_is_valid("https://{id}.example/"));
        assert!(link_template_is_valid("https://tracker.example?x={id}/@y"));
        assert!(!link_template_is_valid("https://"));
        assert!(link_template_is_valid(
            "https://tracker.example/browse?id={id}"
        ));
        assert!(!link_template_is_valid(
            "https://tracker.example@evil.example/{id}"
        ));
    }
}
