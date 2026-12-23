//! The check of a compilation database before `scip-clang` reads it (ADR 0186, point 3).
//!
//! `compile_commands.json` is foreign input: the project's own build writes it, so a flag in it
//! can load a compiler plugin, read a file through a response file or write outside the project.
//! The check keeps a positive list: every flag must be one the list names, every path must lie in
//! the project or in a system folder of the image, and the program must be a compiler. Anything
//! else refuses the whole database; nothing is repaired or skipped.

use serde_json::Value;

use crate::strict_json::Strict;

use crate::consts::{
    BACKSLASH, COMPILER_NAME_JOINER, COMPILER_NAME_PUNCTUATION, COMPILER_NAMES, CURRENT_SEGMENT,
    DOUBLE_QUOTE, FIELD_ARGUMENTS, FIELD_COMMAND, FIELD_DIRECTORY, FIELD_FILE, FIELD_OUTPUT,
    FLAG_PREFIXES, FLAG_START, FLAGS_EXACT, FORBIDDEN_W_PREFIXES, LANGUAGE_FLAG, LANGUAGES,
    OUTPUT_PREFIXES, PARENT_SEGMENT, PATH_PREFIXES, PATH_SEPARATOR, RESPONSE_FILE_START,
    SEPARATE_VALUE_FLAGS, SINGLE_QUOTE, SYSROOT_EQUALS, SYSTEM_ROOTS,
};

/// Writes the paths of a database made on the host the way the container sees them: every
/// occurrence of the project folder `host` in a text becomes `project`. An occurrence counts only
/// where the folder name ends (a separator, a blank, a quote or the end of the text), so
/// `/home/a/proj2` is no part of `/home/a/proj`. The result is what the indexer will read, and
/// it is what [`check_compile_db`] must be given.
///
/// # Errors
/// [`Rejection::NotJson`] if the text is no JSON or names a key twice.
pub fn rewrite_root(text: &str, host: &str, project: &str) -> Result<String, Rejection> {
    let Strict(mut value) = serde_json::from_str(text).map_err(|_| Rejection::NotJson)?;
    let plain = host.trim_end_matches(PATH_SEPARATOR).to_owned();
    let slashed = plain.replace(BACKSLASH, &PATH_SEPARATOR.to_string());
    let hosts = if slashed == plain {
        vec![plain]
    } else {
        vec![plain, slashed]
    };
    replace_in(&mut value, &hosts, project);
    serde_json::to_string(&value).map_err(|_| Rejection::NotJson)
}

