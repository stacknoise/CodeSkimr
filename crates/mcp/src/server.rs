//! The protocol layer: lists the tools and runs them for `rmcp`.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_usage::ToolOverview;
use codeskimr_application::ports::{McpObserver, McpTransport};
use codeskimr_codes::i18n::{
    MCP_ARG_DETAIL, MCP_ARG_FIELDS, MCP_ARG_REFRESH, MCP_SERVER_INSTRUCTIONS,
    MCP_TOOL_CHECK_CONVENTIONS, MCP_TOOL_CHECK_RULES, MCP_TOOL_EDIT_ARCHITECTURE,
    MCP_TOOL_FIND_CONSTANTS, MCP_TOOL_FIND_COUPLING, MCP_TOOL_FIND_PATH, MCP_TOOL_FIND_PATTERNS,
    MCP_TOOL_FIND_REACHABLE, MCP_TOOL_FIND_SIMILAR_CODE, MCP_TOOL_FIND_SYNTAX_ERRORS,
    MCP_TOOL_FIND_TESTS, MCP_TOOL_FIND_UNUSED, MCP_TOOL_FIND_USAGES, MCP_TOOL_GET_ALERTS,
    MCP_TOOL_GET_ARCHITECTURE, MCP_TOOL_GET_BRIDGES, MCP_TOOL_GET_CONTEXT,
    MCP_TOOL_GET_DEPENDENCIES, MCP_TOOL_GET_DRIFT, MCP_TOOL_GET_HOTSPOTS, MCP_TOOL_GET_INSTRUCTION,
    MCP_TOOL_GET_INSTRUCTIONS, MCP_TOOL_GET_PROJECT, MCP_TOOL_GET_REVIEW, MCP_TOOL_GET_SYMBOL,
    MCP_TOOL_IMPACT_OF_CHANGE, MCP_TOOL_IMPACT_OF_DIFF, MCP_TOOL_LIST_ANNOTATIONS,
    MCP_TOOL_LIST_INSTRUCTIONS, MCP_TOOL_LIST_SNAPSHOTS, MCP_TOOL_PREVIEW_RENAME, MCP_TOOL_RESCAN,
    MCP_TOOL_GET_WORK_FEEDBACK, MCP_TOOL_SEARCH_SYMBOLS, MCP_TOOL_SUBMIT_PLAN,
    MCP_TOOL_SYNC_EXPLANATIONS, MCP_TOOL_TRACE_TO_CODE,
    MCP_TOOL_VERIFY_CHANGE, MCP_TOOL_WRITE_INSTRUCTION,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, Principal, ProjectId};
use codeskimr_i18n::Messages;
use rmcp::ErrorData;
use rmcp::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, Implementation, JsonObject, ListPromptsResult,
    ListResourceTemplatesResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, ResourceTemplate, ServerCapabilities, ServerConfig, Tool, ToolAnnotations,
};
use rmcp::schemars::JsonSchema;
use rmcp::service::{RequestContext, RoleServer};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::args::{
    AlertsArgs, AnnotationsArgs, ArchitectureArgs, ConstantsArgs, ContextArgs, ConventionsArgs,
    CouplingArgs, DependenciesArgs, DiffArgs, DriftArgs, EditArchitectureArgs, HotspotsArgs,
    ImpactArgs, InstructionArgs, InstructionListArgs, InstructionsArgs, PathArgs, PatternsArgs,
    ProjectArgs, ReachableArgs, RenameArgs, RescanArgs, ReviewArgs, RulesArgs, SearchArgs,
    SimilarArgs, SubmitPlanArgs, SymbolArgs, SyncExplanationsArgs, SyntaxErrorsArgs, TestsArgs,
    TraceArgs, WorkFeedbackArgs,
    UnusedArgs, UsagesArgs, VerifyArgs, WriteInstructionArgs,
};
use crate::consts::{
    ANSWER_REFRESH, ARG_DETAIL, ARG_FIELDS, ARG_PROJECT_FIXED, ARG_REFRESH,
    ARGUMENT_LIST_SEPARATOR, ARGUMENT_QUOTE, EDIT_ARCHITECTURE_PERMISSION, PARAM_PROJECT,
    READ_TOOL_PERMISSION, REFRESH_MODES, RESOURCE_MIME_TYPE, RESOURCE_TITLE_SEPARATOR,
    SCAN_TOOL_PERMISSION, SCHEMA_DESCRIPTION, SCHEMA_ENUM, SCHEMA_PROPERTIES, SCHEMA_STRING,
    SCHEMA_TYPE, SERVER_ARGUMENTS_NOTE, SERVER_NAME, SERVER_VERSION, SYNC_EXPLANATIONS_PERMISSION,
    TEXT_LANGUAGE, TOOL_CHECK_CONVENTIONS, TOOL_CHECK_RULES, TOOL_EDIT_ARCHITECTURE,
    TOOL_FIND_CONSTANTS, TOOL_FIND_COUPLING, TOOL_FIND_PATH, TOOL_FIND_PATTERNS,
    TOOL_FIND_REACHABLE, TOOL_FIND_SIMILAR_CODE, TOOL_FIND_SYNTAX_ERRORS, TOOL_FIND_TESTS,
    TOOL_FIND_UNUSED, TOOL_FIND_USAGES, TOOL_GET_ALERTS, TOOL_GET_ARCHITECTURE, TOOL_GET_BRIDGES,
    TOOL_GET_CONTEXT, TOOL_GET_DEPENDENCIES, TOOL_GET_DRIFT, TOOL_GET_HOTSPOTS,
    TOOL_GET_INSTRUCTION, TOOL_GET_INSTRUCTIONS, TOOL_GET_PROJECT, TOOL_GET_REVIEW,
    TOOL_GET_SYMBOL, TOOL_IMPACT_OF_CHANGE, TOOL_IMPACT_OF_DIFF, TOOL_LIST_ANNOTATIONS,
    TOOL_LIST_INSTRUCTIONS, TOOL_LIST_SNAPSHOTS, TOOL_PREVIEW_RENAME, TOOL_RESCAN,
    TOOL_GET_WORK_FEEDBACK, TOOL_SEARCH_SYMBOLS, TOOL_SUBMIT_PLAN, TOOL_SYNC_EXPLANATIONS,
    TOOL_TRACE_TO_CODE, TOOL_VERIFY_CHANGE,
    TOOL_WRITE_INSTRUCTION, UNKNOWN_FIELD_MARK, WRITE_INSTRUCTION_PERMISSION,
    GET_WORK_FEEDBACK_PERMISSION, SUBMIT_PLAN_PERMISSION,
};
use crate::drain::{self, Running};
use crate::error::McpError;
use crate::observe::{Observed, Outcome, Pending, client_name, code_of};
use crate::profile::ToolProfile;
use crate::prompts::{PromptEntry, prompt_entries};
use crate::resources::{self, ResourceKind};
use crate::shape;
use crate::tools::{RefreshMode, RefreshReport, Tools};

