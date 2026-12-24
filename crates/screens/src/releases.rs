//! The commands of the releases (ADR 0290): `releases.list`, `releases.suggest_name`,
//! `releases.name`, `releases.clear` and `releases.delete`. A release is a snapshot with a name;
//! naming and deleting are for people (the right to manage), not for MCP.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository, ReleaseStore, RetentionStore};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Registry, Request};
use codeskimr_application::releases::{
    ReleaseDeletion, ReleaseListAnswer, clear_release, name_snapshot, release_list, suggest_name,
};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    RELEASES_CLEAR, RELEASES_CLEAR_DESCRIPTION, RELEASES_CLEAR_TITLE, RELEASES_DELETE,
    RELEASES_DELETE_DESCRIPTION, RELEASES_DELETE_TITLE, RELEASES_LIST, RELEASES_LIST_DESCRIPTION,
    RELEASES_LIST_TITLE, RELEASES_NAME, RELEASES_NAME_DESCRIPTION, RELEASES_NAME_TITLE,
    RELEASES_SUGGEST, RELEASES_SUGGEST_DESCRIPTION, RELEASES_SUGGEST_TITLE,
};

/// The ports of the commands of the releases.
pub struct ReleasePorts {
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// The index, for the scan log (tags) and the newest snapshot.
    pub index: Arc<dyn CodeIndex>,
    /// The names of the releases.
    pub releases: Arc<dyn ReleaseStore>,
    /// The store that deletes snapshots.
    pub retention: Arc<dyn RetentionStore>,
}

/// The input of `releases.list`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleasesInput {
    /// Id of the project.
    pub project: u64,
}

/// The input of the commands that name a snapshot, take its name off or ask for a name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseInput {
    /// Id of the project.
    pub project: u64,
    /// The snapshot.
    pub snapshot: u64,
    /// The name (`releases.name` only).
    #[serde(default)]
    pub name: String,
    /// The note (`releases.name` only); empty is no note.
    #[serde(default)]
    pub note: Option<String>,
    /// The name typed to confirm (`releases.delete` only).
    #[serde(default)]
    pub typed: String,
}

/// What a command of a release changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseDone {
    /// The snapshot.
    pub snapshot: u64,
}

/// The suggestion of a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseSuggestion {
    /// The tag that Git suggests, `None` without one.
    pub name: Option<String>,
}

impl ReleasePorts {
    fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let project = ProjectId::new(id);
        self.projects.project(project)?;
        Ok(project)
    }
}

/// Defines a command of the releases: `id`, its keys, whether it only reads, the permission and
/// the body that gets the ports, the project and the input.
macro_rules! release_command {
    (
        $name:ident, $input:ty, $output:ty,
        ($id:expr, $title:expr, $description:expr, $read_only:expr, $permission:expr),
        |$ports:ident, $project:ident, $in:ident| $body:expr
    ) => {
        /// A command of the releases (ADR 0290).
        pub struct $name {
            /// The ports of the command.
            pub ports: Arc<ReleasePorts>,
        }

        impl Command for $name {
            type Input = $input;
            type Output = $output;

            const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
                id: CommandId::new($id),
                title_key: $title,
                description_key: $description,
                shortcut: None,
                read_only: $read_only,
                permission: $permission,
            };

            fn execute(&self, request: Request<'_, Self>) -> Result<$output, CodedError> {
                access::require(request.principal, $permission)?;
                let $ports = &self.ports;
                let $in = &request.input;
                let $project = $ports.project($in.project)?;
                $body
            }
        }
    };
}

release_command!(
    ReleasesList,
    ReleasesInput,
    ReleaseListAnswer,
    (
        RELEASES_LIST,
        RELEASES_LIST_TITLE,
        RELEASES_LIST_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| release_list(ports.releases.as_ref(), project)
);

release_command!(
    ReleasesSuggest,
    ReleaseInput,
    ReleaseSuggestion,
    (
        RELEASES_SUGGEST,
        RELEASES_SUGGEST_TITLE,
        RELEASES_SUGGEST_DESCRIPTION,
        true,
        Permission::Read
    ),
    |ports, project, input| Ok(ReleaseSuggestion {
        name: suggest_name(ports.index.as_ref(), project, input.snapshot)?,
    })
);

release_command!(
    ReleasesName,
    ReleaseInput,
    ReleaseDone,
    (
        RELEASES_NAME,
        RELEASES_NAME_TITLE,
        RELEASES_NAME_DESCRIPTION,
        false,
        Permission::Manage
    ),
    |ports, project, input| name_snapshot(
        ports.releases.as_ref(),
        project,
        input.snapshot,
        (&input.name, input.note.as_deref()),
    )
    .map(|()| ReleaseDone {
        snapshot: input.snapshot
    })
);

release_command!(
    ReleasesClear,
    ReleaseInput,
    ReleaseDone,
    (
        RELEASES_CLEAR,
        RELEASES_CLEAR_TITLE,
        RELEASES_CLEAR_DESCRIPTION,
        false,
        Permission::Manage
    ),
    |ports, project, input| clear_release(ports.releases.as_ref(), project, input.snapshot).map(
        |()| ReleaseDone {
            snapshot: input.snapshot
        }
    )
);

release_command!(
    ReleasesDelete,
    ReleaseInput,
    ReleaseDone,
    (
        RELEASES_DELETE,
        RELEASES_DELETE_TITLE,
        RELEASES_DELETE_DESCRIPTION,
        false,
        Permission::Manage
    ),
    |ports, project, input| ReleaseDeletion {
        releases: ports.releases.as_ref(),
        index: ports.index.as_ref(),
        retention: ports.retention.as_ref(),
    }
    .delete(project, input.snapshot, &input.typed)
    .map(|()| ReleaseDone {
        snapshot: input.snapshot
    })
);

/// Registers the commands of the releases on the one store that is the projects, the index, the
/// names and the retention.
///
/// # Errors
///
/// A coded error if the registry refuses a command (registered twice).
pub fn register_releases<S>(registry: &mut Registry, store: Arc<S>) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + ReleaseStore + RetentionStore + 'static,
{
    let ports = Arc::new(ReleasePorts {
        projects: store.clone(),
        index: store.clone(),
        releases: store.clone(),
        retention: store,
    });
    let added = [
        registry.register(ReleasesList {
            ports: ports.clone(),
        }),
        registry.register(ReleasesSuggest {
            ports: ports.clone(),
        }),
        registry.register(ReleasesName {
            ports: ports.clone(),
        }),
        registry.register(ReleasesClear {
            ports: ports.clone(),
        }),
        registry.register(ReleasesDelete { ports }),
    ];
    added
        .into_iter()
        .try_for_each(|result| result.map_err(CodedError::caused_by))
}
