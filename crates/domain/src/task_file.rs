//! The task file of a branch, `.codeskimr/task.md` (ADR 0315): a free text and the modules and
//! symbols the work may touch. The file is text of the agent or a person and never trusted: it is
//! read once, line by line, cut to fixed limits and shown as text, never run and never put into an
//! AI prompt.

use crate::consts::{
    TASK_FILE_DEBUG_ENTRIES, TASK_FILE_DEBUG_NAME, TASK_FILE_ENTRY_CHARS,
    TASK_FILE_HEADING_MAX_LEVEL, TASK_FILE_HEADING_PREFIX, TASK_FILE_INVISIBLE,
    TASK_FILE_LINE_BREAK, TASK_FILE_MAX_ENTRIES, TASK_FILE_MODULE_PREFIX, TASK_FILE_SYMBOL_PREFIX,
    TASK_FILE_TEXT_CHARS,
};

/// What the task file of a branch says.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct TaskFile {
    /// The first paragraph after the leading headings, cut to [`TASK_FILE_TEXT_CHARS`] characters.
    pub text: String,
    /// The modules the work may change, in the order of the file.
    pub modules: Vec<String>,
    /// The symbols the work is expected to change, in the order of the file.
    pub symbols: Vec<String>,
}

/// The text of a task file is untrusted: `Debug` shows only how many entries there are.
impl std::fmt::Debug for TaskFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(TASK_FILE_DEBUG_NAME)
            .field(
                TASK_FILE_DEBUG_ENTRIES,
                &(self.modules.len() + self.symbols.len()),
            )
            .finish_non_exhaustive()
    }
}

/// Whether a character may not stay in the text: a control character or an invisible format
/// character.
#[must_use]
pub fn is_hidden(each: char) -> bool {
    each.is_control()
        || TASK_FILE_INVISIBLE
            .iter()
            .any(|range| range.contains(&each))
}

/// The text without control characters other than the line break.
#[must_use]
pub fn clean(text: &str) -> String {
    text.lines()
        .map(|line| {
            line.chars()
                .filter(|each| !is_hidden(*each))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(TASK_FILE_LINE_BREAK)
}

/// Whether a line before the text is empty or a heading (`# Task`): one to six `#` and then a blank
/// or the end of the line. `#2636 Discount` starts with a ticket and is text. Agents begin the
/// file with a heading.
fn is_blank_or_heading(line: &str) -> bool {
    let line = line.trim();
    let rest = line.trim_start_matches(TASK_FILE_HEADING_PREFIX);
    let level = line.len() - rest.len();
    line.is_empty()
        || (level > 0
            && level <= TASK_FILE_HEADING_MAX_LEVEL
            && rest.chars().next().is_none_or(char::is_whitespace))
}

/// The name after `prefix` in `line`, if the line has it: trimmed, not empty, at most
/// [`TASK_FILE_ENTRY_CHARS`] characters and without control characters.
fn entry<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    let name = line.trim().strip_prefix(prefix)?.trim();
    let usable = !name.is_empty()
        && name.chars().count() <= TASK_FILE_ENTRY_CHARS
        && !name.chars().any(is_hidden);
    usable.then_some(name)
}

impl TaskFile {
    /// Reads the text of a file. The caller has already refused a file over its byte limit. The
    /// first paragraph is the free text; after it, a line `module: <name>` or `symbol: <name>`
    /// names an entry (at most [`TASK_FILE_MAX_ENTRIES`] of both together); every other line is
    /// ignored.
    #[must_use]
    pub fn parse(content: &str) -> Self {
        let mut lines = content.lines().skip_while(|line| is_blank_or_heading(line));
        let paragraph: Vec<&str> = lines
            .by_ref()
            .take_while(|line| !line.trim().is_empty())
            .collect();
        let text: String = clean(&paragraph.join(TASK_FILE_LINE_BREAK))
            .chars()
            .take(TASK_FILE_TEXT_CHARS)
            .collect();
        let mut file = Self {
            text,
            ..Self::default()
        };
        for line in lines {
            if file.modules.len() + file.symbols.len() >= TASK_FILE_MAX_ENTRIES {
                break;
            }
            if let Some(name) = entry(line, TASK_FILE_MODULE_PREFIX) {
                file.modules.push(name.to_owned());
            } else if let Some(name) = entry(line, TASK_FILE_SYMBOL_PREFIX) {
                file.symbols.push(name.to_owned());
            }
        }
        file
    }
}