/// The MCP server: the tools plus the texts it announces to clients. Cloning is cheap: the tools
/// are shared, so a transport can hand one handler to every request.
#[derive(Clone)]
pub struct McpServer {
    tools: Arc<Tools>,
    definitions: Vec<Tool>,
    instructions: String,
    resource_texts: Vec<(ResourceKind, String)>,
    prompts: Vec<PromptEntry>,
    principal: Principal,
    observed: Option<Observed>,
    profile: ToolProfile,
    running: Running,
}

fn definition<A: JsonSchema + 'static>(
    messages: &Messages,
    name: &'static str,
    description_key: &str,
) -> Result<Tool, CodedError> {
    definition_with::<A>(messages, name, description_key, true)
}

/// A tool definition; `read_only` tells clients whether calling the tool changes anything.
fn definition_with<A: JsonSchema + 'static>(
    messages: &Messages,
    name: &'static str,
    description_key: &str,
    read_only: bool,
) -> Result<Tool, CodedError> {
    let description = messages
        .format(TEXT_LANGUAGE, description_key, None)
        .map_err(CodedError::caused_by)?;
    let mut tool = Tool::new(name, description, JsonObject::new())
        .with_input_schema::<A>()
        .with_annotations(ToolAnnotations::new().read_only(read_only));
    if takes_refresh(name) {
        let text = messages
            .format(TEXT_LANGUAGE, MCP_ARG_REFRESH, None)
            .map_err(CodedError::caused_by)?;
        add_refresh_property(&mut tool, &text);
    }
    if shape::takes_shape(name) {
        let detail = messages
            .format(TEXT_LANGUAGE, MCP_ARG_DETAIL, None)
            .map_err(CodedError::caused_by)?;
        let fields = messages
            .format(TEXT_LANGUAGE, MCP_ARG_FIELDS, None)
            .map_err(CodedError::caused_by)?;
        shape::add_properties(&mut tool, (&detail, &fields));
    }
    crate::profile::slim_schema(&mut tool);
    Ok(tool)
}

/// Whether the tool reads from the snapshot of a project and so takes `refresh` (ADR 0232).
fn takes_refresh(name: &str) -> bool {
    !matches!(
        name,
        TOOL_GET_INSTRUCTIONS
            | TOOL_LIST_INSTRUCTIONS
            | TOOL_GET_INSTRUCTION
            | TOOL_LIST_SNAPSHOTS
            | TOOL_RESCAN
            | TOOL_EDIT_ARCHITECTURE
            | TOOL_WRITE_INSTRUCTION
            | TOOL_SYNC_EXPLANATIONS
            | TOOL_SUBMIT_PLAN
            | TOOL_GET_WORK_FEEDBACK
            | TOOL_VERIFY_CHANGE
    )
}

/// Adds the argument `refresh` to the schema of a tool. It is not part of the argument types:
/// the server takes it off before the tool parses its arguments.
fn add_refresh_property(tool: &mut Tool, description: &str) {
    let mut property = JsonObject::new();
    property.insert(SCHEMA_TYPE.to_owned(), Value::from(SCHEMA_STRING));
    property.insert(SCHEMA_ENUM.to_owned(), Value::from(REFRESH_MODES.to_vec()));
    property.insert(SCHEMA_DESCRIPTION.to_owned(), Value::from(description));
    let schema = Arc::make_mut(&mut tool.input_schema);
    if let Some(Value::Object(properties)) = schema.get_mut(SCHEMA_PROPERTIES) {
        properties.insert(ARG_REFRESH.to_owned(), Value::Object(property));
    }
}

/// Takes `refresh` off the arguments of a tool that takes it.
fn take_refresh(
    name: &str,
    arguments: Option<JsonObject>,
) -> Result<(Option<JsonObject>, RefreshMode), McpError> {
    let (true, Some(mut arguments)) = (takes_refresh(name), arguments.clone()) else {
        return Ok((arguments, RefreshMode::Never));
    };
    let mode = match arguments.remove(ARG_REFRESH) {
        None | Some(Value::Null) => RefreshMode::Never,
        Some(Value::String(text)) => RefreshMode::parse(&text)?,
        Some(other) => return Err(McpError::ArgumentsInvalid(other.to_string())),
    };
    Ok((Some(arguments), mode))
}

