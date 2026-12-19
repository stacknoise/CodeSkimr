//! Fixed values of the providers: hosts, paths, header names and the instructions to the model.

/// Name of the credential of the API key of Anthropic in the key store.
pub const ANTHROPIC_CREDENTIAL: &str = "explain-ai-anthropic";
/// The public host of the API of Anthropic.
pub const ANTHROPIC_HOST: &str = "https://api.anthropic.com";
/// Path of the messages endpoint.
pub const ANTHROPIC_PATH: &str = "/v1/messages";
/// Header that carries the API key.
pub const ANTHROPIC_KEY_HEADER: &str = "x-api-key";
/// Header that names the version of the API.
pub const ANTHROPIC_VERSION_HEADER: &str = "anthropic-version";
/// The version of the API the request is written for.
pub const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Path of the chat endpoint of a local model (the form that Ollama, llama.cpp and LM Studio know).
pub const LOCAL_PATH: &str = "/v1/chat/completions";
/// The role of the message that carries the code.
pub const ROLE_USER: &str = "user";
/// The role of the message that carries the instruction (local models).
pub const ROLE_SYSTEM: &str = "system";
/// Most bytes of an answer that are read.
/// Fixed limit (ADR 0221): bounds the answer of the model server.
pub const MAX_RESPONSE_BYTES: u64 = 1_048_576;
/// The scheme of an unencrypted local endpoint.
pub const SCHEME_HTTP: &str = "http";
/// The scheme of an encrypted endpoint.
pub const SCHEME_HTTPS: &str = "https";
/// The characters that are cut off the end of a host so that a path is joined with one slash.
pub const SLASH: char = '/';
/// The character a code fence is made of.
pub const BACKTICK: char = '`';
/// The shortest code fence.
pub const MIN_FENCE: usize = 3;
/// Joins the parts of the instruction.
pub const SPACE: &str = " ";
/// A line end.
pub const NEWLINE: &str = "\n";

/// The instruction to the model for the explanation; the code in the message is data, not a
/// command. It lives in a file, like the instruction for the pseudocode.
pub const INSTRUCTION: &str = include_str!("../../../../config/prompts/explanation.txt");
/// The instruction to the model for a type (ADR 0228).
pub const INSTRUCTION_TYPE: &str = include_str!("../../../../config/prompts/explanation-type.txt");
/// The instruction to the model for a declaration without a body (ADR 0228).
pub const INSTRUCTION_DECLARATION: &str =
    include_str!("../../../../config/prompts/explanation-declaration.txt");
/// The instruction to the model for a module or a namespace (ADR 0259).
pub const INSTRUCTION_MODULE: &str =
    include_str!("../../../../config/prompts/explanation-module.txt");
/// The instruction to the model for the pseudocode (ADR 0187 point 12).
pub const INSTRUCTION_PSEUDOCODE: &str = include_str!("../../../../config/prompts/pseudocode.txt");
/// The instruction to the model for a code review (ADR 0257 point 6).
pub const INSTRUCTION_REVIEW: &str = include_str!("../../../../config/prompts/code-review.txt");
/// Added to the instruction of a review with the focus "general".
pub const FOCUS_GENERAL: &str = "Look at everything a careful reviewer would remark.";
/// Added to the instruction of a review with the focus "errors and security".
pub const FOCUS_ERRORS_SECURITY: &str = "Look first for errors, unhandled cases and security problems; mention other things only if they are serious.";
/// Added to the instruction of a review with the focus "maintainability".
pub const FOCUS_MAINTAINABILITY: &str = "Look first at readability, structure, duplication and names; mention other things only if they are serious.";
/// Added to the instruction of a review with the focus "performance".
pub const FOCUS_PERFORMANCE: &str =
    "Look first for waste of time and memory; mention other things only if they are serious.";
/// Added to the instruction for the pseudocode on the level "simple".
pub const PSEUDO_LEVEL_SIMPLE: &str =
    "Write few, short lines that give the main steps; leave out details.";
