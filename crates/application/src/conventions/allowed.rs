//! The reasoned exceptions for pure functions: `CHK-102` for mapping functions (ADR 0070) and
//! `CHK-106` for wiring (ADR 0150).

use codeskimr_domain::{FolderPath, LINE_OFFSET, RelativePath};

use super::length::Callable;
use crate::consts::{
    CHECK_ALLOW_MARKER, CHECK_ALLOW_PARAMETERS_MARKER, CHECK_MARKER_FIRST_LINE,
    CHECK_MARKER_LOOKBACK, CHECK_MARKER_MAX_FILE_BYTES, CHECK_MARKER_MIN_REASON,
};
use crate::ports::SourceText;

/// Whether `callable` is a pure mapping or wiring function that says so with `marker`: its cognitive complexity is 0 (no
/// branch, no loop, so it only moves values from one shape into another) and the comment block
/// directly above its declaration holds the marker with a reason. A function whose language pack
/// does not count the cognitive complexity is never exempt, because the claim cannot be checked.
/// A file that cannot be read gives no exemption.
pub(super) fn is_allowed(
    text: &dyn SourceText,
    root: &FolderPath,
    callable: &Callable,
    marker: &str,
) -> bool {
    if callable.cognitive != Some(0) {
        return false;
    }
    let (first, declaration) = lookback_of(callable);
    let Ok(excerpt) = text.excerpt(
        root,
        &callable.location.path,
        (first, declaration),
        (
            CHECK_MARKER_LOOKBACK.saturating_add(1),
            CHECK_MARKER_MAX_FILE_BYTES,
        ),
    ) else {
        return false;
    };
    marked(&excerpt.lines, marker)
}

/// The first and the last line (one-based) in which a marker of the callable can stand.
fn lookback_of(callable: &Callable) -> (u32, u32) {
    let declaration = callable
        .location
        .span
        .start()
        .line
        .saturating_add(LINE_OFFSET);
    let first = declaration
        .saturating_sub(CHECK_MARKER_LOOKBACK)
        .max(CHECK_MARKER_FIRST_LINE);
    (first, declaration)
}

/// Whether the comment block that ends the lines `above` (up to the first empty line) holds
/// `marker` with a reason.
fn marked(above: &[String], marker: &str) -> bool {
    above
        .iter()
        .rev()
        .take_while(|line| !line.trim().is_empty())
        .any(|line| has_reason(line, marker))
}

/// The two exemptions of a function, read from the lines above its declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks {
    /// The marker that excuses a copy (`CHK-102`, ADR 0070).
    pub copy: bool,
    /// The marker that excuses many parameters (`CHK-106`, ADR 0150).
    pub parameters: bool,
}

/// The marks of the callables of one file, with the file read once instead of once per callable.
/// The result equals [`is_allowed`] for each callable and both markers: only a callable with a
/// cognitive complexity of 0 can have a mark, and a file that cannot be read gives none.
///
/// A source that cuts a file longer than `CHECK_MARKER_MAX_FILE_BYTES` gives no lines below the cut;
/// a callable there has no mark, as `is_allowed` finds no excerpt for it either.
pub(super) fn marks_of(
    text: &dyn SourceText,
    (root, path): (&FolderPath, &RelativePath),
    callables: &[Callable],
) -> Vec<Marks> {
    let none = vec![Marks::default(); callables.len()];
    if callables
        .iter()
        .all(|callable| callable.cognitive != Some(0))
    {
        return none;
    }
    let Ok(file) = text.excerpt(
        root,
        path,
        (CHECK_MARKER_FIRST_LINE, u32::MAX),
        (u32::MAX, CHECK_MARKER_MAX_FILE_BYTES),
    ) else {
        return none;
    };
    callables
        .iter()
        .map(|callable| marks_in(&file.lines, callable))
        .collect()
}

fn marks_in(lines: &[String], callable: &Callable) -> Marks {
    if callable.cognitive != Some(0) {
        return Marks::default();
    }
    let (first, declaration) = lookback_of(callable);
    let skip = usize::try_from(first - CHECK_MARKER_FIRST_LINE).unwrap_or(usize::MAX);
    let count =
        usize::try_from(declaration - first + CHECK_MARKER_FIRST_LINE).unwrap_or(usize::MAX);
    let window: Vec<String> = lines.iter().skip(skip).take(count).cloned().collect();
    Marks {
        copy: marked(&window, CHECK_ALLOW_MARKER),
        parameters: marked(&window, CHECK_ALLOW_PARAMETERS_MARKER),
    }
}

/// Whether the line holds the marker followed by a reason.
fn has_reason(line: &str, marker: &str) -> bool {
    line.split_once(marker).is_some_and(|(_, reason)| {
        reason.chars().filter(|c| c.is_alphanumeric()).count() >= CHECK_MARKER_MIN_REASON
    })
}

#[cfg(test)]
mod tests {
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{FolderPath, Position, QualifiedName, RelativePath, Span, SymbolId};