/// `MCP-101` for an unknown argument lists the arguments of the type of the tool; the ones the
/// server takes out before (`refresh`, `detail`, `fields`) would be missing, so they are added.
fn naming_server_arguments(name: &str, error: McpError) -> McpError {
    let McpError::ArgumentsInvalid(detail) = error else {
        return error;
    };
    if !detail.starts_with(UNKNOWN_FIELD_MARK) {
        return McpError::ArgumentsInvalid(detail);
    }
    let mut taken = Vec::new();
    if takes_refresh(name) {
        taken.push(ARG_REFRESH);
    }
    if shape::takes_shape(name) {
        taken.extend([ARG_DETAIL, ARG_FIELDS]);
    }
    if taken.is_empty() {
        return McpError::ArgumentsInvalid(detail);
    }
    let names: Vec<String> = taken
        .iter()
        .map(|taken| format!("{ARGUMENT_QUOTE}{taken}{ARGUMENT_QUOTE}"))
        .collect();
    McpError::ArgumentsInvalid(format!(
        "{detail}{SERVER_ARGUMENTS_NOTE}{}",
        names.join(ARGUMENT_LIST_SEPARATOR)
    ))
}

/// The arguments of a call as the type of the tool.
fn parse_arguments<A: DeserializeOwned>(arguments: Option<JsonObject>) -> Result<A, McpError> {
    serde_json::from_value(Value::Object(arguments.unwrap_or_default()))
        .map_err(|error| McpError::ArgumentsInvalid(error.to_string()))
}

/// What a call hands to its tool: the arguments, and the refresh the caller asked for, which runs
/// only once the arguments are valid (ADR 0232).
struct Input<'a> {
    arguments: Option<JsonObject>,
    refresh: Option<Box<dyn FnOnce() -> Option<RefreshReport> + 'a>>,
}

/// Parses the arguments as the type the tool takes, refreshes if that was asked for, and runs the
/// tool. Invalid arguments never start a scan.
fn call<A: DeserializeOwned>(
    input: Input<'_>,
    tool: impl FnOnce(A) -> Result<Value, McpError>,
) -> Result<Value, McpError> {
    let args = parse_arguments(input.arguments)?;
    let report = input.refresh.and_then(|refresh| refresh());
    tool(args).map(|answer| with_refresh(answer, report))
}

fn failure(error: &McpError) -> CallToolResult {
    let report = error.report();
    let mut result = CallToolResult::error(vec![ContentBlock::text(
        serde_json::to_string(&report).unwrap_or_default(),
    )]);
    result.structured_content = serde_json::to_value(&report).ok();
    result
}

/// The tools the server announces, in the order of the list.
fn definitions(messages: &Messages) -> Result<Vec<Tool>, CodedError> {
    let mut tools = vec![
        definition::<SearchArgs>(messages, TOOL_SEARCH_SYMBOLS, MCP_TOOL_SEARCH_SYMBOLS)?,
        definition::<SymbolArgs>(messages, TOOL_GET_SYMBOL, MCP_TOOL_GET_SYMBOL)?,
        definition::<ProjectArgs>(messages, TOOL_GET_PROJECT, MCP_TOOL_GET_PROJECT)?,
        definition::<ProjectArgs>(messages, TOOL_GET_BRIDGES, MCP_TOOL_GET_BRIDGES)?,
        definition::<ArchitectureArgs>(messages, TOOL_GET_ARCHITECTURE, MCP_TOOL_GET_ARCHITECTURE)?,
        definition::<UsagesArgs>(messages, TOOL_FIND_USAGES, MCP_TOOL_FIND_USAGES)?,
        definition::<PathArgs>(messages, TOOL_FIND_PATH, MCP_TOOL_FIND_PATH)?,
        definition::<ImpactArgs>(messages, TOOL_IMPACT_OF_CHANGE, MCP_TOOL_IMPACT_OF_CHANGE)?,
        definition::<DiffArgs>(messages, TOOL_IMPACT_OF_DIFF, MCP_TOOL_IMPACT_OF_DIFF)?,
        definition::<ProjectArgs>(messages, TOOL_LIST_SNAPSHOTS, MCP_TOOL_LIST_SNAPSHOTS)?,
        definition::<DriftArgs>(messages, TOOL_GET_DRIFT, MCP_TOOL_GET_DRIFT)?,
        definition::<ContextArgs>(messages, TOOL_GET_CONTEXT, MCP_TOOL_GET_CONTEXT)?,
        definition::<DependenciesArgs>(messages, TOOL_GET_DEPENDENCIES, MCP_TOOL_GET_DEPENDENCIES)?,
        definition::<SimilarArgs>(messages, TOOL_FIND_SIMILAR_CODE, MCP_TOOL_FIND_SIMILAR_CODE)?,
        definition::<ConstantsArgs>(messages, TOOL_FIND_CONSTANTS, MCP_TOOL_FIND_CONSTANTS)?,
        definition::<UnusedArgs>(messages, TOOL_FIND_UNUSED, MCP_TOOL_FIND_UNUSED)?,
        definition::<TestsArgs>(messages, TOOL_FIND_TESTS, MCP_TOOL_FIND_TESTS)?,
        definition_with::<VerifyArgs>(messages, TOOL_VERIFY_CHANGE, MCP_TOOL_VERIFY_CHANGE, false)?,
        definition::<PatternsArgs>(messages, TOOL_FIND_PATTERNS, MCP_TOOL_FIND_PATTERNS)?,
        definition::<CouplingArgs>(messages, TOOL_FIND_COUPLING, MCP_TOOL_FIND_COUPLING)?,
        definition::<SyntaxErrorsArgs>(
            messages,
            TOOL_FIND_SYNTAX_ERRORS,
            MCP_TOOL_FIND_SYNTAX_ERRORS,
        )?,
        definition::<RenameArgs>(messages, TOOL_PREVIEW_RENAME, MCP_TOOL_PREVIEW_RENAME)?,
        definition::<RulesArgs>(messages, TOOL_CHECK_RULES, MCP_TOOL_CHECK_RULES)?,
        definition::<ConventionsArgs>(
            messages,
            TOOL_CHECK_CONVENTIONS,
            MCP_TOOL_CHECK_CONVENTIONS,
        )?,
    ];
    tools.extend(report_definitions(messages)?);
    tools.extend(changing_definitions(messages)?);
    tools.extend(instruction_definitions(messages)?);
    Ok(tools)
}

