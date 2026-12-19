//! The text that is sent for a module or a namespace (ADR 0259): an overview of its direct
//! children, no code.
//!
//! The first line is the qualified name; then comes one line per child with its kind, its signature
//! (never a value: no initial value, no default value, no attribute argument) and the first line of
//! its documentation. A child whose declaring file has a sensitive name is left out and counted.
//! The children are sorted, so the text and its digest are the same on every run. Pure functions:
//! reading the index and the check for secrets are the business of the command.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, SymbolKey};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{SnapshotId, SymbolId};
use serde::Serialize;

use crate::consts::{
    LINE_JOIN, OVERVIEW_ANGLE_CLOSE, OVERVIEW_ANGLES, OVERVIEW_ARROW_START, OVERVIEW_ASSIGN,
    OVERVIEW_ATTRIBUTE_MARKS, OVERVIEW_BLANK, OVERVIEW_BODY_OPEN, OVERVIEW_CLOSE, OVERVIEW_COMMA,
    OVERVIEW_DOC_END, OVERVIEW_DOC_MARKS, OVERVIEW_DOC_MAX_CHARS, OVERVIEW_DOC_SEPARATOR,
    OVERVIEW_HEAD_END, OVERVIEW_LAMBDA, OVERVIEW_LINE_MARK, OVERVIEW_LIST_CLOSE,
    OVERVIEW_MAX_WALKED, OVERVIEW_NOT_ASSIGN, OVERVIEW_OPEN, OVERVIEW_QUOTES,
    OVERVIEW_SIGNATURE_MAX_CHARS, OVERVIEW_SIGNS, OVERVIEW_SPACE, OVERVIEW_VALUE_COLON,
};
use crate::explain_review_text::{name_matches, sensitive_patterns};

/// One direct child of the module as the index holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child {
    /// The kind, as its label.
    pub kind: &'static str,
    /// The simple name.
    pub name: String,
    /// The signature as written, if any.
    pub signature: Option<String>,
    /// The documentation comment, if any.
    pub doc: Option<String>,
    /// The file that declares the child; it is only used to leave out a sensitive file and is
    /// never part of the text.
    pub path: String,
}

/// The limits of an overview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Most characters of the text that is sent.
    pub max_chars: usize,
    /// Most characters of the doc line of a child.
    pub doc_chars: usize,
    /// Most characters of the signature of a child.
    pub signature_chars: usize,
}

/// What the overview of a module is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    /// The text that is sent: the name and as many children as fit.
    pub payload: String,
    /// The text of all children that may be sent, not cut by `max_chars`; its digest tells whether
    /// the module changed.
    pub whole: String,
    /// How many children are in `payload`.
    pub shown: usize,
    /// How many children may be sent (the sensitive ones are not counted).
    pub total: usize,
    /// How many children were left out because their file has a sensitive name.
    pub left_out: usize,
}

/// The children of a module that the overview names, so that the preview can say "n of m".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChildrenOut {
    /// How many children are in the text that is sent.
    pub shown: u32,
    /// How many children may be sent.
    pub total: u32,
    /// How many were left out because their file has a sensitive name.
    pub left_out: u32,
    /// Whether the build stopped at its limit, so that `total` can be too small.
    pub capped: bool,
}

/// What the preview of a module needs: the text that is sent, the whole text for the digest of the
/// module and what the preview says about the children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleText {
    /// The text that is sent.
    pub payload: String,
    /// The text of all children that may be sent.
    pub whole: String,
    /// The counts of the children.
    pub children: ChildrenOut,
}

/// Where the module is in the index.
#[derive(Clone, Copy)]
pub struct Place<'a> {
    /// The index of the scan.
    pub index: &'a dyn CodeIndex,
    /// The snapshot that is read.
    pub snapshot: SnapshotId,
    /// The module.
    pub id: SymbolId,
}

/// The overview of the module `name` at `place`, built from the index and reading no file. A module
/// with no child that may be sent has nothing to explain (`SymbolHasNoBody`), and one of which not
/// even the first child fits is too long (`SymbolTooLongToSend`).
///
/// # Errors
/// The two cases above.
pub fn module_text(
    place: Place<'_>,
    name: &str,
    max_chars: usize,
) -> Result<ModuleText, CodedError> {
    let (children, capped) =
        children_of(place.index, place.snapshot, place.id, OVERVIEW_MAX_WALKED);
    let limits = Limits {
        max_chars,
        doc_chars: OVERVIEW_DOC_MAX_CHARS,
        signature_chars: OVERVIEW_SIGNATURE_MAX_CHARS,
    };
    let overview = build(name, &children, &limits);
    if overview.total == 0 {
        return Err(CodedError::new(ErrorCode::SymbolHasNoBody));
    }
    if overview.shown == 0 {
        return Err(CodedError::new(ErrorCode::SymbolTooLongToSend));
    }
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    Ok(ModuleText {
        payload: overview.payload,
        whole: overview.whole,
        children: ChildrenOut {
            shown: count(overview.shown),
            total: count(overview.total),
            left_out: count(overview.left_out),
            capped,
        },
    })
}

