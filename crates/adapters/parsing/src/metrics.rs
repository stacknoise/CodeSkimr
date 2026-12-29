//! The counts behind the metrics of one file (ADR 0015): lines of code per symbol, and per callable
//! the decision points and the Halstead counts that `metrics.scm` captures.

use std::collections::HashMap;
use std::ops::{Range, RangeInclusive};

use codeskimr_domain::{
    BodyCounts, HalsteadCounts, LineKind, Loc, Span, Symbol, SymbolCounts, SymbolId, SymbolLines,
};
use tree_sitter::{Node, QueryCursor, StreamingIterator};

use crate::captures::{MetricRole as Role, MetricsQuery};
use crate::exempt_calls::{ExemptCalls, Exemptions};
use crate::fast_hash::{FastMap, FastSet};
use crate::location::text_of;
use crate::symbols::SymbolTable;

/// Decision points, token texts and cognitive parts seen in one callable.
#[derive(Default)]
struct Tally<'t> {
    decisions: u32,
    operators: HashMap<String, u32>,
    operands: HashMap<String, u32>,
    /// Structures that count with their nesting.
    structures: Vec<Node<'t>>,
    /// Parts that count one each, whatever the nesting.
    flat: u32,
    /// The boolean operators: the operation, the position and the text of each.
    operators_seen: Vec<(Node<'t>, usize, String)>,
    parameters: u32,
    /// The literals, by node id with the zero-based row they start in; an exempt one is taken off
    /// when the body is totalled.
    literals: FastMap<usize, u32>,
    /// The statements of a constructor body and those of them that are plain (ADR 0135).
    steps: u32,
    plain_steps: u32,
}

/// What the pack of the file counts besides decisions and Halstead (ADR 0048).
#[derive(Clone, Copy)]
struct Support {
    cognitive: bool,
    parameters: bool,
    literals: bool,
}

impl Tally<'_> {
    fn counts(&self, support: Support, cognitive: u32, literals: u32) -> BodyCounts {
        BodyCounts {
            decisions: self.decisions,
            halstead: HalsteadCounts {
                distinct_operators: size(self.operators.len()),
                distinct_operands: size(self.operands.len()),
                total_operators: self.operators.values().sum(),
                total_operands: self.operands.values().sum(),
            },
            cognitive: support.cognitive.then_some(cognitive),
            parameters: support.parameters.then_some(self.parameters),
            literals: support.literals.then_some(literals),
            plain_body: None,
            steps: 0,
        }
    }
}

/// What one structure adds before its nesting is counted.
const NODE_COST: u32 = 1;

fn size(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// What one run of the query found in a file.
#[derive(Default)]
struct Found<'t> {
    tallies: FastMap<SymbolId, Tally<'t>>,
    /// Nodes that nest what is inside them, by node id.
    nesting: FastSet<usize>,
    /// Nodes that continue the chain around them and neither count nor nest, by node id.
    continuations: FastSet<usize>,
    /// Nodes whose literal is an exception of the rule, by node id.
    exempt: FastSet<usize>,
}

/// Runs the query once and assigns every capture to the innermost callable that contains it. A
/// lambda is no symbol, so its captures count for the enclosing callable; a named local function
/// is its own symbol. Captures outside any callable (field initialisers) count for nobody.
fn tally<'t>(
    query: &MetricsQuery,
    root: Node<'t>,
    source: &str,
    table: &SymbolTable,
    exemptions: &Exemptions,
) -> Found<'t> {
    let mut found = Found::default();
    let mut seen: FastSet<(Role, usize)> = FastSet::default();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query.query, root, source.as_bytes());
    while let Some(matched) = matches.next() {
        exempt_first_arg(
            &mut found,
            (query, source, &exemptions.calls),
            matched.captures(),
        );
        for capture in matched.captures() {
            let role = usize::try_from(capture.index)
                .ok()
                .and_then(|index| query.roles.get(index));
            let (Some(&role), Some(owner)) = (role, table.innermost(capture.node.start_byte()))
            else {
                continue;
            };
            // Overlapping patterns may capture a node twice; it counts once.
            if !seen.insert((role, capture.node.id())) {
                continue;
            }
            note_exemption(&mut found, role, capture.node, (source, exemptions));
            if owner.kind.is_callable() {
                record(&mut found, owner.id, role, capture.node, source);
            }
        }
    }
    found
}