/// The tools for notes and alerts, the ranking of files and the walk over the calls (ADR 0194,
/// ADR 0217).
fn report_definitions(messages: &Messages) -> Result<Vec<Tool>, CodedError> {
    Ok(vec![
        definition::<AnnotationsArgs>(messages, TOOL_LIST_ANNOTATIONS, MCP_TOOL_LIST_ANNOTATIONS)?,
        definition::<AlertsArgs>(messages, TOOL_GET_ALERTS, MCP_TOOL_GET_ALERTS)?,
        definition::<HotspotsArgs>(messages, TOOL_GET_HOTSPOTS, MCP_TOOL_GET_HOTSPOTS)?,
        definition::<ReachableArgs>(messages, TOOL_FIND_REACHABLE, MCP_TOOL_FIND_REACHABLE)?,
        definition::<ReviewArgs>(messages, TOOL_GET_REVIEW, MCP_TOOL_GET_REVIEW)?,
        definition::<TraceArgs>(messages, TOOL_TRACE_TO_CODE, MCP_TOOL_TRACE_TO_CODE)?,
    ])
}

/// The tools that change something besides the instructions: the rescan and the layers and rules
/// of a project (ADR 0188).
fn changing_definitions(messages: &Messages) -> Result<Vec<Tool>, CodedError> {
    Ok(vec![
        definition_with::<RescanArgs>(messages, TOOL_RESCAN, MCP_TOOL_RESCAN, false)?,
        definition_with::<EditArchitectureArgs>(
            messages,
            TOOL_EDIT_ARCHITECTURE,
            MCP_TOOL_EDIT_ARCHITECTURE,
            false,
        )?,
    ])
}

/// The tools of the instructions for agents (ADR 0153).
fn instruction_definitions(messages: &Messages) -> Result<Vec<Tool>, CodedError> {
    Ok(vec![
        definition::<InstructionsArgs>(messages, TOOL_GET_INSTRUCTIONS, MCP_TOOL_GET_INSTRUCTIONS)?,
        definition::<InstructionListArgs>(
            messages,
            TOOL_LIST_INSTRUCTIONS,
            MCP_TOOL_LIST_INSTRUCTIONS,
        )?,
        definition::<InstructionArgs>(messages, TOOL_GET_INSTRUCTION, MCP_TOOL_GET_INSTRUCTION)?,
        definition_with::<WriteInstructionArgs>(
            messages,
            TOOL_WRITE_INSTRUCTION,
            MCP_TOOL_WRITE_INSTRUCTION,
            false,
        )?,
        definition_with::<SyncExplanationsArgs>(
            messages,
            TOOL_SYNC_EXPLANATIONS,
            MCP_TOOL_SYNC_EXPLANATIONS,
            false,
        )?,
        definition_with::<SubmitPlanArgs>(messages, TOOL_SUBMIT_PLAN, MCP_TOOL_SUBMIT_PLAN, false)?,
        definition_with::<WorkFeedbackArgs>(
            messages,
            TOOL_GET_WORK_FEEDBACK,
            MCP_TOOL_GET_WORK_FEEDBACK,
            true,
        )?,
    ])
}

/// The texts that tell an agent what each resource holds, in the order of [`ResourceKind::ALL`].
fn resource_texts(messages: &Messages) -> Result<Vec<(ResourceKind, String)>, CodedError> {
    ResourceKind::ALL
        .into_iter()
        .map(|kind| {
            messages
                .format(TEXT_LANGUAGE, kind.description_key(), None)
                .map(|text| (kind, text))
                .map_err(CodedError::caused_by)
        })
        .collect()
}

/// The answer to a resource request that failed. A caller who may not read, a URI that names no
/// resource and a project that does not exist all look alike (ADR 0044); the report carries the
/// code, as the error of a tool does.
fn resource_failure(error: &McpError) -> ErrorData {
    let report = error.report();
    let data = serde_json::to_value(&report).ok();
    if error.code() == ErrorCode::UnexpectedInternalError {
        return ErrorData::internal_error(report.description, data);
    }
    ErrorData::resource_not_found(report.description, data)
}

/// The answer to a request for a prompt that failed: invalid parameters, with the code in the
/// data as the error of a tool has it.
fn prompt_failure(error: &McpError) -> ErrorData {
    let report = error.report();
    let data = serde_json::to_value(&report).ok();
    ErrorData::invalid_params(report.description, data)
}

/// The answer with what `refresh` did, as a field of its own (ADR 0232).
fn with_refresh(mut answer: Value, report: Option<RefreshReport>) -> Value {
    let field = report.and_then(|found| serde_json::to_value(found).ok());
    if let (Some(value), Some(fields)) = (field, answer.as_object_mut()) {
        fields.insert(ANSWER_REFRESH.to_owned(), value);
    }
    answer
}

/// The permission a call of the tool needs. An unknown name needs `read`, like most tools, so a
/// caller who may read learns nothing from the permission check alone.
fn required_permission(name: &str) -> Permission {
    match name {
        TOOL_RESCAN => SCAN_TOOL_PERMISSION,
        TOOL_EDIT_ARCHITECTURE => EDIT_ARCHITECTURE_PERMISSION,
        TOOL_WRITE_INSTRUCTION => WRITE_INSTRUCTION_PERMISSION,
        TOOL_SYNC_EXPLANATIONS => SYNC_EXPLANATIONS_PERMISSION,
        TOOL_SUBMIT_PLAN => SUBMIT_PLAN_PERMISSION,
        TOOL_GET_WORK_FEEDBACK => GET_WORK_FEEDBACK_PERMISSION,
        _ => READ_TOOL_PERMISSION,
    }
}