fn replace_in(value: &mut Value, hosts: &[String], project: &str) {
    match value {
        Value::String(text) => {
            for host in hosts.iter().filter(|host| !host.is_empty()) {
                *text = replace_folder(text, host, project);
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| replace_in(item, hosts, project)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|item| replace_in(item, hosts, project)),
        _ => {}
    }
}

fn replace_folder(text: &str, host: &str, project: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(host) {
        let after = &rest[at + host.len()..];
        let ends = after.chars().next().is_none_or(|c| {
            c == PATH_SEPARATOR || c.is_whitespace() || c == SINGLE_QUOTE || c == DOUBLE_QUOTE
        });
        out.push_str(&rest[..at]);
        out.push_str(if ends { project } else { host });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Why a database is refused. `entry` is the position in the list, counted from 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    /// The text is no JSON.
    NotJson,
    /// The top level is not a list, or the list is empty.
    NoEntries,
    /// An entry lacks a field or holds a field of the wrong type.
    BadEntry {
        /// The position of the entry.
        entry: usize,
    },
    /// The command cannot be split into arguments (an open quote).
    BadQuoting {
        /// The position of the entry.
        entry: usize,
    },
    /// The program of the command is not a compiler.
    Program {
        /// The position of the entry.
        entry: usize,
        /// The program as written.
        program: String,
    },
    /// A flag that the positive list does not name, or a response file.
    Flag {
        /// The position of the entry.
        entry: usize,
        /// The flag as written.
        flag: String,
    },
    /// A path that leaves the project and the system folders.
    Path {
        /// The position of the entry.
        entry: usize,
        /// The path as written.
        path: String,
    },
}

/// Checks `text`, the content of a compilation database, for a project that lies at `project`
/// inside the container. Returns the number of entries.
///
/// # Errors
/// The first reason the database is refused.
pub fn check_compile_db(text: &str, project: &str) -> Result<usize, Rejection> {
    let Strict(value) = serde_json::from_str(text).map_err(|_| Rejection::NotJson)?;
    let entries = value
        .as_array()
        .filter(|list| !list.is_empty())
        .ok_or(Rejection::NoEntries)?;
    for (entry, item) in entries.iter().enumerate() {
        check_entry(entry, item, project)?;
    }
    Ok(entries.len())
}

fn check_entry(entry: usize, item: &Value, project: &str) -> Result<(), Rejection> {
    let bad = || Rejection::BadEntry { entry };
    let directory = item
        .get(FIELD_DIRECTORY)
        .and_then(Value::as_str)
        .ok_or_else(bad)?;
    let file = item
        .get(FIELD_FILE)
        .and_then(Value::as_str)
        .ok_or_else(bad)?;
    let both_or_none = item.get(FIELD_COMMAND).is_some() == item.get(FIELD_ARGUMENTS).is_some();
    if !directory.starts_with(PATH_SEPARATOR) || both_or_none {
        return Err(bad());
    }
    let words = words_of(entry, item)?;
    let inside = Location {
        entry,
        directory,
        project,
    };
    if let Some(output) = item.get(FIELD_OUTPUT) {
        inside.project_path(output.as_str().ok_or_else(bad)?)?;
    }
    inside.project_path(file)?;
    inside.project_path(directory)?;
    let (program, flags) = words.split_first().ok_or_else(bad)?;
    check_program(entry, program)?;
    check_flags(&inside, flags)
}

/// The arguments of an entry, from `arguments` or from the split `command`.
fn words_of(entry: usize, item: &Value) -> Result<Vec<String>, Rejection> {
    let bad = || Rejection::BadEntry { entry };
    if let Some(list) = item.get(FIELD_ARGUMENTS) {
        return list
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(|word| word.as_str().map(str::to_owned).ok_or_else(bad))
            .collect();
    }
    let command = item
        .get(FIELD_COMMAND)
        .and_then(Value::as_str)
        .ok_or_else(bad)?;
    split_words(command).ok_or(Rejection::BadQuoting { entry })
}

/// Splits the way the indexer does (the GNU rules of the LLVM command line tokenizer): outside
/// quotes a backslash makes the next character plain; inside single quotes everything is plain;
/// inside double quotes a backslash only protects `"` and `\`. The check must see the same words
/// the indexer will see, or a flag could pass unnoticed. `None` for an open quote.
fn split_words(text: &str) -> Option<Vec<String>> {
    let mut split = Splitter::default();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (split.quote, c) {
            (Some(open), c) if c == open => split.quote = None,
            (None, BACKSLASH) => split.push(chars.next()?),
            (Some(DOUBLE_QUOTE), BACKSLASH)
                if chars
                    .peek()
                    .is_some_and(|n| *n == DOUBLE_QUOTE || *n == BACKSLASH) =>
            {
                split.push(chars.next()?);
            }
            (None, SINGLE_QUOTE | DOUBLE_QUOTE) => {
                split.quote = Some(c);
                split.started = true;
            }
            (None, c) if c.is_whitespace() => split.end_word(),
            (_, c) => split.push(c),
        }
    }
    split.finish()
}

/// The state of [`split_words`].
#[derive(Default)]
struct Splitter {
    words: Vec<String>,
    word: String,
    started: bool,
    quote: Option<char>,
}

impl Splitter {
    fn push(&mut self, c: char) {
        self.word.push(c);
        self.started = true;
    }

    fn end_word(&mut self) {
        if self.started {
            self.words.push(std::mem::take(&mut self.word));
            self.started = false;
        }
    }

    fn finish(mut self) -> Option<Vec<String>> {
        if self.quote.is_some() {
            return None;
        }
        self.end_word();
        Some(self.words)
    }
}

/// The program must be a compiler, named by its bare name or by a path in a system folder of the
/// image (`gcc`, `x86_64-linux-gnu-g++-13`, `/usr/bin/clang-18`). A path into the project is
/// refused: the driver reads configuration files that lie next to its program, and those could
/// hold flags that this check never sees.
fn check_program(entry: usize, program: &str) -> Result<(), Rejection> {
    let refused = || Rejection::Program {
        entry,
        program: program.to_owned(),
    };
    let (folder, name) = program
        .rsplit_once(PATH_SEPARATOR)
        .map_or((None, program), |(folder, name)| (Some(folder), name));
    let plain = |c: char| c.is_ascii_alphanumeric() || COMPILER_NAME_PUNCTUATION.contains(c);
    let numbered = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let known = name
        .split(COMPILER_NAME_JOINER)
        .any(|part| COMPILER_NAMES.contains(&part));
    let tail_fits = name
        .rsplit(COMPILER_NAME_JOINER)
        .next()
        .is_some_and(|last| COMPILER_NAMES.contains(&last) || numbered(last));
    let in_system = folder.is_none_or(|folder| {
        let at = Location {
            entry,
            directory: folder,
            project: folder,
        };
        folder.starts_with(PATH_SEPARATOR)
            && SYSTEM_ROOTS.iter().any(|root| at.lies_in(folder, root))
    });
    if known && tail_fits && in_system && name.chars().all(plain) {
        Ok(())
    } else {
        Err(refused())
    }
}

/// Where an entry runs: relative paths are taken from `directory`.
struct Location<'a> {
    entry: usize,
    directory: &'a str,
    project: &'a str,
}

