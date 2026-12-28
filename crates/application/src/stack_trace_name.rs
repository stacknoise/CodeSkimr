//! Maps a frame of a stack trace by its qualified name (ADR 0311), for traces without file and
//! line and for frames that file and line could not place.
//!
//! Overloads are narrowed by what the trace prints of the parameters: their number, first as the
//! symbol stores it, then counted in its signature, then their types. What stays several is a
//! choice for the person.

use codeskimr_domain::{
    Frame, FrameKind, FrameStatus, MappedFrame, MappedSymbol, MatchBasis, QualifiedName,
    RelativePath, SnapshotId, StackLanguage, Symbol, signature_parameters,
};

use crate::error::CodedError;
use crate::ports::CodeIndex;

mod consts;
pub(crate) use self::consts::CALLABLE_KINDS;
use self::consts::{
    ARRAY_OPEN, CSHARP_FRAMEWORK, FEWEST_TO_NARROW, GENERIC_CLOSE, GENERIC_OPEN, JAVA_FRAMEWORK,
    LIST_SEPARATOR, MAX_CANDIDATES, NAME_GAP, NAME_SEPARATOR, NAMESPACE_MARK, PARAMETER_LIST_START,
    PARAMETER_MODIFIERS, TYPE_ALIASES, WORD_JOINER,
};

pub(crate) fn to_mapped(symbol: &Symbol, path: &RelativePath) -> MappedSymbol {
    MappedSymbol {
        id: symbol.id,
        name: symbol.qualified_name.clone(),
        kind: symbol.kind,
        path: path.clone(),
        span: symbol.span,
        parameter_count: symbol.signature.as_deref().map(count_of),
    }
}

fn count_of(signature: &str) -> u16 {
    u16::try_from(signature_parameters(signature).len()).unwrap_or(u16::MAX)
}

fn is_framework(language: StackLanguage, owner: &str) -> bool {
    let prefixes: &[&str] = match language {
        StackLanguage::CSharp => &CSHARP_FRAMEWORK,
        StackLanguage::Java => &JAVA_FRAMEWORK,
    };
    prefixes.iter().any(|prefix| {
        owner
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(NAMESPACE_MARK))
    })
}

fn not_mapped(status: FrameStatus, frame: &Frame) -> MappedFrame {
    MappedFrame {
        name: frame.qualified_name(),
        status,
        basis: None,
        symbol: None,
        candidates: Vec::new(),
        line: frame.line,
        line_in_symbol: false,
    }
}

/// The qualified names that the frame may have in the scan, best first.
fn qualified_names(frame: &Frame) -> Vec<String> {
    let owner = &frame.owner;
    let mut names = Vec::new();
    if let Some(enclosing) = &frame.enclosing {
        names.push(format!(
            "{owner}{NAME_SEPARATOR}{enclosing}{NAME_SEPARATOR}{}",
            frame.member
        ));
    }
    names.push(format!("{owner}{NAME_SEPARATOR}{}", frame.member));
    names
}

/// The frame mapped by name, `NotFound` or `Outside` where no symbol fits.
pub(crate) fn map_by_name(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    language: StackLanguage,
    frame: &Frame,
) -> Result<MappedFrame, CodedError> {
    if is_framework(language, &frame.owner) {
        return Ok(not_mapped(FrameStatus::Outside, frame));
    }
    if frame.anonymous {
        return Ok(not_mapped(FrameStatus::NotFound, frame));
    }
    for written in qualified_names(frame) {
        let Ok(name) = QualifiedName::new(written) else {
            continue;
        };
        let found: Vec<(Symbol, RelativePath)> = index
            .symbols_named(snapshot, &name, MAX_CANDIDATES)?
            .into_iter()
            .filter(|(symbol, _)| CALLABLE_KINDS.contains(&symbol.kind))
            .collect();
        if !found.is_empty() {
            return Ok(from_candidates(frame, narrow(frame, found)));
        }
    }
    Ok(not_mapped(FrameStatus::NotFound, frame))
}

fn from_candidates(frame: &Frame, mut left: Vec<(Symbol, RelativePath)>) -> MappedFrame {
    if left.len() == 1 {
        let (symbol, path) = left.remove(0);
        return MappedFrame {
            name: frame.qualified_name(),
            status: FrameStatus::Sure,
            basis: Some(MatchBasis::Name),
            symbol: Some(to_mapped(&symbol, &path)),
            candidates: Vec::new(),
            line: frame.line,
            line_in_symbol: false,
        };
    }
    MappedFrame {
        name: frame.qualified_name(),
        status: FrameStatus::Choice,
        basis: Some(MatchBasis::Name),
        symbol: None,
        candidates: left
            .iter()
            .map(|(symbol, path)| to_mapped(symbol, path))
            .collect(),
        line: frame.line,
        line_in_symbol: false,
    }
}

