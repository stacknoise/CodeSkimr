//! A line diff of two texts for the preview of an edit (ADR 0188, point 4).

use super::consts::{
    DIFF_ADDED, DIFF_CONTEXT, DIFF_GAP, DIFF_MAX_LINES, DIFF_REMOVED, DIFF_SAME, LINE_BREAK,
};

/// The lengths of the longest common subsequence of the tails of two texts: the length for the
/// tails that start at `i` and `j` is at `i * width + j`.
struct Lengths {
    width: usize,
    cells: Vec<u32>,
}

impl Lengths {
    fn at(&self, i: usize, j: usize) -> u32 {
        self.cells
            .get(i * self.width + j)
            .copied()
            .unwrap_or_default()
    }

    fn of(old: &[&str], new: &[&str]) -> Self {
        let width = new.len() + 1;
        let mut lengths = Self {
            width,
            cells: vec![0; (old.len() + 1) * width],
        };
        for (i, before) in old.iter().enumerate().rev() {
            for (j, after) in new.iter().enumerate().rev() {
                let value = if before == after {
                    lengths.at(i + 1, j + 1) + 1
                } else {
                    lengths.at(i + 1, j).max(lengths.at(i, j + 1))
                };
                if let Some(cell) = lengths.cells.get_mut(i * width + j) {
                    *cell = value;
                }
            }
        }
        lengths
    }
}

/// A line of one of the texts or of both, with its mark.
type Marked<'a> = (&'static str, &'a str);

/// Every line of both texts with its mark.
fn marked<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Marked<'a>> {
    let lengths = Lengths::of(old, new);
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while let (Some(before), Some(after)) = (old.get(i), new.get(j)) {
        if before == after {
            lines.push((DIFF_SAME, *before));
            i += 1;
            j += 1;
        } else if lengths.at(i + 1, j) >= lengths.at(i, j + 1) {
            lines.push((DIFF_REMOVED, *before));
            i += 1;
        } else {
            lines.push((DIFF_ADDED, *after));
            j += 1;
        }
    }
    lines.extend(old.iter().skip(i).map(|line| (DIFF_REMOVED, *line)));
    lines.extend(new.iter().skip(j).map(|line| (DIFF_ADDED, *line)));
    lines
}

/// Whether the line at `at` is a change or lies within the context of one.
fn near_change(lines: &[Marked<'_>], at: usize) -> bool {
    let from = at.saturating_sub(DIFF_CONTEXT);
    lines
        .iter()
        .skip(from)
        .take(at + DIFF_CONTEXT + 1 - from)
        .any(|(mark, _)| *mark != DIFF_SAME)
}

/// The differences between `old` and `new` as lines marked with `-` and `+`, with a little
/// context. `None` if the texts are the same or too long for a diff.
#[must_use]
pub fn line_diff(old: &str, new: &str) -> Option<String> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    if old == new || old.len() + new.len() > DIFF_MAX_LINES {
        return None;
    }
    let lines = marked(&old, &new);
    let mut out = String::new();
    let mut gap = false;
    for (at, (mark, text)) in lines.iter().enumerate() {
        if near_change(&lines, at) {
            out.push_str(mark);
            out.push_str(text);
            out.push(LINE_BREAK);
            gap = false;
        } else if !gap {
            out.push_str(DIFF_GAP);
            out.push(LINE_BREAK);
            gap = true;
        }
    }
    Some(out)
}