/// The project that the address fixes, and whether the tool takes a `project` argument.
#[derive(Clone, Copy)]
struct Bound {
    project: u64,
    takes_project: bool,
}

/// Binds a call to the project of the address (`/mcp/<project>`): the argument `project` is set
/// to it, and another project in the argument is refused (ADR 0295). A tool whose arguments have
/// no `project` is left as it is. It runs after the check of the right (ADR 0044).
fn bind_project(
    arguments: Option<JsonObject>,
    bound: Option<Bound>,
) -> Result<Option<JsonObject>, McpError> {
    let Some(Bound {
        project,
        takes_project: true,
    }) = bound
    else {
        return Ok(arguments);
    };
    let mut given = arguments.unwrap_or_default();
    match given.get(PARAM_PROJECT) {
        None | Some(Value::Null) => {}
        Some(value) if value.as_u64() == Some(project) => {}
        Some(_) => return Err(McpError::ArgumentsInvalid(ARG_PROJECT_FIXED.to_owned())),
    }
    given.insert(PARAM_PROJECT.to_owned(), Value::from(project));
    Ok(Some(given))
}

/// The project that the address of the request fixes (`/mcp/<project>`), if it does: the web
/// server puts it in the extensions of the request, and the transport keeps them (ADR 0295).
fn bound_project(context: &RequestContext<RoleServer>) -> Option<u64> {
    context
        .extensions
        .get::<http::request::Parts>()
        .and_then(|parts| parts.extensions.get::<ProjectId>())
        .map(|project| project.get())
}

impl McpServer {
    /// The one project this connection may see: the project of the address, or the project of the
    /// server (`codeskimr mcp --project`); `None` for a server over all projects (ADR 0295).
    fn only_project(&self, context: &RequestContext<RoleServer>) -> Option<u64> {
        bound_project(context).or(self.tools.default_project_id())
    }
}

/// The answer for a tool that does not exist or that the caller may not run (ADR 0044).
fn unknown_tool() -> McpError {
    McpError::from(CodedError::new(ErrorCode::CommandNotFound))
}

/// The overview of the tool list with the texts of the program.
///
/// # Errors
/// `I18N-201` if the texts cannot be loaded or one of the tool list is missing.
pub fn tool_overview_standard() -> Result<ToolOverview, CodedError> {
    tool_overview(&Messages::load().map_err(CodedError::caused_by)?)
}

/// The overview of the tool list in the language of the texts for agents.
///
/// # Errors
/// `I18N-201` if a text of the tool list is missing.
pub fn tool_overview(messages: &Messages) -> Result<ToolOverview, CodedError> {
    let tools = definitions(messages)?;
    let list_bytes = serde_json::to_string(&tools).map_or(0, |text| text.len() as u64);
    Ok(ToolOverview {
        names: tools.iter().map(|tool| tool.name.to_string()).collect(),
        list_bytes,
    })
}

/// The bytes of each tool in the list as JSON, by name, with the texts of the program. They are what
/// a tool adds to the list an agent reads once per session.
///
/// # Errors
/// `I18N-201` if the texts cannot be loaded or one of the tool list is missing.
pub fn tool_sizes_standard() -> Result<BTreeMap<String, u64>, CodedError> {
    let tools = definitions(&Messages::load().map_err(CodedError::caused_by)?)?;
    Ok(tools
        .iter()
        .map(|tool| {
            let bytes = serde_json::to_string(tool).map_or(0, |text| text.chars().count() as u64);
            (tool.name.to_string(), bytes)
        })
        .collect())
}

impl McpServer {
    /// The count of the calls that run, for the end of the input.
    pub(crate) fn running(&self) -> Running {
        self.running.clone()
    }

    /// Builds the server around `tools`. Every call runs as `principal`, which the composition
    /// root resolved: stdio is single-user, so it is the local owner. A transport that
    /// authenticates its callers builds one server per caller.
    ///
    /// # Errors
    /// `I18N-201` if a text of the tool list is missing.
    pub fn new(
        tools: Tools,
        messages: &Messages,
        principal: Principal,
    ) -> Result<Self, CodedError> {
        Ok(Self {
            principal,
            observed: None,
            profile: ToolProfile::All,
            running: Running::default(),
            tools: Arc::new(tools),
            definitions: definitions(messages)?,
            resource_texts: resource_texts(messages)?,
            prompts: prompt_entries(messages)?,
            instructions: messages
                .format(TEXT_LANGUAGE, MCP_SERVER_INSTRUCTIONS, None)
                .map_err(CodedError::caused_by)?,
        })
    }

    /// Lets the server write its calls to `observer` and ask it for the switch (ADR 0131).
    /// `transport` says how the calls of this server arrive.
    #[must_use]
    pub fn with_observer(
        mut self,
        observer: Arc<dyn McpObserver>,
        transport: McpTransport,
    ) -> Self {
        self.observed = Some(Observed {
            observer,
            transport,
        });
        self
    }

    /// Offers only the tools of `profile` (ADR 0241): the others are neither listed nor callable;
    /// a call of one answers as an unknown tool.
    #[must_use]
    pub fn with_profile(mut self, profile: ToolProfile) -> Self {
        self.definitions.retain(|tool| profile.offers(&tool.name));
        self.profile = profile;
        self
    }

    /// Whether the switch lets a call of this server run. A server without an observer always
    /// does.
    fn switched_on(&self) -> bool {
        self.observed
            .as_ref()
            .is_none_or(|observed| observed.state().allows(observed.transport))
    }

