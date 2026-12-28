//! The check data of one file (ADR 0303): what the rules of the convention check read of the
//! callables of a file, small enough to be kept with the file and evaluated without analysing the
//! file again.

use codeskimr_domain::{FolderPath, Position, QualifiedName, RelativePath, Span, SymbolId};

use super::allowed::{Marks, marks_of};
use super::checker::callables_of_file;
use super::length::Callable;
use super::model::Location;
use crate::consts::{
    CHECK_DATA_CONSTRUCTOR, CHECK_DATA_EXCUSED_COPY, CHECK_DATA_EXCUSED_PARAMETERS,
    CHECK_DATA_FIGURES, CHECK_DATA_FORMAT, CHECK_DATA_MAX_BYTES, CHECK_DATA_MORE,
    CHECK_DATA_PAYLOAD_BITS, CHECK_DATA_PAYLOAD_MASK, CHECK_DATA_PLAIN_CONSTRUCTOR,
    CHECK_DATA_PLAIN_MAPPING,
};
use crate::ports::{FileFacts, SourceText};

/// One function-like symbol of a file as the rules see it, without the file and without the id of
/// the symbol (ids differ from scan to scan).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedCallable {
    /// The name the check gives it (no package, no starting folder).
    pub symbol: QualifiedName,
    /// Declaration range, zero-based.
    pub span: Span,
    /// Code lines of the function.
    pub lines: u32,
    /// Cognitive complexity; `None` if the language pack does not count it.
    pub cognitive: Option<u32>,
    /// Number of parameters; `None` if the language pack does not count them.
    pub parameters: Option<u32>,
    /// Literals outside the exceptions; `None` if the language pack does not report them.
    pub literals: Option<u32>,
    /// The zero-based lines of those literals, in ascending order.
    pub literal_lines: Vec<u32>,
    /// A constructor that only hands its parameters on (ADR 0135).
    pub plain_constructor: bool,
    /// The symbol is a constructor (ADR 0159).
    pub is_constructor: bool,
    /// A function that only builds a value from names and fields (ADR 0160).
    pub plain_mapping: bool,
    /// What the comment above it excuses with a reason (ADR 0070, ADR 0150).
    pub excused: Marks,
}

impl From<&Callable> for CheckedCallable {
    fn from(callable: &Callable) -> Self {
        Self {
            symbol: callable.location.symbol.clone(),
            span: callable.location.span,
            lines: callable.lines,
            cognitive: callable.cognitive,
            parameters: callable.parameters,
            literals: callable.literals,
            literal_lines: callable.literal_lines.clone(),
            plain_constructor: callable.plain_constructor,
            is_constructor: callable.is_constructor,
            plain_mapping: callable.plain_mapping,
            excused: Marks::default(),
        }
    }
}

impl CheckedCallable {
    /// The callable of the file `path` as the rules see it. `id` is the symbol of the stored
    /// snapshot, or any id when it has none: only the fingerprints are looked up by it.
    pub(super) fn to_callable(&self, path: &RelativePath, id: SymbolId) -> Callable {
        Callable {
            location: Location {
                path: path.clone(),
                span: self.span,
                symbol: self.symbol.clone(),
            },
            lines: self.lines,
            id,
            cognitive: self.cognitive,
            parameters: self.parameters,
            literals: self.literals,
            literal_lines: self.literal_lines.clone(),
            plain_constructor: self.plain_constructor,
            is_constructor: self.is_constructor,
            plain_mapping: self.plain_mapping,
            excused: Some(self.excused),
        }
    }
}

/// The check data of one file: its callables in the order of the symbols.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileCheckData {
    /// The callables that have a measured body.
    pub callables: Vec<CheckedCallable>,
}

impl FileCheckData {
    /// The data of the file `path` from its facts: the callables the check would see, with the
    /// names the check gives them. With `text` (the source and the folder of the project) the
    /// marks of a reasoned exemption are read from the file, once for all its callables; without
    /// it no callable has one.
    #[must_use]
    pub fn of(
        path: &RelativePath,
        facts: &FileFacts,
        text: Option<(&dyn SourceText, &FolderPath)>,
    ) -> Self {
        let callables = callables_of_file(path, facts);
        let marks = text.map_or_else(
            || vec![Marks::default(); callables.len()],
            |(source, root)| marks_of(source, (root, path), &callables),
        );
        Self {
            callables: callables
                .iter()
                .zip(marks)
                .map(|(callable, excused)| CheckedCallable {
                    excused,
                    ..CheckedCallable::from(callable)
                })
                .collect(),
        }
    }

    /// The data as a block of bytes for the store. The block starts with the format byte.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![CHECK_DATA_FORMAT];
        put_number(&mut out, self.callables.len());
        for callable in &self.callables {
            put_callable(&mut out, callable);
        }
        out
    }

    /// The data of a block made by [`Self::encode`]; `None` for a block of another format, a
    /// damaged block or one with bytes left over, so that the caller analyses the file again.
    #[must_use]
    pub fn decode(block: &[u8]) -> Option<Self> {
        let mut reader = Reader { rest: block };
        if reader.byte()? != CHECK_DATA_FORMAT {
            return None;
        }
        let count = reader.number()?;
        let mut callables = Vec::new();
        for _ in 0..count {
            callables.push(reader.callable()?);
        }
        reader.rest.is_empty().then_some(Self { callables })
    }
}