/// The direct children of the module `id` in `snapshot` as the index holds them, at most `max`; the
/// flag says that there were more. A child that cannot be read is left out.
#[must_use]
pub fn children_of(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    id: SymbolId,
    max: usize,
) -> (Vec<Child>, bool) {
    let members = index
        .symbol(snapshot, &SymbolKey::Id(id))
        .ok()
        .flatten()
        .map(|detail| detail.members)
        .unwrap_or_default();
    let capped = members.len() > max;
    let children = members
        .iter()
        .take(max)
        .filter_map(|member| index.symbol_card(snapshot, member.id).ok().flatten())
        .map(|detail| Child {
            kind: detail.symbol.kind.label(),
            name: detail.symbol.name.to_string(),
            signature: detail.symbol.signature,
            doc: detail.symbol.doc,
            path: detail.path.to_string(),
        })
        .collect();
    (children, capped)
}

/// Replaces line breaks and control characters, so that a child is exactly one line.
fn one_line(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() { OVERVIEW_BLANK } else { c })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(&OVERVIEW_SPACE.to_string())
}

/// The first `max` characters of `text`.
fn cut(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Whether the `=` at `at` of `chars` is an assignment and not part of `==`, `=>`, `<=` and the like.
fn is_assignment(chars: &[char], at: usize) -> bool {
    let before = at.checked_sub(1).and_then(|i| chars.get(i));
    let after = chars.get(at + 1);
    !before.is_some_and(|c| OVERVIEW_NOT_ASSIGN.contains(c))
        && !after.is_some_and(|c| OVERVIEW_NOT_ASSIGN.contains(c))
}

/// Whether a default value starts at `at`: an `=` that is an assignment, or the colon of a keyword
/// parameter that is followed by a number.
fn starts_value(chars: &[char], at: usize, depth: usize) -> bool {
    match chars.get(at) {
        Some(&OVERVIEW_ASSIGN) => is_assignment(chars, at),
        Some(&OVERVIEW_VALUE_COLON) => depth > 0 && number_follows(chars, at),
        _ => false,
    }
}

/// Whether a number follows the colon at `at`: a keyword default as in `def f(b: 4711)`.
fn number_follows(chars: &[char], at: usize) -> bool {
    chars
        .iter()
        .skip(at + 1)
        .find(|c| !c.is_whitespace())
        .is_some_and(|c| c.is_ascii_digit() || OVERVIEW_SIGNS.contains(c))
}

/// The signature without values: attribute groups at the front, bodies, initial values and default
/// values are taken away. A signature that holds a quote is dropped as a whole, since a string is a
/// value that cannot be told from a name.
#[must_use]
pub fn plain_signature(signature: &str) -> Option<String> {
    if signature.contains(OVERVIEW_QUOTES) || signature.contains(OVERVIEW_LAMBDA) {
        return None;
    }
    let chars: Vec<char> = one_line(signature).chars().collect();
    let mut out = String::new();
    let mut scan = Scan::default();
    for (at, &c) in chars.iter().enumerate() {
        if !scan.step((&chars, at), c, &mut out) {
            break;
        }
    }
    let plain = strip_attributes(out.trim());
    (!scan.unsure && !plain.is_empty()).then_some(plain)
}

/// Walk state of `plain_signature`: bracket depth and whether a default is being skipped.
#[derive(Default)]
struct Scan {
    depth: usize,
    skipping: bool,
    skip_depth: usize,
    /// An angle bracket inside a default value: it may be a comparison, so the signature is dropped.
    unsure: bool,
}

impl Scan {
    /// Handles one character; `false` means the signature ends here.
    fn step(&mut self, (chars, at): (&[char], usize), c: char, out: &mut String) -> bool {
        if self.depth == 0 && (c == OVERVIEW_BODY_OPEN || c == OVERVIEW_ASSIGN) {
            return false;
        }
        if !self.skipping && starts_value(chars, at, self.depth) {
            self.skipping = true;
            self.skip_depth = self.depth;
            out.truncate(out.trim_end().len());
        }
        let arrow = at
            .checked_sub(1)
            .and_then(|i| chars.get(i))
            .is_some_and(|p| OVERVIEW_ARROW_START.contains(p));
        self.track(c, arrow);
        if !self.skipping {
            out.push(c);
        }
        true
    }

    /// Updates depth and the skipping flag for one character. A default value ends at a comma or
    /// at the closing bracket of the list it stands in, never inside its own brackets.
    fn track(&mut self, c: char, arrow: bool) {
        let at_value_level = self.skipping && self.depth == self.skip_depth;
        if at_value_level && (c == OVERVIEW_COMMA || OVERVIEW_LIST_CLOSE.contains(&c)) {
            self.skipping = false;
        }
        let angle = OVERVIEW_ANGLES.contains(&c);
        if self.skipping && angle {
            self.unsure |= !(arrow && c == OVERVIEW_ANGLE_CLOSE);
        } else if OVERVIEW_OPEN.contains(&c) {
            self.depth += 1;
        } else if OVERVIEW_CLOSE.contains(&c) && !(arrow && c == OVERVIEW_ANGLE_CLOSE) {
            self.depth = self.depth.saturating_sub(1);
        }
    }
}

/// Takes the attribute or annotation groups away from the front of a signature.
fn strip_attributes(signature: &str) -> String {
    let mut rest = signature.trim_start();
    while rest.starts_with(OVERVIEW_ATTRIBUTE_MARKS) {
        let mut depth = 0usize;
        let mut end = rest.len();
        for (at, c) in rest.char_indices() {
            if OVERVIEW_OPEN.contains(&c) {
                depth += 1;
            } else if OVERVIEW_CLOSE.contains(&c) {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end = at + c.len_utf8();
                    break;
                }
            } else if c.is_whitespace() && depth == 0 && at > 0 {
                end = at;
                break;
            }
        }
        rest = rest.get(end..).unwrap_or_default().trim_start();
    }
    rest.trim().to_owned()
}

