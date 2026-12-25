//! The macro that defines a command of a page that works on one project.

/// Defines a command of a page: its id and keys, whether it only reads, the permission and the
/// body that gets the ports, the project and the input. The ports type has a method
/// `project(id)` that finds the project or fails with `PRJ-201`.
macro_rules! project_command {
    (
        $ports_type:ty,
        $name:ident, $input:ty, $output:ty,
        ($id:expr, $title:expr, $description:expr, $read_only:expr, $permission:expr),
        |$ports:ident, $project:ident, $in:ident| $body:expr
    ) => {
        /// A command of a page that works on one project.
        pub struct $name {
            /// The ports of the command.
            pub ports: ::std::sync::Arc<$ports_type>,
        }

        impl ::codeskimr_application::registry::Command for $name {
            type Input = $input;
            type Output = $output;

            const DESCRIPTOR: ::codeskimr_application::registry::CommandDescriptor =
                ::codeskimr_application::registry::CommandDescriptor {
                    id: ::codeskimr_application::registry::CommandId::new($id),
                    title_key: $title,
                    description_key: $description,
                    shortcut: None,
                    read_only: $read_only,
                    permission: $permission,
                };

            fn execute(
                &self,
                request: ::codeskimr_application::registry::Request<'_, Self>,
            ) -> Result<$output, ::codeskimr_application::error::CodedError> {
                ::codeskimr_application::access::require(request.principal, $permission)?;
                let $ports = &self.ports;
                let $in = &request.input;
                let $project = $ports.project($in.project)?;
                $body
            }
        }
    };
}

pub(crate) use project_command;