    /// The arguments of a call without what the server itself takes out of them: the project of
    /// the address is bound, then the refresh mode and the shape of the answer are taken.
    fn prepared(
        name: &str,
        arguments: Option<JsonObject>,
        bound: Option<Bound>,
    ) -> Result<(Option<JsonObject>, RefreshMode, shape::Shape), McpError> {
        let arguments = bind_project(arguments, bound)?;
        let (arguments, mode) = take_refresh(name, arguments)?;
        let (arguments, shaped) = shape::take(name, arguments)?;
        Ok((arguments, mode, shaped))
    }

    /// Runs one tool. A failing tool is an answer with `is_error`, not a protocol error.
    fn run(
        tools: &Tools,
        (principal, client, bound): (Principal, &str, Option<Bound>),
        name: &str,
        arguments: Option<JsonObject>,
    ) -> CallToolResult {
        // The permission comes first: before the tool name or the arguments are looked at, so a
        // denied caller cannot tell valid names or argument shapes from invalid ones. A denial
        // answers exactly like an unknown tool (ADR 0044), so the answer is no oracle.
        if access::require(&principal, required_permission(name)).is_err() {
            return failure(&unknown_tool());
        }
        let (arguments, mode, shaped) = match Self::prepared(name, arguments, bound) {
            Ok(taken) => taken,
            Err(error) => return failure(&error),
        };
        let project = arguments
            .as_ref()
            .and_then(|given| given.get(PARAM_PROJECT))
            .and_then(Value::as_u64);
        // The switches of the app and of the project the call names (ADR 0295): a tool that is off
        // answers like a tool that does not exist.
        if tools
            .tools_off_for((project, bound.map(|fixed| fixed.project)), false)
            .contains(name)
        {
            return failure(&unknown_tool());
        }
        // A failing refresh is no failure of the tool: a missing project fails the tool itself.
        let refresh = (mode == RefreshMode::IfStale).then(|| {
            Box::new(move || tools.refresh_if_stale(principal, project).ok())
                as Box<dyn FnOnce() -> Option<RefreshReport> + '_>
        });
        let input = Input { arguments, refresh };
        let outcome = Self::invoke(tools, (principal, client), name, input)
            .map_err(|error| naming_server_arguments(name, error));
        let outcome = outcome.map(|answer| {
            let answer = if takes_refresh(name) {
                tools.with_hints(answer)
            } else {
                answer
            };
            shape::apply(name, answer, &shaped)
        });
        outcome.map_or_else(|error| failure(&error), CallToolResult::structured)
    }

    /// Runs the tool `name` for the first group of tools; the others are in [`Self::invoke_more`].
    fn invoke(
        tools: &Tools,
        (principal, client): (Principal, &str),
        name: &str,
        arguments: Input<'_>,
    ) -> Result<Value, McpError> {
        match name {
            TOOL_SEARCH_SYMBOLS => call(arguments, |args| tools.search_symbols(&principal, &args)),
            TOOL_GET_SYMBOL => call(arguments, |args| tools.get_symbol(&principal, &args)),
            TOOL_GET_PROJECT => call(arguments, |args| tools.get_project(&principal, &args)),
            TOOL_GET_ARCHITECTURE => {
                call(arguments, |args| tools.get_architecture(&principal, &args))
            }
            TOOL_FIND_USAGES => call(arguments, |args| tools.find_usages(&principal, &args)),
            TOOL_FIND_PATH => call(arguments, |args| tools.find_path(&principal, &args)),
            TOOL_IMPACT_OF_CHANGE => {
                call(arguments, |args| tools.impact_of_change(&principal, &args))
            }
            TOOL_IMPACT_OF_DIFF => call(arguments, |args| tools.impact_of_diff(&principal, &args)),
            TOOL_LIST_SNAPSHOTS => call(arguments, |args| tools.list_snapshots(&principal, &args)),
            TOOL_GET_DRIFT => call(arguments, |args| tools.get_drift(&principal, &args)),
            TOOL_GET_CONTEXT => call(arguments, |args| {
                tools.get_context(&principal, &args, client)
            }),
            TOOL_GET_DEPENDENCIES => {
                call(arguments, |args| tools.get_dependencies(&principal, &args))
            }
            TOOL_LIST_ANNOTATIONS => {
                call(arguments, |args| tools.list_annotations(&principal, &args))
            }
            _ => Self::invoke_more(tools, (principal, client), name, arguments),
        }
    }

    /// Runs the tool `name` for the second group of tools.
    fn invoke_more(
        tools: &Tools,
        (principal, client): (Principal, &str),
        name: &str,
        arguments: Input<'_>,
    ) -> Result<Value, McpError> {
        match name {
            TOOL_GET_ALERTS => call(arguments, |args| tools.get_alerts(&principal, &args)),
            TOOL_GET_BRIDGES => call(arguments, |args| tools.get_bridges(&principal, &args)),
            TOOL_RESCAN => call(arguments, |args| tools.rescan(&principal, &args)),
            TOOL_EDIT_ARCHITECTURE => {
                call(arguments, |args| tools.edit_architecture(&principal, &args))
            }
            TOOL_FIND_SIMILAR_CODE => {
                call(arguments, |args| tools.find_similar_code(&principal, &args))
            }
            TOOL_FIND_CONSTANTS => call(arguments, |args| tools.find_constants(&principal, &args)),
            TOOL_FIND_UNUSED => call(arguments, |args| tools.find_unused(&principal, &args)),
            TOOL_FIND_TESTS => call(arguments, |args| tools.find_tests(&principal, &args)),
            TOOL_TRACE_TO_CODE => call(arguments, |args| tools.trace_to_code(&principal, &args)),
            TOOL_VERIFY_CHANGE => call(arguments, |args| tools.verify_change(&principal, &args)),
            TOOL_FIND_PATTERNS => call(arguments, |args| tools.find_patterns(&principal, &args)),
            TOOL_GET_HOTSPOTS => call(arguments, |args| tools.get_hotspots(&principal, &args)),
            TOOL_FIND_REACHABLE => call(arguments, |args| tools.find_reachable(&principal, &args)),
            TOOL_GET_REVIEW => call(arguments, |args| tools.get_review(&principal, &args)),
            TOOL_FIND_COUPLING => call(arguments, |args| {
                tools.find_change_coupling(&principal, &args)
            }),
            TOOL_FIND_SYNTAX_ERRORS => call(arguments, |args| {
                tools.find_syntax_errors(&principal, &args)
            }),
            TOOL_CHECK_RULES => call(arguments, |args| tools.check_rules(&principal, &args)),
            TOOL_PREVIEW_RENAME => call(arguments, |args| tools.preview_rename(&principal, &args)),
            TOOL_CHECK_CONVENTIONS => {
                call(arguments, |args| tools.check_conventions(&principal, &args))
            }
            _ => Self::invoke_instructions(tools, (principal, client), name, arguments),
        }
    }