/// The first line of a documentation comment without the marks of the comment.
fn doc_line(doc: &str, max: usize) -> Option<String> {
    let first = doc
        .lines()
        .map(str::trim)
        .map(|line| {
            let mut line = line;
            for mark in OVERVIEW_DOC_MARKS {
                line = line.trim_start_matches(mark).trim_start();
            }
            line.trim_end_matches(OVERVIEW_DOC_END).trim()
        })
        .find(|line| !line.is_empty())?;
    Some(cut(&one_line(first), max))
}

/// The line of a child: its kind, its signature (or its name) and its doc line.
fn child_line(child: &Child, limits: &Limits) -> String {
    let name = one_line(&child.name);
    let signature = child
        .signature
        .as_deref()
        .and_then(plain_signature)
        .map(|plain| cut(&plain, limits.signature_chars))
        .filter(|plain| plain.contains(&name));
    let subject = signature.unwrap_or(name);
    let mut line = [OVERVIEW_LINE_MARK, child.kind].concat();
    line.push(OVERVIEW_SPACE);
    line.push_str(&subject);
    if let Some(doc) = child
        .doc
        .as_deref()
        .and_then(|d| doc_line(d, limits.doc_chars))
    {
        line.push_str(OVERVIEW_DOC_SEPARATOR);
        line.push_str(&doc);
    }
    line
}

/// The overview of the module `name` with these `children`: the ones in a file with a sensitive
/// name are left out, the rest is sorted by name, kind and signature, and as many as fit into
/// `limits.max_chars` are in the payload.
#[must_use]
pub fn build(name: &str, children: &[Child], limits: &Limits) -> Overview {
    let patterns = sensitive_patterns();
    let mut allowed: Vec<&Child> = children
        .iter()
        .filter(|child| !name_matches(&child.path, &patterns))
        .collect();
    let left_out = children.len() - allowed.len();
    allowed.sort_by(|a, b| (&a.name, a.kind, &a.signature).cmp(&(&b.name, b.kind, &b.signature)));
    let head = [one_line(name).as_str(), OVERVIEW_HEAD_END].concat();
    let lines: Vec<String> = allowed.iter().map(|c| child_line(c, limits)).collect();
    let whole = join(&head, &lines);
    let mut shown = 0;
    let mut used = head.chars().count();
    for line in &lines {
        used += LINE_JOIN.len() + line.chars().count();
        if used > limits.max_chars {
            break;
        }
        shown += 1;
    }
    let payload = join(&head, lines.get(..shown).unwrap_or_default());
    Overview {
        payload,
        whole,
        shown,
        total: lines.len(),
        left_out,
    }
}

