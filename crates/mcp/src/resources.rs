//! The resources of the server: `codeskimr://<project>/architecture`, `/conventions` and
//! `/errors` (blueprint 10.4). A resource is a read-only document that a client may attach to a
//! conversation; each one is built from the same queries as a tool and needs the same right.

use codeskimr_codes::i18n::{
    MCP_RESOURCE_ARCHITECTURE, MCP_RESOURCE_BRIEFING, MCP_RESOURCE_CONVENTIONS, MCP_RESOURCE_ERRORS,
};

use crate::consts::{
    RESOURCE_ARCHITECTURE, RESOURCE_BRIEFING, RESOURCE_CONVENTIONS, RESOURCE_ERRORS,
    RESOURCE_KIND_COUNT, RESOURCE_PATH_SEPARATOR, RESOURCE_PROJECT_PLACEHOLDER, RESOURCE_SCHEME,
};

/// Which document a resource holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// Layers, dependencies between them and the code rules.
    Architecture,
    /// What an agent should know at the start: layers, instructions, freshness, level 2,
    /// hotspots and critical marks.
    Briefing,
    /// The code rules of the project.
    Conventions,
    /// The catalogue of error codes.
    Errors,
}

impl ResourceKind {
    /// Every kind, in the order of the list.
    pub const ALL: [Self; RESOURCE_KIND_COUNT] = [
        Self::Architecture,
        Self::Briefing,
        Self::Conventions,
        Self::Errors,
    ];

    /// The last part of the URI and the key of the text that tells an agent what the resource
    /// holds.
    const fn parts(self) -> (&'static str, &'static str) {
        match self {
            Self::Architecture => (RESOURCE_ARCHITECTURE, MCP_RESOURCE_ARCHITECTURE),
            Self::Briefing => (RESOURCE_BRIEFING, MCP_RESOURCE_BRIEFING),
            Self::Conventions => (RESOURCE_CONVENTIONS, MCP_RESOURCE_CONVENTIONS),
            Self::Errors => (RESOURCE_ERRORS, MCP_RESOURCE_ERRORS),
        }
    }

    /// The last part of the URI.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.parts().0
    }

    /// The key of the text that tells an agent what the resource holds.
    #[must_use]
    pub const fn description_key(self) -> &'static str {
        self.parts().1
    }

    /// The URI of this resource for a project.
    #[must_use]
    pub fn uri(self, project: u64) -> String {
        uri_for(&project.to_string(), self)
    }

    /// The URI template of this kind, with the project left open.
    #[must_use]
    pub fn template(self) -> String {
        uri_for(RESOURCE_PROJECT_PLACEHOLDER, self)
    }
}

fn uri_for(project: &str, kind: ResourceKind) -> String {
    [
        RESOURCE_SCHEME,
        project,
        &RESOURCE_PATH_SEPARATOR.to_string(),
        kind.name(),
    ]
    .concat()
}

/// The project and the kind a URI names; `None` for anything else (another scheme, a project that
/// is no number, an unknown name, a longer path).
#[must_use]
pub fn parse(uri: &str) -> Option<(u64, ResourceKind)> {
    let rest = uri.strip_prefix(RESOURCE_SCHEME)?;
    let (project, name) = rest.split_once(RESOURCE_PATH_SEPARATOR)?;
    let kind = ResourceKind::ALL
        .into_iter()
        .find(|kind| kind.name() == name)?;
    // Digits only: `u64::from_str` would also take a leading plus sign.
    project
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| project.parse().ok())
        .flatten()
        .map(|project| (project, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uri_parses_back_to_its_project_and_kind() {
        for kind in ResourceKind::ALL {
            assert_eq!(parse(&kind.uri(7)), Some((7, kind)));
        }
    }

    #[test]
    fn a_uri_that_is_not_exactly_a_resource_does_not_parse() {
        for uri in [
            "codeskimr://7/unknown",
            "codeskimr://7/architecture/more",
            "codeskimr://+7/architecture",
            "codeskimr://name/architecture",
            "codeskimr:///architecture",
            "file://7/architecture",
            "codeskimr://7",
            "",
        ] {
            assert_eq!(parse(uri), None, "{uri}");
        }
    }

    #[test]
    fn a_template_leaves_the_project_open() {
        assert_eq!(
            ResourceKind::Errors.template(),
            "codeskimr://{project}/errors"
        );
    }
}