    /// Runs the tool `name` of the instructions for agents (ADR 0153), which need the name the
    /// client announced: it is the author of what the tool writes and who may read it again.
    fn invoke_instructions(
        tools: &Tools,
        (principal, client): (Principal, &str),
        name: &str,
        arguments: Input<'_>,
    ) -> Result<Value, McpError> {
        match name {
            TOOL_GET_INSTRUCTIONS => call(arguments, |args| {
                tools.get_instructions(&principal, &args, client)
            }),
            TOOL_LIST_INSTRUCTIONS => call(arguments, |args| {
                tools.list_instructions(&principal, &args, client)
            }),
            TOOL_GET_INSTRUCTION => call(arguments, |args| {
                tools.get_instruction(&principal, &args, client)
            }),
            TOOL_WRITE_INSTRUCTION => call(arguments, |args| {
                tools.write_instruction(&principal, &args, client)
            }),
            TOOL_SYNC_EXPLANATIONS => call(arguments, |args| {
                tools.sync_explanations(&principal, &args, client)
            }),
            TOOL_SUBMIT_PLAN => call(arguments, |args| tools.submit_plan(&principal, &args)),
            TOOL_GET_WORK_FEEDBACK => {
                call(arguments, |args| tools.get_work_feedback(&principal, &args))
            }
            _ => Err(unknown_tool()),
        }
    }
}

impl McpServer {
    /// Whether this caller may see resources at all: the switch is on and the right to read is held.
    fn resources_allowed(&self) -> bool {
        self.switched_on() && access::require(&self.principal, READ_TOOL_PERMISSION).is_ok()
    }

