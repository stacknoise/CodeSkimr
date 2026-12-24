//! Carrying stored names over to the names of ADR 0287.
//!
//! Annotations and instructions belong to a project, not to a snapshot, and find their symbol by
//! its qualified name. When the names of Rust symbols start with the package name instead of the
//! folders above its source folder, the old name `crates::domain::access::Permission` is the same
//! symbol as `codeskimr_domain::access::Permission`. The packages are recorded in the naming rules
//! of the snapshot, so the mapping needs nothing but the rules of two scans.

use codeskimr_domain::{MODULE_NAME_SEPARATOR, ROOT_FILE_SEGMENTS, SOURCE_FOLDER_SEGMENT};

use crate::consts::{
    NAMING_PACKAGE_SEPARATOR, NAMING_PACKAGES, NAMING_RULE_SEPARATOR, NAMING_RULES_SEPARATOR,
};

/// The folder separator of the paths in the naming rules.
const FOLDER_SEPARATOR: char = '/';

/// A package: the start of the old names of its files and the name that replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Renamed {
    old_start: String,
    new_start: String,
}

/// The names of the old style mapped to the names of the new style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameMigration {
    packages: Vec<Renamed>,
}

/// The packages that the naming rules list: folder and name of each.
fn listed_packages(rules: &str) -> Vec<(&str, &str)> {
    rules
        .split(NAMING_RULES_SEPARATOR)
        .filter_map(|part| part.strip_prefix(NAMING_PACKAGES))
        .flat_map(|packages| packages.split(NAMING_PACKAGE_SEPARATOR))
        .filter_map(|package| package.split_once(NAMING_RULE_SEPARATOR))
        .collect()
}

impl NameMigration {
    /// The mapping for a scan whose naming rules list packages where those of the scan before did
    /// not; `None` if no names changed that way. A package in the folder of the project itself
    /// has no folder to replace and is left out.
    #[must_use]
    pub fn between(previous: Option<&str>, now: &str) -> Option<Self> {
        let before = previous?;
        if !listed_packages(before).is_empty() {
            return None;
        }
        let mut packages: Vec<Renamed> = listed_packages(now)
            .into_iter()
            .filter(|(folder, _)| !folder.is_empty())
            .map(|(folder, name)| Renamed {
                old_start: folder.replace(FOLDER_SEPARATOR, MODULE_NAME_SEPARATOR),
                new_start: name.to_owned(),
            })
            .collect();
        // The deepest folder first: a package inside another one owns its own files.
        packages.sort_by_key(|package| std::cmp::Reverse(package.old_start.len()));
        (!packages.is_empty()).then_some(Self { packages })
    }

    /// The mapping for every package the naming rules list, whether or not the scan before
    /// listed any: stored names of the old style are read through it (the held state of the
    /// rules, which is a file of the project). `None` if the rules list no package.
    #[must_use]
    pub fn for_rules(now: &str) -> Option<Self> {
        Self::between(Some(""), now)
    }

    /// The name that a module goes by in layers and rules: that of its file with the source folder
    /// left out, and a root file standing for its folder. Names that are no module of a package
    /// are mapped as [`NameMigration::map`] does.
    #[must_use]
    pub fn listed(&self, name: &str) -> Option<String> {
        self.packages.iter().find_map(|package| {
            let rest = name.strip_prefix(package.old_start.as_str())?;
            let inside = match rest.strip_prefix(MODULE_NAME_SEPARATOR) {
                None if rest.is_empty() => "",
                None => return None,
                Some(inside) => inside,
            };
            let below = if inside == SOURCE_FOLDER_SEGMENT {
                ""
            } else {
                let source = [SOURCE_FOLDER_SEGMENT, MODULE_NAME_SEPARATOR].concat();
                inside.strip_prefix(source.as_str()).unwrap_or(inside)
            };
            let below = if ROOT_FILE_SEGMENTS.contains(&below) {
                ""
            } else {
                below
            };
            Some(if below.is_empty() {
                package.new_start.clone()
            } else {
                [package.new_start.as_str(), MODULE_NAME_SEPARATOR, below].concat()
            })
        })
    }

    /// The new name of `name`, if it starts with the folders of a package. The module symbol of a
    /// file keeps its whole path and so does a name that goes through the source folder.
    #[must_use]
    pub fn map(&self, name: &str) -> Option<String> {
        self.packages.iter().find_map(|package| {
            let rest = name.strip_prefix(package.old_start.as_str())?;
            if rest.is_empty() {
                return Some(package.new_start.clone());
            }
            let inside = rest.strip_prefix(MODULE_NAME_SEPARATOR)?;
            let through_source = inside == SOURCE_FOLDER_SEGMENT
                || inside.starts_with(&[SOURCE_FOLDER_SEGMENT, MODULE_NAME_SEPARATOR].concat());
            (!through_source).then(|| [package.new_start.as_str(), rest].concat())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "rules;packages=crates/domain=shop_domain,crates/domain/extra=shop_extra";

    fn migration() -> NameMigration {
        NameMigration::between(Some("rules"), NOW).expect("packages are new")
    }

    #[test]
    fn a_name_below_the_folder_of_a_package_starts_with_the_package() {
        assert_eq!(
            migration()
                .map("crates::domain::access::Permission")
                .as_deref(),
            Some("shop_domain::access::Permission")
        );
        assert_eq!(
            migration().map("crates::domain").as_deref(),
            Some("shop_domain")
        );
    }

    #[test]
    fn the_package_in_the_deepest_folder_wins() {
        assert_eq!(
            migration().map("crates::domain::extra::tool").as_deref(),
            Some("shop_extra::tool")
        );
    }

    #[test]
    fn names_that_are_no_symbols_of_a_package_stay() {
        let migration = migration();
        assert_eq!(migration.map("crates::domain::src::access"), None);
        assert_eq!(migration.map("crates::domainx::access"), None);
        assert_eq!(migration.map("Shop.Orders"), None);
    }

    #[test]
    fn a_module_goes_by_the_name_without_the_source_folder() {
        let migration = migration();
        let listed = |name| migration.listed(name);
        assert_eq!(
            listed("crates::domain::src::access").as_deref(),
            Some("shop_domain::access")
        );
        assert_eq!(
            listed("crates::domain::src::lib").as_deref(),
            Some("shop_domain")
        );
        assert_eq!(
            listed("crates::domain::tests::glob").as_deref(),
            Some("shop_domain::tests::glob")
        );
        assert_eq!(listed("crates::domainx::src::a"), None);
    }

    #[test]
    fn only_the_scan_that_first_lists_packages_migrates() {
        assert_eq!(NameMigration::between(None, NOW), None);
        assert_eq!(NameMigration::between(Some(NOW), NOW), None);
        assert_eq!(NameMigration::between(Some("rules"), "rules"), None);
    }
}