/// Remembers what a capture of `role` says about its node besides the count it adds: the nodes
/// that nest or continue a chain and the literals that are exceptions, by the language pack or by
/// the lists of the project (ADR 0246).
fn note_exemption<'t>(
    found: &mut Found<'t>,
    role: Role,
    node: Node<'t>,
    (source, exemptions): (&str, &Exemptions),
) {
    let id = node.id();
    match role {
        Role::Nesting => drop(found.nesting.insert(id)),
        Role::Continuation => drop(found.continuations.insert(id)),
        Role::LiteralExempt => {
            if !exemptions.literals.withdraws(node, source) {
                found.exempt.insert(id);
            }
        }
        Role::Literal if exemptions.literals.allows(node, source) => {
            found.exempt.insert(id);
        }
        _ => {}
    }
}

/// Takes the first string argument of a call off the literals when the project lists the callee as
/// describing (ADR 0149). The callee and the argument come from one pattern.
fn exempt_first_arg(
    found: &mut Found<'_>,
    (query, source, calls): (&MetricsQuery, &str, &ExemptCalls),
    captures: &[tree_sitter::QueryCapture<'_>],
) {
    if calls.is_empty() {
        return;
    }
    let node_of = |wanted: Role| {
        captures
            .iter()
            .find(|capture| {
                usize::try_from(capture.index)
                    .ok()
                    .and_then(|index| query.roles.get(index))
                    == Some(&wanted)
            })
            .map(|capture| capture.node)
    };
    if let (Some(callee), Some(argument)) =
        (node_of(Role::LiteralCallee), node_of(Role::LiteralFirstArg))
        && calls.names(text_of(callee, source))
    {
        found.exempt.insert(argument.id());
    }
}

/// Counts one more use of the text of `node`.
fn count_text(counts: &mut HashMap<String, u32>, node: Node<'_>, source: &str) {
    *counts.entry(text_of(node, source).to_owned()).or_default() += 1;
}

fn record<'t>(found: &mut Found<'t>, owner: SymbolId, role: Role, node: Node<'t>, source: &str) {
    let entry = found.tallies.entry(owner).or_default();
    match role {
        Role::Decision => entry.decisions += 1,
        Role::Operator => count_text(&mut entry.operators, node, source),
        Role::Operand => count_text(&mut entry.operands, node, source),
        Role::Cognitive => entry.structures.push(node),
        Role::CognitiveFlat => entry.flat += 1,
        Role::CognitiveSequence => {
            if let Some(operation) = node.parent() {
                let text = text_of(node, source).to_owned();
                entry
                    .operators_seen
                    .push((operation, node.start_byte(), text));
            }
        }
        Role::Parameter => entry.parameters += 1,
        Role::Step => entry.steps += 1,
        Role::StepPlain => entry.plain_steps += 1,
        Role::Literal => drop(
            entry
                .literals
                .insert(node.id(), size(node.start_position().row)),
        ),
        Role::Comment
        | Role::Nesting
        | Role::Continuation
        | Role::LiteralExempt
        | Role::LiteralCallee
        | Role::LiteralFirstArg
        | Role::Helper => {}
    }
}

