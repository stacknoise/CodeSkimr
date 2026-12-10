//! Colouring code with the `highlights.scm` of a language pack (blueprint 8.1, ADR 0064).
//!
//! The highlighter reads only the grammar and `highlights.scm` of a pack, never the symbol,
//! reference or metric queries, so asking for colours does not pay the load time that ADR 0063
//! budgets. A language is prepared when a file of it is first coloured.

use std::cell::Cell;
use std::collections::HashMap;
use std::fs;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use codeskimr_application::ports::{Coloured, SyntaxHighlighter, TokenClass, TokenSpan};
use codeskimr_domain::RelativePath;
use tree_sitter::{ParseOptions, ParseState, Parser, Query, QueryCursor, StreamingIterator};

use crate::consts::{
    CAPTURE_PART_SEPARATOR, FRAGMENT_MAX_LINES, HIGHLIGHT_ATTRIBUTE, HIGHLIGHT_COMMENT,
    HIGHLIGHT_CONSTANT, HIGHLIGHT_FUNCTION, HIGHLIGHT_KEYWORD, HIGHLIGHT_LABEL,
    HIGHLIGHT_LINES_PER_STEP, HIGHLIGHT_NUMBER, HIGHLIGHT_QUERY_FILE, HIGHLIGHT_STRING,
    HIGHLIGHT_TAG, HIGHLIGHT_TIMEOUT, HIGHLIGHT_TIMEOUT_MAX, HIGHLIGHT_TIMEOUT_PER_STEP,
    HIGHLIGHT_TYPE, HIGHLIGHT_VARIABLE_BUILTIN, LINE_BREAK, PATH_DOT,
};
use crate::grammar;
use crate::manifest::{FragmentFrame, PackManifest};
use crate::packs::pack_dirs;

/// The class a capture of `highlights.scm` stands for; `None` for a capture the UI does not colour.
fn class_of(capture: &str) -> Option<TokenClass> {
    if capture == HIGHLIGHT_VARIABLE_BUILTIN {
        return Some(TokenClass::Keyword);
    }
    let head = capture
        .split(CAPTURE_PART_SEPARATOR)
        .next()
        .unwrap_or(capture);
    match head {
        HIGHLIGHT_COMMENT => Some(TokenClass::Comment),
        HIGHLIGHT_STRING => Some(TokenClass::String),
        HIGHLIGHT_NUMBER | HIGHLIGHT_CONSTANT => Some(TokenClass::Number),
        HIGHLIGHT_KEYWORD => Some(TokenClass::Keyword),
        HIGHLIGHT_TYPE | HIGHLIGHT_TAG => Some(TokenClass::Type),
        HIGHLIGHT_FUNCTION => Some(TokenClass::Function),
        HIGHLIGHT_ATTRIBUTE | HIGHLIGHT_LABEL => Some(TokenClass::Attribute),
        _ => None,
    }
}

/// How long the highlighter may take for `text`: a base time, plus a step for every block of
/// lines, up to the cap, so that a long declaration is coloured whole (#1340).
fn time_limit(text: &str, cap: std::time::Duration) -> std::time::Duration {
    let lines = text.matches(LINE_BREAK).count();
    let steps = u32::try_from(lines / HIGHLIGHT_LINES_PER_STEP).unwrap_or(u32::MAX);
    HIGHLIGHT_TIMEOUT
        .saturating_add(HIGHLIGHT_TIMEOUT_PER_STEP.saturating_mul(steps))
        .min(cap)
}

/// Grammar and compiled `highlights.scm` of one language.
struct Colours {
    language: tree_sitter::Language,
    query: Query,
    /// The class of each capture of the query, by index; `None` means plain.
    classes: Vec<Option<TokenClass>>,
}

impl Colours {
    fn load(grammar_name: &str, dir: &Path) -> Option<Self> {
        let language = grammar::builtin(grammar_name)?;
        let source = fs::read_to_string(dir.join(HIGHLIGHT_QUERY_FILE)).ok()?;
        let query = Query::new(&language, &source).ok()?;
        let classes = query
            .capture_names()
            .iter()
            .map(|name| class_of(name))
            .collect();
        Some(Self {
            language,
            query,
            classes,
        })
    }