/// The candidates that fit the parameters of the frame, or all of them where no step narrows.
fn narrow(frame: &Frame, found: Vec<(Symbol, RelativePath)>) -> Vec<(Symbol, RelativePath)> {
    let Some(parameters) = &frame.parameters else {
        return found;
    };
    if found.len() < FEWEST_TO_NARROW
        || frame.kind != FrameKind::Method && frame.kind != FrameKind::Constructor
    {
        return found;
    }
    let by_stored = keep(&found, |symbol| fits_stored_range(symbol, parameters.len()));
    let by_count = keep(&by_stored, |symbol| {
        fits_signature_count(symbol, parameters.len())
    });
    keep(&by_count, |symbol| fits_types(symbol, parameters))
}

/// The candidates for which the test holds; all of them where it holds for none.
fn keep(
    found: &[(Symbol, RelativePath)],
    test: impl Fn(&Symbol) -> bool,
) -> Vec<(Symbol, RelativePath)> {
    let kept: Vec<_> = found
        .iter()
        .filter(|(symbol, _)| test(symbol))
        .cloned()
        .collect();
    if kept.is_empty() {
        found.to_vec()
    } else {
        kept
    }
}

fn fits_stored_range(symbol: &Symbol, count: usize) -> bool {
    let Ok(count) = u16::try_from(count) else {
        return false;
    };
    symbol.min_arguments.is_none_or(|least| least <= count)
        && symbol.max_arguments.is_none_or(|most| count <= most)
}

fn fits_signature_count(symbol: &Symbol, count: usize) -> bool {
    symbol
        .signature
        .as_deref()
        .is_none_or(|signature| signature_parameters(signature).len() == count)
}

fn fits_types(symbol: &Symbol, written: &[String]) -> bool {
    let Some(signature) = symbol.signature.as_deref() else {
        return true;
    };
    let wildcards = type_parameter_names(signature);
    let types = signature_parameters(signature);
    types.len() == written.len()
        && types.iter().zip(written).all(|(parameter, traced)| {
            let own = type_of_parameter(parameter);
            wildcards.contains(&own) || canonical(&own) == canonical(traced)
        })
}

/// The names that the signature declares as type parameters (`Name<T, U>(`).
fn type_parameter_names(signature: &str) -> Vec<String> {
    let head = signature
        .split(PARAMETER_LIST_START)
        .next()
        .unwrap_or(signature);
    head.rsplit_once(GENERIC_OPEN)
        .and_then(|(_, rest)| rest.split(GENERIC_CLOSE).next())
        .map(|list| {
            list.split(LIST_SEPARATOR)
                .map(|name| name.trim().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// The base name of the type of one parameter as written: no modifier, no name after it, no
/// generic arguments and no namespace (`final Map<K, V> map` gives `Map`).
fn type_of_parameter(parameter: &str) -> String {
    let words: Vec<&str> = parameter
        .split(NAME_GAP)
        .filter(|word| !word.is_empty() && !PARAMETER_MODIFIERS.contains(word))
        .collect();
    let joined = words.join(WORD_JOINER);
    let without_name = depth_zero_split(&joined);
    base_name(&without_name)
}

/// The text up to the last space that is not inside angle brackets: the type without the name.
fn depth_zero_split(text: &str) -> String {
    let mut depth = usize::MIN;
    let mut cut = None;
    for (at, ch) in text.char_indices() {
        match ch {
            GENERIC_OPEN => depth += 1,
            GENERIC_CLOSE => depth = depth.saturating_sub(1),
            NAME_GAP if depth == 0 => cut = Some(at),
            _ => {}
        }
    }
    cut.and_then(|at| text.get(..at)).unwrap_or(text).to_owned()
}

fn base_name(written: &str) -> String {
    let no_generics = written.split(GENERIC_OPEN).next().unwrap_or(written);
    let no_array = no_generics.split(ARRAY_OPEN).next().unwrap_or(no_generics);
    no_array
        .rsplit(NAMESPACE_MARK)
        .next()
        .unwrap_or(no_array)
        .trim()
        .to_owned()
}

/// The comparable form of a type name: lower case, a keyword of the source as the name the trace
/// prints.
fn canonical(name: &str) -> String {
    let lower = name.to_lowercase();
    TYPE_ALIASES
        .iter()
        .find(|(keyword, _)| *keyword == lower)
        .map_or(lower, |(_, clr)| (*clr).to_owned())
}