/// Writes a number, seven bits to a byte, low bits first.
fn put_number(out: &mut Vec<u8>, number: usize) {
    let mut rest = u64::try_from(number).unwrap_or(u64::MAX);
    loop {
        let low = u8::try_from(rest & u64::from(CHECK_DATA_PAYLOAD_MASK)).unwrap_or_default();
        rest >>= CHECK_DATA_PAYLOAD_BITS;
        if rest == 0 {
            out.push(low);
            return;
        }
        out.push(low | CHECK_DATA_MORE);
    }
}

fn put_option(out: &mut Vec<u8>, value: Option<u32>) {
    // 0 is no value, so a value is stored one higher; the number can then be one over `u32::MAX`.
    put_number(
        out,
        value.map_or(0, |value| {
            usize::try_from(u64::from(value) + 1).unwrap_or(usize::MAX)
        }),
    );
}

fn put_callable(out: &mut Vec<u8>, callable: &CheckedCallable) {
    let name = callable.symbol.as_str();
    put_number(out, name.len());
    out.extend_from_slice(name.as_bytes());
    for position in [callable.span.start(), callable.span.end()] {
        put_number(out, usize::try_from(position.line).unwrap_or_default());
        put_number(out, usize::try_from(position.column).unwrap_or_default());
    }
    put_number(out, usize::try_from(callable.lines).unwrap_or_default());
    for value in [callable.cognitive, callable.parameters, callable.literals] {
        put_option(out, value);
    }
    put_number(out, callable.literal_lines.len());
    for line in &callable.literal_lines {
        put_number(out, usize::try_from(*line).unwrap_or_default());
    }
    let flags = [
        (callable.plain_constructor, CHECK_DATA_PLAIN_CONSTRUCTOR),
        (callable.is_constructor, CHECK_DATA_CONSTRUCTOR),
        (callable.plain_mapping, CHECK_DATA_PLAIN_MAPPING),
        (callable.excused.copy, CHECK_DATA_EXCUSED_COPY),
        (callable.excused.parameters, CHECK_DATA_EXCUSED_PARAMETERS),
    ]
    .iter()
    .filter(|(set, _)| *set)
    .fold(0, |all, (_, bit)| all | bit);
    out.push(flags);
}

/// Reads the numbers and texts of a block; every read returns `None` instead of failing.
struct Reader<'a> {
    rest: &'a [u8],
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(*first)
    }

    fn number(&mut self) -> Option<usize> {
        let mut value: u64 = 0;
        for index in 0..CHECK_DATA_MAX_BYTES {
            let byte = self.byte()?;
            let payload = u64::from(byte & CHECK_DATA_PAYLOAD_MASK);
            value |= payload.checked_shl(index * CHECK_DATA_PAYLOAD_BITS)?;
            if byte & CHECK_DATA_MORE == 0 {
                return usize::try_from(value).ok();
            }
        }
        None
    }

    fn small(&mut self) -> Option<u32> {
        u32::try_from(self.number()?).ok()
    }

    /// The three figures of a callable; a stored 0 is no value, any other number is one higher.
    fn figures(&mut self) -> Option<[Option<u32>; CHECK_DATA_FIGURES]> {
        let mut figures = [None; CHECK_DATA_FIGURES];
        for figure in &mut figures {
            *figure = match self.number()?.checked_sub(1) {
                None => None,
                Some(value) => Some(u32::try_from(value).ok()?),
            };
        }
        Some(figures)
    }

    fn text(&mut self) -> Option<String> {
        let length = self.number()?;
        if length > self.rest.len() {
            return None;
        }
        let (text, rest) = self.rest.split_at(length);
        self.rest = rest;
        String::from_utf8(text.to_vec()).ok()
    }

    fn position(&mut self) -> Option<Position> {
        Some(Position {
            line: self.small()?,
            column: self.small()?,
        })
    }

    fn callable(&mut self) -> Option<CheckedCallable> {
        let symbol = QualifiedName::new(self.text()?).ok()?;
        let span = Span::new(self.position()?, self.position()?).ok()?;
        let lines = self.small()?;
        let [cognitive, parameters, literals] = self.figures()?;
        let mut literal_lines = Vec::new();
        for _ in 0..self.number()? {
            literal_lines.push(self.small()?);
        }
        let flags = self.byte()?;
        Some(CheckedCallable {
            symbol,
            span,
            lines,
            cognitive,
            parameters,
            literals,
            literal_lines,
            plain_constructor: flags & CHECK_DATA_PLAIN_CONSTRUCTOR != 0,
            is_constructor: flags & CHECK_DATA_CONSTRUCTOR != 0,
            plain_mapping: flags & CHECK_DATA_PLAIN_MAPPING != 0,
            excused: Marks {
                copy: flags & CHECK_DATA_EXCUSED_COPY != 0,
                parameters: flags & CHECK_DATA_EXCUSED_PARAMETERS != 0,
            },
        })
    }
}

#[cfg(test)]
mod tests;