    /// The syntax tree of `text`, or why there is none: it took longer than the limit or failed.
    fn parse_within(
        &self,
        text: &str,
        cap: std::time::Duration,
    ) -> Result<tree_sitter::Tree, Stop> {
        let mut parser = Parser::new();
        parser
            .set_language(&self.language)
            .map_err(|_| Stop::Failed)?;
        let timed_out = Cell::new(false);
        let limit = time_limit(text, cap);
        let started = Instant::now();
        let mut late = |_: &ParseState| {
            if started.elapsed() > limit {
                timed_out.set(true);
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let mut input =
            |at: usize, _: tree_sitter::Point| text.as_bytes().get(at..).unwrap_or_default();
        let options = ParseOptions::new().progress_callback(&mut late);
        parser
            .parse_with_options(&mut input, None, Some(options))
            .ok_or(if timed_out.get() {
                Stop::TimedOut
            } else {
                Stop::Failed
            })
    }

    /// The class of every byte of `text`; where captures overlap, the later one (the more
    /// specific, as it lies inside the earlier) wins.
    fn paint(&self, text: &str, cap: std::time::Duration) -> Result<Painted, Stop> {
        let tree = self.parse_within(text, cap)?;
        let clean = !tree.root_node().has_error();
        let mut bytes = vec![None; text.len()];
        let mut cursor = QueryCursor::new();
        let mut captures = cursor.captures(&self.query, tree.root_node(), text.as_bytes());
        while let Some((found, which)) = captures.next() {
            let Some(capture) = found.captures().get(*which) else {
                continue;
            };
            let class = self.classes.get(capture.index as usize).copied().flatten();
            if let Some(slice) = bytes.get_mut(capture.node.byte_range()) {
                slice.fill(class);
            }
        }
        Ok(Painted { bytes, clean })
    }

    /// The class of every byte of `lines`. A short piece (a fragment) is tried first inside the
    /// frames of its pack, because the signature of an interface method is no method for the
    /// grammar alone: C# reads `Type Name(Type arg);` as a local function and colours no method.
    /// The first frame that parses without a syntax error wins and is cut away again; without
    /// one, or for a whole file, the piece is coloured as it is, with one parse.
    fn paint_lines(
        &self,
        lines: &[String],
        frames: &[FragmentFrame],
        cap: std::time::Duration,
    ) -> Result<Vec<Option<TokenClass>>, Stop> {
        let piece = lines.join(LINE_BREAK);
        let tried = if lines.len() <= FRAGMENT_MAX_LINES {
            frames
        } else {
            &[]
        };
        for frame in tried {
            let text = format!("{}{piece}{}", frame.before, frame.after);
            if let Some(found) = self.paint(&text, cap).ok().filter(|found| found.clean) {
                let from = frame.before.len();
                return found
                    .bytes
                    .get(from..from + piece.len())
                    .map(<[_]>::to_vec)
                    .ok_or(Stop::Failed);
            }
        }
        self.paint(&piece, cap).map(|alone| alone.bytes)
    }
}

/// Why a piece got no colours.
enum Stop {
    /// The parse took longer than the time limit (#1386).
    TimedOut,
    /// The grammar could not be set or the parser gave nothing.
    Failed,
}

/// The class of every byte of a text, and whether the grammar parsed it without a syntax error.
struct Painted {
    bytes: Vec<Option<TokenClass>>,
    clean: bool,
}

/// One installed language: what the highlighter needs to find and prepare its colours.
struct Language {
    grammar: String,
    dir: PathBuf,
    frames: Vec<FragmentFrame>,
    colours: OnceLock<Option<Colours>>,
}

/// Colours code with the `highlights.scm` of the packs below one folder.
pub struct TreeSitterHighlighter {
    languages: HashMap<String, Language>,
    /// File extension to the id of the language.
    by_extension: HashMap<String, String>,
    /// The most time one piece may take, however long it is; `HIGHLIGHT_TIMEOUT_MAX` unless a
    /// test sets less (#1390).
    cap: std::time::Duration,
}

impl TreeSitterHighlighter {
    /// Reads the manifest of every pack below `root`. A pack whose manifest cannot be read, or
    /// that has no `highlights.scm`, is left out: its code stays plain.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        let mut languages = HashMap::new();
        let mut by_extension = HashMap::new();
        for dir in pack_dirs(root).unwrap_or_default() {
            let Ok(manifest) = PackManifest::read(&dir) else {
                continue;
            };
            if !dir.join(HIGHLIGHT_QUERY_FILE).is_file() {
                continue;
            }
            for extension in &manifest.extensions {
                by_extension.insert(extension.to_lowercase(), manifest.id.clone());
            }
            languages.insert(
                manifest.id,
                Language {
                    grammar: manifest.grammar,
                    dir,
                    frames: manifest.fragment_frames,
                    colours: OnceLock::new(),
                },
            );
        }
        Self {
            languages,
            by_extension,
            cap: HIGHLIGHT_TIMEOUT_MAX,
        }
    }

    /// The same highlighter with a lower most time per piece. Meant for tests of the case that the
    /// highlighter gives up (#1390); a value above `HIGHLIGHT_TIMEOUT_MAX` is cut to it.
    #[must_use]
    pub fn with_time_cap(mut self, cap: std::time::Duration) -> Self {
        self.cap = cap.min(HIGHLIGHT_TIMEOUT_MAX);
        self
    }

    fn colours_of(&self, path: &RelativePath) -> Option<(&Colours, &[FragmentFrame])> {
        let (_, extension) = path.as_str().rsplit_once(PATH_DOT)?;
        let id = self.by_extension.get(&extension.to_lowercase())?;
        let language = self.languages.get(id)?;
        let colours = language
            .colours
            .get_or_init(|| Colours::load(&language.grammar, &language.dir))
            .as_ref()?;
        Some((colours, &language.frames))
    }
}

impl SyntaxHighlighter for TreeSitterHighlighter {
    fn colour(&self, path: &RelativePath, lines: &[String]) -> Coloured {
        let Some((colours, frames)) = self.colours_of(path) else {
            return Coloured::default();
        };
        match colours.paint_lines(lines, frames, self.cap) {
            Ok(bytes) => Coloured {
                spans: runs(lines, &bytes),
                gave_up: false,
            },
            Err(stop) => Coloured {
                spans: Vec::new(),
                gave_up: matches!(stop, Stop::TimedOut),
            },
        }
    }
}

/// The runs of equal class inside the lines, given the class of each byte of the joined text.
fn runs(lines: &[String], bytes: &[Option<TokenClass>]) -> Vec<TokenSpan> {
    let mut spans = Vec::new();
    let mut offset = 0;
    for (index, line) in lines.iter().enumerate() {
        let classes = bytes.get(offset..offset + line.len()).unwrap_or_default();
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        spans.extend(
            runs_of(classes)
                .into_iter()
                .map(|(start, end, class)| TokenSpan {
                    line: index,
                    start,
                    end,
                    class,
                }),
        );
        offset += line.len() + LINE_BREAK.len();
    }
    spans
}

/// The runs of one line: first byte, position after the last byte and class of every stretch of
/// equal, coloured bytes.
fn runs_of(classes: &[Option<TokenClass>]) -> Vec<(u32, u32, TokenClass)> {
    let mut found: Vec<(u32, u32, TokenClass)> = Vec::new();
    for (at, class) in classes.iter().enumerate() {
        let (Some(class), Ok(at)) = (class, u32::try_from(at)) else {
            continue;
        };
        match found.last_mut() {
            Some((_, end, last)) if *end == at && last == class => *end = at + 1,
            _ => found.push((at, at + 1, *class)),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(count: usize) -> String {
        "x\n".repeat(count)
    }

    #[test]
    fn a_short_piece_gets_the_base_time() {
        assert_eq!(
            time_limit(&lines(999), HIGHLIGHT_TIMEOUT_MAX),
            HIGHLIGHT_TIMEOUT
        );
    }

    #[test]
    fn every_block_of_lines_adds_a_step() {
        let two = HIGHLIGHT_TIMEOUT + HIGHLIGHT_TIMEOUT_PER_STEP * 2;
        assert_eq!(
            time_limit(&lines(2 * HIGHLIGHT_LINES_PER_STEP), HIGHLIGHT_TIMEOUT_MAX),
            two
        );
    }

    #[test]
    fn a_lower_cap_wins_over_the_steps() {
        let cap = std::time::Duration::from_millis(1);
        assert_eq!(time_limit(&lines(5 * HIGHLIGHT_LINES_PER_STEP), cap), cap);
    }

    #[test]
    fn the_time_never_passes_the_maximum() {
        assert_eq!(
            time_limit(&lines(1_000_000), HIGHLIGHT_TIMEOUT_MAX),
            HIGHLIGHT_TIMEOUT_MAX
        );
    }
}