/// The boolean operations of one callable counted as runs: the operators that follow each other in
/// one expression count one, and one more at every change of the operator. An operation that is
/// the operand of another (`a && b || c`) belongs to its expression; a parenthesis or a call
/// starts a new one.
fn runs(seen: &[(Node<'_>, usize, String)]) -> u32 {
    let operations: FastSet<usize> = seen.iter().map(|(operation, ..)| operation.id()).collect();
    let mut by_expression: HashMap<usize, Vec<(usize, &str)>> = HashMap::new();
    for (operation, position, text) in seen {
        let mut root = *operation;
        while let Some(parent) = root
            .parent()
            .filter(|parent| operations.contains(&parent.id()))
        {
            root = parent;
        }
        by_expression
            .entry(root.id())
            .or_default()
            .push((*position, text.as_str()));
    }
    by_expression
        .into_values()
        .map(|mut operators| {
            operators.sort_unstable();
            let changes = operators
                .iter()
                .zip(operators.iter().skip(1))
                .filter(|(before, after)| before.1 != after.1)
                .count();
            size(changes + 1)
        })
        .sum()
}

/// How many nesting nodes lie around `node` inside the byte range of its callable.
fn nesting_depth(
    node: Node<'_>,
    owner: &Range<usize>,
    nesting: &FastSet<usize>,
    continuations: &FastSet<usize>,
) -> u32 {
    let mut depth = 0;
    let mut current = node.parent();
    while let Some(parent) = current {
        if parent.start_byte() < owner.start || parent.end_byte() > owner.end {
            break;
        }
        let nests = nesting.contains(&parent.id()) && !continuations.contains(&parent.id());
        depth += u32::from(nests);
        current = parent.parent();
    }
    depth
}

/// The rows a span touches; a span that ends at column zero does not touch its last row.
fn rows(span: &Span) -> RangeInclusive<usize> {
    let (start, end) = (span.start(), span.end());
    let last = if end.column == 0 && end.line > start.line {
        end.line - 1
    } else {
        end.line
    };
    to_row(start.line)..=to_row(last)
}

fn to_row(line: u32) -> usize {
    usize::try_from(line).unwrap_or(usize::MAX)
}

/// Code lines of `rows`, without those in `except`.
fn code_lines(
    lines: &[LineKind],
    rows: RangeInclusive<usize>,
    except: &[RangeInclusive<usize>],
) -> Loc {
    let count = rows
        .filter(|row| !except.iter().any(|skip| skip.contains(row)))
        .filter(|row| lines.get(*row) == Some(&LineKind::Code))
        .count();
    Loc(size(count))
}

/// Counts for every callable, type, namespace and module of the file. `lines` are the line kinds
/// of the whole file. The loc of a callable leaves out its named local functions and local types.
/// A pack without `metrics.scm` delivers lines only.
#[must_use]
pub fn counts_of(
    (query, exemptions): (Option<&MetricsQuery>, &Exemptions),
    root: Node<'_>,
    source: &str,
    table: &SymbolTable,
    lines: &[LineKind],
) -> Counted {
    let measured = query.map(|query| Measured::new(query, root, source, table, exemptions));
    let local = locals(&table.symbols);
    let counts = table
        .symbols
        .iter()
        .filter(|symbol| symbol.kind.is_callable() || symbol.kind.is_rollup_target())
        .map(|symbol| {
            let except = if symbol.kind.is_callable() {
                local.get(&symbol.id).map_or(&[][..], Vec::as_slice)
            } else {
                &[]
            };
            SymbolCounts {
                symbol: symbol.id,
                loc: code_lines(lines, rows(&symbol.span), except),
                body: body_of(symbol, table, measured.as_ref()),
                counted: measured.is_some(),
            }
        })
        .collect();
    Counted {
        counts,
        literal_sites: measured.map_or_else(Vec::new, |measured| measured.literal_sites()),
    }
}

/// What [`counts_of`] found in one file.
pub struct Counted {
    /// The counts per symbol.
    pub counts: Vec<SymbolCounts>,
    /// The rows of the literals per callable.
    pub literal_sites: Vec<SymbolLines>,
}

/// The query's findings in one file, with what is needed to total them per callable.
struct Measured<'t> {
    found: Found<'t>,
    support: Support,
    /// Whether the pack tells plain constructor bodies (ADR 0135).
    steps: bool,
    ranges: FastMap<SymbolId, Range<usize>>,
}

impl<'t> Measured<'t> {
    fn new(
        query: &MetricsQuery,
        root: Node<'t>,
        source: &str,
        table: &SymbolTable,
        exemptions: &Exemptions,
    ) -> Self {
        Self {
            found: tally(query, root, source, table, exemptions),
            support: Support {
                cognitive: query.counts_cognitive(),
                parameters: query.counts_parameters(),
                literals: query.counts_literals(),
            },
            steps: query.counts_steps(),
            ranges: table
                .callables()
                .map(|(symbol, range)| (symbol.id, range.clone()))
                .collect(),
        }
    }

    /// Cognitive complexity of a callable: one for every structure and for every level it is
    /// nested at, plus the parts that count one each.
    fn cognitive(&self, id: SymbolId, tally: &Tally<'_>) -> u32 {
        let Some(range) = self.ranges.get(&id) else {
            return tally.flat + runs(&tally.operators_seen);
        };
        let flat = tally.flat + runs(&tally.operators_seen);
        let counted = tally
            .structures
            .iter()
            .filter(|node| !self.found.continuations.contains(&node.id()));
        counted.fold(flat, |total, node| {
            total + NODE_COST + self.depth(*node, range)
        })
    }

    /// The nesting nodes around `node`, leaving out those that only continue a chain.
    fn depth(&self, node: Node<'_>, range: &Range<usize>) -> u32 {
        nesting_depth(node, range, &self.found.nesting, &self.found.continuations)
    }

    fn body(&self, id: SymbolId) -> BodyCounts {
        let empty = Tally::default();
        let tally = self.found.tallies.get(&id).unwrap_or(&empty);
        let literals = self.literal_rows(tally).len();
        let counts = tally.counts(self.support, self.cognitive(id, tally), size(literals));
        BodyCounts {
            plain_body: self.steps.then_some(tally.steps == tally.plain_steps),
            steps: tally.steps,
            ..counts
        }
    }

    /// The zero-based rows of the literals of a callable that count, in row order. A row repeats
    /// for every literal in it.
    fn literal_rows(&self, tally: &Tally<'_>) -> Vec<u32> {
        let mut rows: Vec<u32> = tally
            .literals
            .iter()
            .filter(|(node, _)| !self.found.exempt.contains(node))
            .map(|(_, row)| *row)
            .collect();
        rows.sort_unstable();
        rows
    }

    /// The rows of the literals of every callable that has some.
    fn literal_sites(&self) -> Vec<SymbolLines> {
        let mut sites: Vec<SymbolLines> = self
            .found
            .tallies
            .iter()
            .filter(|_| self.support.literals)
            .map(|(symbol, tally)| SymbolLines {
                symbol: *symbol,
                lines: self.literal_rows(tally),
            })
            .filter(|site| !site.lines.is_empty())
            .collect();
        sites.sort_by_key(|site| site.symbol);
        sites
    }
}

fn body_of(
    symbol: &Symbol,
    table: &SymbolTable,
    measured: Option<&Measured<'_>>,
) -> Option<BodyCounts> {
    if !symbol.kind.is_callable() || !table.has_body(symbol.id) {
        return None;
    }
    measured.map(|measured| measured.body(symbol.id))
}

/// The rows of the callables and types declared directly inside each callable.
fn locals(symbols: &[Symbol]) -> HashMap<SymbolId, Vec<RangeInclusive<usize>>> {
    let callables: FastSet<SymbolId> = symbols
        .iter()
        .filter(|symbol| symbol.kind.is_callable())
        .map(|symbol| symbol.id)
        .collect();
    let mut result: HashMap<SymbolId, Vec<RangeInclusive<usize>>> = HashMap::new();
    for symbol in symbols {
        let owner = symbol.parent.filter(|parent| callables.contains(parent));
        if let (Some(owner), true) = (owner, symbol.kind.is_callable() || symbol.kind.is_type()) {
            result.entry(owner).or_default().push(rows(&symbol.span));
        }
    }
    result
}
