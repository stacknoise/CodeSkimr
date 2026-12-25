//! Whether the names of a stored snapshot were made under the naming rules of this program.

use std::collections::BTreeSet;

use crate::consts::{
    NAMING_MODULE_CONFIGS, NAMING_PACKAGES, NAMING_RULES_SEPARATOR, NAMING_STARTING_FOLDER,
};

/// The starts of the parts that belong to one project and not to the packs.
const PROJECT_PARTS: [&str; 3] = [
    NAMING_STARTING_FOLDER,
    NAMING_PACKAGES,
    NAMING_MODULE_CONFIGS,
];

/// The parts of a record of naming rules that the packs write.
fn pack_parts(rules: &str) -> BTreeSet<&str> {
    rules
        .split(NAMING_RULES_SEPARATOR)
        .filter(|part| !part.is_empty())
        .filter(|part| !PROJECT_PARTS.iter().any(|start| part.starts_with(start)))
        .collect()
}

/// Whether a snapshot with the naming rules `stored` was named under other rules of the packs
/// than `current` (the rules of the packs of this program). The parts that depend on the project
/// (starting folder, packages, module configs) are left out: they need the folder of the project,
/// and a scan sees them anyway. A scan after such a change is a full scan, and until then the
/// names of the project are the old ones.
#[must_use]
pub fn packs_changed(stored: &str, current: &str) -> bool {
    pack_parts(stored) != pack_parts(current)
}

#[cfg(test)]
mod tests {
    use super::packs_changed;

    #[test]
    fn a_changed_rule_of_a_pack_is_found() {
        assert!(packs_changed("a=1;b=2", "a=1;b=3"));
        assert!(packs_changed("a=1", "a=1;b=2"));
        assert!(packs_changed("", "a=1"));
    }

    #[test]
    fn the_same_rules_in_any_order_are_no_change() {
        assert!(!packs_changed("a=1;b=2", "b=2;a=1"));
        assert!(!packs_changed("", ""));
    }

    #[test]
    fn the_parts_of_the_project_do_not_count() {
        let stored = "a=1;starting_folder=src;packages=x=y;module_configs=z";
        assert!(!packs_changed(stored, "a=1"));
        assert!(!packs_changed("a=1", stored));
    }
}