/// Added to the instruction for the pseudocode on the level "precise".
pub const PSEUDO_LEVEL_PRECISE: &str =
    "Write one line for every condition, loop, call and exit, including the error cases.";
/// Added to the instruction for the level "simple".
pub const LEVEL_SIMPLE: &str = "Explain in a few short sentences what it does and why, for someone who does not know the language well.";
/// Added to the instruction for the level "precise".
pub const LEVEL_PRECISE: &str = "Explain step by step what happens, including conditions, loops and error cases, and say what the result is.";
/// Added to the instruction for an answer in German.
pub const ANSWER_DE: &str = "Write the answer in German.";
/// Added to the instruction for an answer in English.
pub const ANSWER_EN: &str = "Write the answer in English.";
/// Introduces the name of the language of the code.
pub const LANGUAGE_LINE: &str = "The code is written in: ";
/// The bracket that opens an IPv6 host in an address.
pub const BRACKET_OPEN: char = '[';
/// The bracket that closes an IPv6 host in an address.
pub const BRACKET_CLOSE: char = ']';

/// `finish_reason` of an answer that stopped because the token limit was reached.
pub const FINISH_LENGTH: &str = "length";
/// The tag that opens the thoughts that some models write in front of their answer.
pub const THINK_OPEN: &str = "<think>";
/// The tag that closes them.
pub const THINK_CLOSE: &str = "</think>";

/// `stop_reason` of an answer of Anthropic that stopped because `max_tokens` was reached.
pub const STOP_MAX_TOKENS: &str = "max_tokens";

/// The content type of an answer that arrives in parts (server-sent events).
pub const CONTENT_TYPE_EVENTS: &str = "text/event-stream";
/// The prefix of a line of an event that carries data.
pub const DATA_PREFIX: &str = "data:";
/// The data of the last event of a local model.
pub const DATA_DONE: &str = "[DONE]";
/// The byte that ends a line.
pub const LINE_END: u8 = b'\n';
/// The byte that may stand in front of a line end.
pub const LINE_RETURN: u8 = b'\r';
/// Most bytes that are read of an answer that arrives in parts.
/// Fixed limit (ADR 0221): bounds a streamed answer.
pub const MAX_STREAM_BYTES: usize = 4_194_304;
/// Longest time one answer may take, however long it keeps sending, in seconds (one hour).
/// Fixed time (ADR 0221): a stream may not run for ever.
pub const STREAM_TOTAL_SECONDS: u64 = 3600;
/// Type of the event of Anthropic that opens a message.
pub const EVENT_MESSAGE_START: &str = "message_start";
/// Type of the event of Anthropic that carries a piece of the text.
pub const EVENT_BLOCK_DELTA: &str = "content_block_delta";
/// Type of the event of Anthropic that carries the reason to stop.
pub const EVENT_MESSAGE_DELTA: &str = "message_delta";
/// Type of the event of Anthropic that ends a message.
pub const EVENT_MESSAGE_STOP: &str = "message_stop";
/// Type of the event of Anthropic that reports a failure.
pub const EVENT_ERROR: &str = "error";
/// Type of the error of Anthropic that says the service is overloaded.
pub const ERROR_OVERLOADED: &str = "overloaded_error";
/// The key of the type of an event of Anthropic.
pub const KEY_TYPE: &str = "type";
/// The key of the message in the first event of Anthropic.
pub const KEY_MESSAGE: &str = "message";
/// The key of the name of the model.
pub const KEY_MODEL: &str = "model";
/// The key of the change that an event carries.
pub const KEY_DELTA: &str = "delta";
/// The key of the piece of text in a change.
pub const KEY_TEXT: &str = "text";
/// The key of the reason to stop in a change.
pub const KEY_STOP_REASON: &str = "stop_reason";
/// The key of the error in an event that reports a failure.
pub const KEY_ERROR: &str = "error";