impl Location<'_> {
    fn path_error(&self, path: &str) -> Rejection {
        Rejection::Path {
            entry: self.entry,
            path: path.to_owned(),
        }
    }

    fn flag_error(&self, flag: &str) -> Rejection {
        Rejection::Flag {
            entry: self.entry,
            flag: flag.to_owned(),
        }
    }

    /// The path without `.` and `..`; `None` if it climbs above the root.
    fn resolve(&self, path: &str) -> Option<Vec<String>> {
        let full = if path.starts_with(PATH_SEPARATOR) {
            path.to_owned()
        } else {
            [self.directory, path].join(&PATH_SEPARATOR.to_string())
        };
        let mut parts: Vec<String> = Vec::new();
        for part in full
            .split(PATH_SEPARATOR)
            .filter(|p| !p.is_empty() && *p != CURRENT_SEGMENT)
        {
            if part == PARENT_SEGMENT {
                parts.pop()?;
            } else {
                parts.push(part.to_owned());
            }
        }
        Some(parts)
    }

    fn lies_in(&self, path: &str, root: &str) -> bool {
        let root_parts: Vec<&str> = root
            .split(PATH_SEPARATOR)
            .filter(|p| !p.is_empty())
            .collect();
        self.resolve(path).is_some_and(|parts| {
            parts.len() >= root_parts.len() && parts.iter().zip(&root_parts).all(|(a, b)| a == b)
        })
    }

    /// A path that must lie in the project.
    fn project_path(&self, path: &str) -> Result<(), Rejection> {
        if self.lies_in(path, self.project) {
            Ok(())
        } else {
            Err(self.path_error(path))
        }
    }

    /// A path that may also lie in a system folder of the image.
    fn readable_path(&self, path: &str) -> Result<(), Rejection> {
        let system = SYSTEM_ROOTS.iter().any(|root| self.lies_in(path, root));
        if system {
            Ok(())
        } else {
            self.project_path(path)
        }
    }
}

fn check_flags(at: &Location<'_>, flags: &[String]) -> Result<(), Rejection> {
    let mut rest = flags.iter();
    while let Some(flag) = rest.next() {
        if flag.starts_with(RESPONSE_FILE_START) {
            return Err(at.flag_error(flag));
        }
        if !flag.starts_with(FLAG_START) {
            at.project_path(flag)?;
        } else if flag == LANGUAGE_FLAG {
            let language = rest.next().ok_or_else(|| at.flag_error(flag))?;
            if !LANGUAGES.contains(&language.as_str()) {
                return Err(at.flag_error(language));
            }
        } else if let Some(value) = path_value(flag, PATH_PREFIXES) {
            let path = take_value(value, &mut rest).ok_or_else(|| at.flag_error(flag))?;
            at.readable_path(path)?;
        } else if let Some(value) = path_value(flag, OUTPUT_PREFIXES) {
            let path = take_value(value, &mut rest).ok_or_else(|| at.flag_error(flag))?;
            at.project_path(path)?;
        } else if let Some(path) = flag.strip_prefix(SYSROOT_EQUALS) {
            at.readable_path(path)?;
        } else if SEPARATE_VALUE_FLAGS.contains(&flag.as_str()) {
            rest.next().ok_or_else(|| at.flag_error(flag))?;
        } else if !allowed_alone(flag) {
            return Err(at.flag_error(flag));
        }
    }
    Ok(())
}

/// The value written after `flag` in the same argument; `Some("")` if the value is the next argument.
fn path_value<'a>(flag: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes.iter().find_map(|prefix| flag.strip_prefix(prefix))
}

/// The value of a flag: the rest of its argument, or the next argument if the rest is empty.
fn take_value<'a>(attached: &'a str, rest: &mut std::slice::Iter<'a, String>) -> Option<&'a str> {
    if attached.is_empty() {
        rest.next().map(String::as_str)
    } else {
        Some(attached)
    }
}

fn allowed_alone(flag: &str) -> bool {
    if FORBIDDEN_W_PREFIXES.iter().any(|bad| flag.starts_with(bad)) {
        return false;
    }
    FLAGS_EXACT.contains(&flag) || FLAG_PREFIXES.iter().any(|prefix| flag.starts_with(prefix))
}

#[cfg(test)]
#[path = "compile_db_tests.rs"]
mod tests;