/// The head and the lines, one per line.
fn join(head: &str, lines: &[String]) -> String {
    std::iter::once(head)
        .chain(lines.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(LINE_JOIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        max_chars: 10_000,
        doc_chars: 40,
        signature_chars: 80,
    };

    fn child(kind: &'static str, name: &str, signature: Option<&str>, doc: Option<&str>) -> Child {
        Child {
            kind,
            name: name.to_owned(),
            signature: signature.map(str::to_owned),
            doc: doc.map(str::to_owned),
            path: "src/a.cs".to_owned(),
        }
    }

    #[test]
    fn a_value_never_stays_in_a_signature() {
        assert_eq!(
            plain_signature("const int Limit = 5"),
            Some("const int Limit".to_owned())
        );
        assert_eq!(plain_signature("string password = \"x\""), None);
        assert_eq!(
            plain_signature("void Run(int a, int b = 3, string c)"),
            Some("void Run(int a, int b, string c)".to_owned())
        );
        assert_eq!(
            plain_signature("[ApiKey(Key)] public string Name"),
            Some("public string Name".to_owned())
        );
        assert_eq!(plain_signature("int F() => 4"), Some("int F()".to_owned()));
    }

    #[test]
    fn a_default_value_with_its_own_brackets_never_leaks() {
        let plain = |text| plain_signature(text).unwrap_or_default();
        assert_eq!(
            plain("void F(int a = G(1, 4711), int b)"),
            "void F(int a, int b)"
        );
        assert_eq!(
            plain("void F(int[] a = [1, 4711], int b)"),
            "void F(int[] a, int b)"
        );
        assert_eq!(
            plain("void F(P a = new {X = 1, Y = 4711}, int b)"),
            "void F(P a, int b)"
        );
        assert_eq!(plain("void F(int a = 4711)"), "void F(int a)");
        assert_eq!(plain("f(a = g(x => 1, 4711), b)"), "f(a, b)");
        assert_eq!(plain("f(a = g(x -> 1, 4711), b)"), "f(a, b)");
        assert_eq!(plain("def f(a=lambda x, y: 4711, b=2)"), "");
        assert_eq!(plain("def f(a, b: 4711, c: 2)"), "def f(a, b, c)");
        assert_eq!(plain("def f(a: int, b: -5)"), "def f(a: int, b)");
        assert_eq!(plain("void F(int a = g(x > 1, 4711), int b)"), "");
        assert_eq!(plain("void F(D a = new D<int, 4711>(), int b)"), "");
    }

    #[test]
    fn a_child_is_one_line_with_its_kind_signature_and_first_doc_line() {
        let c = child(
            "function",
            "Run",
            Some("void Run(int a)"),
            Some("/// Runs it.\n/// More."),
        );
        assert_eq!(
            child_line(&c, &LIMITS),
            "- function void Run(int a): Runs it."
        );
    }

    #[test]
    fn a_line_break_and_a_control_character_do_not_make_a_second_line() {
        let c = child("field", "a\nb", None, Some("one\u{7}two"));
        assert_eq!(child_line(&c, &LIMITS), "- field a b: one two");
    }

    #[test]
    fn the_children_are_sorted_and_a_sensitive_file_is_left_out() {
        let mut secret = child("field", "Token", None, None);
        secret.path = "config/.env.local".to_owned();
        let kids = [
            child("function", "Zeta", None, None),
            child("function", "Alpha", None, None),
            secret,
        ];
        let overview = build("Co.Mod", &kids, &LIMITS);
        assert_eq!(
            overview.payload,
            "Co.Mod:\n- function Alpha\n- function Zeta"
        );
        assert_eq!(
            (overview.shown, overview.total, overview.left_out),
            (2, 2, 1)
        );
        assert!(!overview.whole.contains("Token"));
    }

    #[test]
    fn a_large_overview_is_cut_by_children_not_by_characters() {
        let kids = [
            child("function", "Alpha", None, None),
            child("function", "Beta", None, None),
        ];
        let limits = Limits {
            max_chars: 25,
            ..LIMITS
        };
        let overview = build("M", &kids, &limits);
        assert_eq!(overview.payload, "M:\n- function Alpha");
        assert_eq!((overview.shown, overview.total), (1, 2));
        assert!(overview.whole.contains("Beta"));
    }
}
