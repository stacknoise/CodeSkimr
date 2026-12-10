//! The difference of two texts line by line (ADR 0154).
//!
//! The comparison of two symbols shows their code side by side; this module says which line of the
//! left side belongs to which line of the right side. It is a longest common subsequence of the
//! lines, then a run of removed lines directly followed by added lines is paired line by line as
//! "changed", as the screen shows it. The cost grows with the product of the two line counts, so a
//! caller limits the size before it asks (`compare.max_lines`).

/// What a row of the difference says about its two lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// The line is the same on both sides.
    Equal,
    /// Only the left side has the line.
    Removed,
    /// Only the right side has the line.
    Added,
    /// Both sides have a line here and they differ.
    Changed,
}

/// One row of the side-by-side view: the zero-based index of a line on each side, `None` where a
/// side has nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffRow {
    /// What the row says.
    pub kind: RowKind,
    /// Index of the line on the left side.
    pub left: Option<usize>,
    /// Index of the line on the right side.
    pub right: Option<usize>,
}

/// The rows of the difference with the counts the screen shows above them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineDiff {
    /// All rows in the order of the text; equal lines are part of them.
    pub rows: Vec<DiffRow>,
    /// Rows with a line on the left side only.
    pub removed: usize,
    /// Rows with a line on the right side only.
    pub added: usize,
    /// Rows with different lines on both sides.
    pub changed: usize,
}

/// One step of the walk through the table of the common subsequence.
#[derive(Debug, Clone, Copy)]
enum Step {
    Keep(usize, usize),
    Drop(usize),
    Take(usize),
}

/// Compares the lines of two texts. With `ignore_whitespace` lines that differ only in their
/// white space are equal.
#[must_use]
pub fn diff_lines(left: &[String], right: &[String], ignore_whitespace: bool) -> LineDiff {
    let keys = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .map(|line| normalised(line, ignore_whitespace))
            .collect()
    };
    let (left_keys, right_keys) = (keys(left), keys(right));
    let table = common_lengths(&left_keys, &right_keys);
    let steps = walk(&table, &left_keys, &right_keys);
    let rows = pair_runs(&steps);
    let count = |kind: RowKind| rows.iter().filter(|row| row.kind == kind).count();
    LineDiff {
        removed: count(RowKind::Removed),
        added: count(RowKind::Added),
        changed: count(RowKind::Changed),
        rows,
    }
}

/// The key two lines are compared by.
fn normalised(line: &str, ignore_whitespace: bool) -> String {
    if ignore_whitespace {
        line.chars().filter(|c| !c.is_whitespace()).collect()
    } else {
        line.to_owned()
    }
}

/// The table of the lengths of the common subsequence of every pair of suffixes, row by row.
struct Table {
    width: usize,
    cells: Vec<u32>,
}

impl Table {
    fn at(&self, i: usize, j: usize) -> u32 {
        self.cells.get(i * self.width + j).copied().unwrap_or(0)
    }
}

fn common_lengths(left: &[String], right: &[String]) -> Table {
    let width = right.len() + 1;
    let mut table = Table {
        width,
        cells: vec![0; (left.len() + 1) * width],
    };
    for i in (0..left.len()).rev() {
        for j in (0..right.len()).rev() {
            let same = left.get(i) == right.get(j);
            let value = if same {
                table.at(i + 1, j + 1) + 1
            } else {
                table.at(i + 1, j).max(table.at(i, j + 1))
            };
            if let Some(cell) = table.cells.get_mut(i * width + j) {
                *cell = value;
            }
        }
    }
    table
}

/// Walks from the start of both texts to their ends along the longest common subsequence.
fn walk(table: &Table, left: &[String], right: &[String]) -> Vec<Step> {
    let (mut i, mut j) = (0, 0);
    let mut steps = Vec::new();
    while i < left.len() || j < right.len() {
        if i < left.len() && j < right.len() && left.get(i) == right.get(j) {
            steps.push(Step::Keep(i, j));
            i += 1;
            j += 1;
        } else if j >= right.len() || (i < left.len() && table.at(i + 1, j) >= table.at(i, j + 1)) {
            steps.push(Step::Drop(i));
            i += 1;
        } else {
            steps.push(Step::Take(j));
            j += 1;
        }
    }
    steps
}

/// Turns the steps into rows; a run of drops followed by takes becomes changed rows as far as
/// both have lines, the rest stays removed or added.
fn pair_runs(steps: &[Step]) -> Vec<DiffRow> {
    let mut rows = Vec::new();
    let mut at = 0;
    while let Some(step) = steps.get(at) {
        if let Step::Keep(i, j) = *step {
            rows.push(row(RowKind::Equal, Some(i), Some(j)));
            at += 1;
            continue;
        }
        let rest = steps.get(at..).unwrap_or_default();
        let run = rest
            .iter()
            .take_while(|s| !matches!(s, Step::Keep(..)))
            .count();
        rows.extend(pair_changes(rest.get(..run).unwrap_or_default()));
        at += run;
    }
    rows
}

fn row(kind: RowKind, left: Option<usize>, right: Option<usize>) -> DiffRow {
    DiffRow { kind, left, right }
}

/// The indexes of the left lines dropped and of the right lines taken in one run.
fn split_run(run: &[Step]) -> (Vec<usize>, Vec<usize>) {
    let mut dropped = Vec::new();
    let mut taken = Vec::new();
    for step in run {
        match *step {
            Step::Drop(i) => dropped.push(i),
            Step::Take(j) => taken.push(j),
            Step::Keep(..) => {}
        }
    }
    (dropped, taken)
}

/// The rows of one run of drops and takes between two equal lines.
fn pair_changes(run: &[Step]) -> Vec<DiffRow> {
    let (dropped, taken) = split_run(run);
    let paired = dropped.len().min(taken.len());
    let mut rows: Vec<DiffRow> = dropped
        .iter()
        .zip(&taken)
        .map(|(i, j)| row(RowKind::Changed, Some(*i), Some(*j)))
        .collect();
    rows.extend(
        dropped
            .iter()
            .skip(paired)
            .map(|i| row(RowKind::Removed, Some(*i), None)),
    );
    rows.extend(
        taken
            .iter()
            .skip(paired)
            .map(|j| row(RowKind::Added, None, Some(*j))),
    );
    rows
}