    /// Reads one resource and writes the read to the call log like a tool call.
    async fn read_blocking(
        &self,
        uri: String,
        context: &RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, ErrorData> {
        let pending = self
            .observed
            .as_ref()
            .and_then(|observed| Pending::begin_read(observed, observed.state(), context, &uri));
        let read = if self.switched_on() {
            self.read_text(uri.clone(), self.only_project(context))
                .await?
        } else {
            Err(McpError::SwitchedOff)
        };
        if let (Some(observed), Some(pending)) = (&self.observed, pending) {
            let (bytes, code) = match &read {
                Ok(text) => (text.len() as u64, None),
                Err(error) => (0, Some(error.code())),
            };
            let text = read.as_ref().ok().map(String::as_str);
            observed
                .observer
                .record(pending.finish_read(bytes, code, text));
        }
        let text = read.map_err(|error| resource_failure(&error))?;
        Ok(ReadResourceResult::new(vec![
            ResourceContents::text(text, uri).with_mime_type(RESOURCE_MIME_TYPE),
        ]))
    }

    /// The text of one resource, read on a blocking thread.
    async fn read_text(
        &self,
        uri: String,
        only: Option<u64>,
    ) -> Result<Result<String, McpError>, ErrorData> {
        let tools = Arc::clone(&self.tools);
        let principal = self.principal;
        tokio::task::spawn_blocking(move || {
            // The right comes first and a denial answers like an unknown resource (ADR 0044).
            access::require(&principal, READ_TOOL_PERMISSION).map_err(|_| unknown_tool())?;
            let (project, kind) = resources::parse(&uri).ok_or_else(unknown_tool)?;
            // A connection of one project sees the resources of that project only (ADR 0295).
            if only.is_some_and(|id| id != project) {
                return Err(unknown_tool());
            }
            tools
                .read_resource(&principal, project, kind)
                .map(|value| value.to_string())
        })
        .await
        .map_err(|_| {
            ErrorData::internal_error(ErrorCode::UnexpectedInternalError.description(), None)
        })
    }

    /// The messages of the prompt a request names. A caller who may not read and a
    /// name that is no prompt look alike (ADR 0044), a switched-off server is `MCP-204` and a bad
    /// argument is `MCP-101`.
    fn prompt(&self, request: &GetPromptRequestParams) -> Result<GetPromptResult, ErrorData> {
        if !self.switched_on() {
            return Err(prompt_failure(&McpError::SwitchedOff));
        }
        let entry = self
            .prompts
            .iter()
            .find(|entry| entry.name() == request.name)
            .filter(|_| self.resources_allowed())
            .ok_or_else(|| prompt_failure(&unknown_tool()))?;
        entry
            .render(request.arguments.as_ref())
            .map_err(|error| prompt_failure(&error))
    }

    /// The resources of every project the caller may see.
    fn resource_entries(&self, only: Option<u64>) -> Result<Vec<Resource>, ErrorData> {
        let projects = self
            .tools
            .resource_projects(&self.principal)
            .map_err(|error| resource_failure(&error))?;
        Ok(projects
            .iter()
            .filter(|project| only.is_none_or(|id| id == project.id))
            .flat_map(|project| {
                self.resource_texts.iter().map(move |(kind, text)| {
                    let title = [project.name.as_str(), kind.name()].join(RESOURCE_TITLE_SEPARATOR);
                    Resource::new(kind.uri(project.id), kind.name())
                        .with_title(title)
                        .with_description(text.clone())
                        .with_mime_type(RESOURCE_MIME_TYPE)
                })
            })
            .collect())
    }

    /// The project of the address and whether the tool takes a `project` argument at all.
    fn bound_for(&self, name: &str, bound: Option<u64>) -> Option<Bound> {
        let project = bound?;
        let takes_project = self
            .definitions
            .iter()
            .find(|tool| tool.name == name)
            .and_then(|tool| tool.input_schema.get(SCHEMA_PROPERTIES))
            .and_then(Value::as_object)
            .is_some_and(|properties| properties.contains_key(PARAM_PROJECT));
        Some(Bound {
            project,
            takes_project,
        })
    }

    /// Runs the call on a blocking thread, so a slow query never stalls the protocol loop.
    async fn run_blocking(
        &self,
        request: CallToolRequestParams,
        (client, bound): (String, Option<u64>),
    ) -> Result<Outcome, ErrorData> {
        if !self.profile.offers(&request.name) {
            return Ok(Outcome {
                result: failure(&unknown_tool()),
                code: Some(ErrorCode::CommandNotFound),
            });
        }
        let bound = self.bound_for(&request.name, bound);
        let tools = Arc::clone(&self.tools);
        let principal = self.principal;
        let name = request.name.clone();
        let result = tokio::task::spawn_blocking(move || {
            Self::run(
                &tools,
                (principal, &client, bound),
                &name,
                request.arguments,
            )
        })
        .await
        .map_err(|_| {
            ErrorData::internal_error(ErrorCode::UnexpectedInternalError.description(), None)
        })?;
        let code = result
            .is_error
            .unwrap_or(false)
            .then(|| code_of(&result))
            .flatten();
        Ok(Outcome { result, code })
    }
}

impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new(SERVER_NAME, SERVER_VERSION))
        .with_instructions(self.instructions.clone())
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        // Only the tools the caller may run, so the list is no oracle either (ADR 0044).
        let tools = Arc::clone(&self.tools);
        let bound = bound_project(&context);
        async move {
            // The settings are read from the database: off the thread of the protocol.
            let switched_off =
                tokio::task::spawn_blocking(move || tools.tools_off_for((None, bound), true))
                    .await
                    .unwrap_or_else(|_| crate::tools::nothing_but_the_rules());
            let tools = self
                .definitions
                .iter()
                .filter(|tool| {
                    self.switched_on()
                        && !switched_off.contains(&tool.name.as_ref())
                        && access::require(&self.principal, required_permission(&tool.name)).is_ok()
                })
                .cloned()
                .collect();
            Ok(ListToolsResult {
                tools,
                ..ListToolsResult::default()
            })
        }
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        // Nothing while the switch is off or without the right to read, like the tool list.
        let listed = if self.resources_allowed() {
            self.resource_entries(self.only_project(&context))
        } else {
            Ok(Vec::new())
        };
        std::future::ready(listed.map(|resources| ListResourcesResult {
            resources,
            ..ListResourcesResult::default()
        }))
    }

    fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourceTemplatesResult, ErrorData>> + Send + '_ {
        let templates = if self.resources_allowed() {
            self.resource_texts
                .iter()
                .map(|(kind, text)| {
                    ResourceTemplate::new(kind.template(), kind.name())
                        .with_description(text.clone())
                        .with_mime_type(RESOURCE_MIME_TYPE)
                })
                .collect()
        } else {
            Vec::new()
        };
        std::future::ready(Ok(ListResourceTemplatesResult {
            resource_templates: templates,
            ..ListResourceTemplatesResult::default()
        }))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let _running = self.running.begin(&drain::id_key(&context.id));
        self.read_blocking(request.uri, &context)
            .await
            .map(Into::into)
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListPromptsResult, ErrorData>> + Send + '_ {
        // Nothing while the switch is off or without the right to read, like the tool list.
        let prompts = if self.resources_allowed() {
            self.prompts.iter().map(PromptEntry::definition).collect()
        } else {
            Vec::new()
        };
        std::future::ready(Ok(ListPromptsResult {
            prompts,
            ..ListPromptsResult::default()
        }))
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<GetPromptResponse, ErrorData>> + Send + '_ {
        std::future::ready(self.prompt(&request).map(Into::into))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.definitions
            .iter()
            .find(|tool| tool.name == name)
            .filter(|tool| {
                self.switched_on()
                    && access::require(&self.principal, required_permission(&tool.name)).is_ok()
            })
            .cloned()
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let _running = self.running.begin(&drain::id_key(&context.id));
        let bound = bound_project(&context);
        let pending = self.observed.as_ref().and_then(|observed| {
            let arguments = request.arguments.as_ref();
            Pending::begin(
                observed,
                observed.state(),
                &context,
                (&request.name, arguments),
            )
            .map(|pending| pending.with_default_project(bound.or(self.tools.default_project_id())))
        });
        let outcome = if self.switched_on() {
            self.run_blocking(request, (client_name(&context), bound))
                .await?
        } else {
            Outcome {
                result: failure(&McpError::SwitchedOff),
                code: Some(ErrorCode::McpSwitchedOff),
            }
        };
        if let (Some(observed), Some(pending)) = (&self.observed, pending) {
            observed.observer.record(pending.finish(&outcome));
        }
        Ok(outcome.result.into())
    }
}
