//! The held state: the violations that existed on a day and count as old burdens (ADR 0104).

use std::collections::BTreeSet;

use codeskimr_codes::ErrorCode;
use serde::{Deserialize, Serialize};

use super::consts::{ID_ARROW, ID_FORBID, ID_MODULES_JOIN, ID_PUBLIC_API, ID_SEPARATOR};
use super::model::Outcome;
use crate::error::CodedError;
use crate::name_migration::NameMigration;

/// One held violation. The line is not part of it, so moving code keeps it old.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineEntry {
    /// The id of the rule.
    pub rule: String,
    /// The referring symbol.
    pub from: String,
    /// The symbol it must not reach.
    pub to: String,
}

/// The content of `.codeskimr-baseline.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    /// The day the state was held, as the screen shows it.
    pub held_on: String,
    /// The held violations, in order.
    #[serde(default)]
    pub entries: Vec<BaselineEntry>,
}

/// The outcomes of the rules judged against the held state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    /// The outcomes, each violation marked old or new.
    pub outcomes: Vec<Outcome>,
    /// Held entries whose violation is gone: the burden went down.
    pub resolved: Vec<BaselineEntry>,
}

impl Baseline {
    /// The state that holds every violation of `outcomes` as of the day `held_on`.
    #[must_use]
    pub fn holding(held_on: &str, outcomes: &[Outcome]) -> Self {
        let entries: BTreeSet<BaselineEntry> = outcomes
            .iter()
            .flat_map(|outcome| {
                outcome.violations.iter().map(|violation| {
                    let (from, to) = violation.identity();
                    BaselineEntry {
                        rule: outcome.id.clone(),
                        from,
                        to,
                    }
                })
            })
            .collect();
        Self {
            held_on: held_on.to_owned(),
            entries: entries.into_iter().collect(),
        }
    }

    /// This state with the names of its entries carried over to the names of a scan that names
    /// symbols after their package (ADR 0287), so that a state held before judges the same
    /// violations. The file itself is not changed.
    #[must_use]
    pub fn migrated(&self, names: &NameMigration) -> Self {
        let carried = |name: &str| names.listed(name).unwrap_or_else(|| name.to_owned());
        let entries: BTreeSet<BaselineEntry> = self
            .entries
            .iter()
            .map(|entry| {
                let (from, to) = carried_ends(entry, &carried);
                BaselineEntry {
                    rule: carried_rule(&entry.rule, &carried),
                    from,
                    to,
                }
            })
            .collect();
        Self {
            held_on: self.held_on.clone(),
            entries: entries.into_iter().collect(),
        }
    }

    /// Reads the file.
    ///
    /// # Errors
    /// `CFG-102` if the text is not a valid held state.
    pub fn parse(text: &str) -> Result<Self, CodedError> {
        toml::from_str(text).map_err(|_| CodedError::new(ErrorCode::ConfigParseFailed))
    }

    /// The text of the file.
    ///
    /// # Errors
    /// `CFG-102` if the state cannot be written as TOML.
    pub fn to_text(&self) -> Result<String, CodedError> {
        toml::to_string(self).map_err(|_| CodedError::new(ErrorCode::ConfigParseFailed))
    }

    /// This state without the entries in `remove`; the day it was held stays (ADR 0176). Entries
    /// are never added, so this cannot hide a violation.
    #[must_use]
    pub fn without(&self, remove: &[BaselineEntry]) -> Self {
        let remove: BTreeSet<&BaselineEntry> = remove.iter().collect();
        Self {
            held_on: self.held_on.clone(),
            entries: self
                .entries
                .iter()
                .filter(|entry| !remove.contains(entry))
                .cloned()
                .collect(),
        }
    }

    /// Marks the violations of `outcomes` that this state holds as old, and lists the held
    /// entries that no violation matches any more.
    #[must_use]
    pub fn judge(&self, mut outcomes: Vec<Outcome>) -> Judged {
        let held: BTreeSet<&BaselineEntry> = self.entries.iter().collect();
        let mut seen: BTreeSet<BaselineEntry> = BTreeSet::new();
        for outcome in &mut outcomes {
            for violation in &mut outcome.violations {
                let (from, to) = violation.identity();
                let entry = BaselineEntry {
                    rule: outcome.id.clone(),
                    from,
                    to,
                };
                violation.old = held.contains(&entry);
                seen.insert(entry);
            }
        }
        let resolved = self
            .entries
            .iter()
            .filter(|entry| !seen.contains(*entry))
            .cloned()
            .collect();
        Judged { outcomes, resolved }
    }
}

/// The id of a rule with the names in it carried over: `forbid:A>B` and `public_api:M` name modules
/// of the project; the other rules name none.
fn carried_rule(rule: &str, carried: &dyn Fn(&str) -> String) -> String {
    let named = |kind: &str| rule.strip_prefix(kind)?.strip_prefix(ID_SEPARATOR);
    if let Some(names) = named(ID_FORBID) {
        let carried: Vec<String> = names.split(ID_ARROW).map(carried).collect();
        return [ID_FORBID, ID_SEPARATOR, &carried.join(ID_ARROW)].concat();
    }
    match named(ID_PUBLIC_API) {
        Some(module) => [ID_PUBLIC_API, ID_SEPARATOR, &carried(module)].concat(),
        None => rule.to_owned(),
    }
}

/// The two ends of an entry with their names carried over. A cycle holds its sorted modules and
/// no second end, so its modules are carried over one by one and sorted again.
fn carried_ends(entry: &BaselineEntry, carried: &dyn Fn(&str) -> String) -> (String, String) {
    if !entry.to.is_empty() {
        return (carried(&entry.from), carried(&entry.to));
    }
    let mut modules: Vec<String> = entry.from.split(ID_MODULES_JOIN).map(carried).collect();
    modules.sort();
    (modules.join(ID_MODULES_JOIN), String::new())
}