    use super::{Marks, is_allowed, marks_of};
    use crate::consts::{CHECK_ALLOW_MARKER, CHECK_ALLOW_PARAMETERS_MARKER};
    use crate::conventions::length::Callable;
    use crate::conventions::model::Location;
    use crate::error::CodedError;
    use crate::ports::{Excerpt, SourceText};

    /// A file that is one text, or none (unreadable).
    struct Text(Option<String>);

    impl SourceText for Text {
        fn excerpt(
            &self,
            _: &FolderPath,
            _: &RelativePath,
            (first, last): (u32, u32),
            (max_lines, _): (u32, u64),
        ) -> Result<Excerpt, CodedError> {
            let text = self
                .0
                .as_ref()
                .ok_or_else(|| CodedError::new(ErrorCode::SourcePathNotFound))?;
            let skip = usize::try_from(first.saturating_sub(1)).unwrap_or(usize::MAX);
            let take = usize::try_from((last - first + 1).min(max_lines)).unwrap_or(usize::MAX);
            Ok(Excerpt {
                lines: text
                    .lines()
                    .skip(skip)
                    .take(take)
                    .map(str::to_owned)
                    .collect(),
                truncated: false,
            })
        }
    }

    fn callable(declaration_line: u32, cognitive: Option<u32>) -> Callable {
        let position = |line| Position { line, column: 0 };
        Callable {
            location: Location {
                path: RelativePath::new("src/a.rs").unwrap(),
                span: Span::new(position(declaration_line), position(declaration_line + 3))
                    .unwrap(),
                symbol: QualifiedName::new("demo::run").unwrap(),
            },
            lines: 3,
            id: SymbolId::new(1),
            cognitive,
            parameters: None,
            literals: None,
            literal_lines: Vec::new(),
            plain_constructor: false,
            is_constructor: false,
            plain_mapping: false,
            excused: None,
        }
    }

    fn source(lines: &[&str]) -> Text {
        Text(Some(lines.join("\n")))
    }

    fn root() -> FolderPath {
        FolderPath::new("/work/app").unwrap()
    }

    /// The marks of the callables read once, against the marks of `is_allowed` for each.
    fn assert_same_as_is_allowed(text: &Text, callables: &[Callable]) {
        let path = RelativePath::new("src/a.rs").unwrap();
        let once = marks_of(text, (&root(), &path), callables);
        let each: Vec<Marks> = callables
            .iter()
            .map(|c| Marks {
                copy: is_allowed(text, &root(), c, CHECK_ALLOW_MARKER),
                parameters: is_allowed(text, &root(), c, CHECK_ALLOW_PARAMETERS_MARKER),
            })
            .collect();
        assert_eq!(once, each);
    }

    /// A file of functions with and without markers, and the callables that declare them.
    fn marked_file() -> (Text, Vec<Callable>) {
        let lines = [
            "// codeskimr: allow CHK-102 maps the fields one to one",
            "fn run() {}",
            "",
            "// codeskimr: allow CHK-106 wires the parts together",
            "#[inline]",
            "fn wire() {}",
            "// codeskimr: allow CHK-102 short",
            "fn weak() {}",
            "// codeskimr: allow CHK-102 a reason far above the function",
            "",
            "fn separated() {}",
            "fn plain() {}",
        ];
        let callables = vec![
            callable(1, Some(0)),
            callable(5, Some(0)),
            callable(7, Some(0)),
            callable(10, Some(0)),
            callable(11, Some(0)),
            callable(5, Some(2)),
            callable(5, None),
        ];
        (source(&lines), callables)
    }

    #[test]
    fn marks_read_once_are_the_marks_read_per_function() {
        let (text, callables) = marked_file();
        assert_same_as_is_allowed(&text, &callables);
        let path = RelativePath::new("src/a.rs").unwrap();
        let marks = marks_of(&text, (&root(), &path), &callables);
        let only = |copy, parameters| Marks { copy, parameters };
        assert_eq!(marks[0], only(true, false));
        assert_eq!(marks[1], only(false, true));
        // The block above `weak` has no empty line up to the marker of `wire`: that one counts.
        assert_eq!(marks[2], only(false, true));
        assert_eq!(marks[5], Marks::default());
    }

    #[test]
    fn a_marker_beyond_the_lookback_does_not_count_and_a_missing_file_gives_none() {
        let mut lines = vec!["// codeskimr: allow CHK-102 a reason that is long enough"];
        lines.extend(std::iter::repeat_n("// more text", 14));
        lines.push("fn far() {}");
        let far = callable(15, Some(0));
        assert_same_as_is_allowed(&source(&lines), std::slice::from_ref(&far));
        let at_start = callable(0, Some(0));
        assert_same_as_is_allowed(&source(&["fn first() {}"]), &[at_start]);
        assert_same_as_is_allowed(&Text(None), &[callable(1, Some(0))]);
        let path = RelativePath::new("src/a.rs").unwrap();
        assert_eq!(
            marks_of(&Text(None), (&root(), &path), &[callable(1, Some(0))]),
            vec![Marks::default()]
        );
    }
}
