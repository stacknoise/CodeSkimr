//! Lessons of the page "Design patterns" (ADR 0152): reads `patterns/*.toml`, checks them against
//! the locale files and renders `lessons.generated.ts`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use serde::Deserialize;

use crate::consts::{
    DETECT_KINDS, DETECT_SHAPES, LESSON_CATEGORIES, LESSON_EXTENSION, LESSON_KEY_PREFIX,
    LESSON_LANGUAGES, LESSON_STEPS, LESSON_TEXTS, LESSONS_NOTICE, PATTERN_TABLE_NOTICE,
    PATTERNS_DIR, SHOW_BEFORE, STEP_TEXTS,
};
use crate::i18n::Catalog;

/// A box of the diagram.
#[derive(Debug, Deserialize)]
pub struct Node {
    id: String,
    x: u32,
    y: u32,
    w: u32,
    title: String,
    sub: String,
    #[serde(default)]
    dashed: bool,
}

/// An arrow of the diagram; `label_x` and `label_y` give its word (key `edge-<id>`) a place.
#[derive(Debug, Deserialize)]
pub struct Edge {
    id: String,
    path: String,
    label_x: Option<u32>,
    label_y: Option<u32>,
}

/// The diagram of a lesson.
#[derive(Debug, Deserialize)]
pub struct Diagram {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

/// One step: what is marked in the diagram and which lines of the code in each language.
#[derive(Debug, Deserialize)]
pub struct Step {
    nodes: Vec<String>,
    edges: Vec<String>,
    show: Option<String>,
    lines: BTreeMap<String, [u32; 2]>,
}

/// The code of one language, without and with the pattern.
#[derive(Debug, Deserialize)]
pub struct Code {
    before: String,
    after: String,
}

/// A part of the example that can be switched on and off.
#[derive(Debug, Deserialize)]
pub struct Part {
    id: String,
    name: String,
    on: bool,
    log: String,
}

/// The part "Try it": the event and its parts.
#[derive(Debug, Deserialize)]
pub struct Tryout {
    event: String,
    parts: Vec<Part>,
}

/// How the pattern is found in a scan (ADR 0152): one generic shape and its parameters.
#[derive(Debug, Deserialize)]
pub struct Detect {
    shape: String,
    base_kinds: Vec<String>,
    min_variants: usize,
    type_hints: Vec<String>,
    member_hints: Vec<String>,
    measured: bool,
    #[serde(default)]
    hint_required: bool,
    #[serde(default)]
    demands: Vec<String>,
    #[serde(default)]
    also: Option<String>,
}

/// One lesson file.
#[derive(Debug, Deserialize)]
pub struct Lesson {
    detect: Detect,
    id: String,
    category: String,
    diagram: Diagram,
    steps: Vec<Step>,
    code: BTreeMap<String, Code>,
    tryout: Tryout,
}

/// Loads every lesson of `<root>/patterns`, sorted by file name, and checks them.
///
/// # Errors
/// Returns every problem found: unreadable or malformed files, wrong step counts, unknown
/// references, lines outside the code and message keys that a locale file lacks.
pub fn load(root: &Path, catalog: &Catalog) -> Result<Vec<Lesson>, Vec<String>> {
    let dir = root.join(PATTERNS_DIR);
    let entries = std::fs::read_dir(&dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    let mut lessons = Vec::new();
    let mut problems = Vec::new();
    for path in paths
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == LESSON_EXTENSION))
    {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match read_lesson(path) {
            Ok(lesson) => {
                problems.extend(
                    check(&lesson, catalog)
                        .into_iter()
                        .map(|p| format!("{name}: {p}")),
                );
                lessons.push(lesson);
            }
            Err(e) => problems.push(format!("{name}: {e}")),
        }
    }
    if problems.is_empty() {
        Ok(lessons)
    } else {
        Err(problems)
    }
}

fn read_lesson(path: &Path) -> Result<Lesson, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str(&text).map_err(|e| e.to_string())
}

/// Every message key a lesson needs: the four texts, two per step, a word per labelled arrow
/// and a note per part of the try-out.
#[must_use]
pub fn keys(lesson: &Lesson) -> Vec<String> {
    let base = format!("{LESSON_KEY_PREFIX}{}", lesson.id);
    let mut keys: Vec<String> = LESSON_TEXTS.iter().map(|t| format!("{base}-{t}")).collect();
    for n in 1..=lesson.steps.len() {
        keys.extend(STEP_TEXTS.iter().map(|t| format!("{base}-step-{n}-{t}")));
    }
    keys.extend(
        lesson
            .diagram
            .edges
            .iter()
            .filter(|e| e.label_x.is_some())
            .map(|e| format!("{base}-edge-{}", e.id)),
    );
    keys.extend(
        lesson
            .tryout
            .parts
            .iter()
            .map(|p| format!("{base}-part-{}", p.id)),
    );
    keys
}

fn check(lesson: &Lesson, catalog: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    if !LESSON_CATEGORIES.contains(&lesson.category.as_str()) {
        problems.push(format!("unknown category {}", lesson.category));
    }
    if lesson.steps.len() != LESSON_STEPS {
        problems.push(format!(
            "{} steps, expected {LESSON_STEPS}",
            lesson.steps.len()
        ));
    }
    problems.extend(check_detect(&lesson.detect));
    problems.extend(check_code(lesson));
    problems.extend(check_references(lesson));
    let known: BTreeSet<String> = catalog.keys().into_iter().map(|k| k.id).collect();
    problems.extend(
        keys(lesson)
            .into_iter()
            .filter(|k| !known.contains(k))
            .map(|k| format!("message key {k} is missing")),
    );
    problems
}

fn check_detect(detect: &Detect) -> Vec<String> {
    let mut problems = Vec::new();
    if !DETECT_SHAPES.contains(&detect.shape.as_str()) {
        problems.push(format!("unknown detect shape {}", detect.shape));
    }
    for kind in &detect.base_kinds {
        if !DETECT_KINDS.contains(&kind.as_str()) {
            problems.push(format!("unknown detect kind {kind}"));
        }
    }
    if detect.base_kinds.is_empty() {
        problems.push("detect.base_kinds is empty".to_string());
    }
    if detect.min_variants == 0 {
        problems.push("detect.min_variants must be at least 1".to_string());
    }
    problems
}

fn check_code(lesson: &Lesson) -> Vec<String> {
    let mut problems = Vec::new();
    for lang in LESSON_LANGUAGES {
        let Some(code) = lesson.code.get(lang) else {
            problems.push(format!("no code in {lang}"));
            continue;
        };
        if !code.before.is_ascii() || !code.after.is_ascii() {
            problems.push(format!(
                "code in {lang} holds a character that is not ASCII"
            ));
        }
        for (n, step) in lesson.steps.iter().enumerate() {
            problems.extend(check_lines(step, lang, code, n + 1));
        }
    }
    problems
}

fn check_lines(step: &Step, lang: &str, code: &Code, n: usize) -> Option<String> {
    let Some([from, to]) = step.lines.get(lang).copied() else {
        return Some(format!("step {n} has no lines in {lang}"));
    };
    let shown = if step.show.as_deref() == Some(SHOW_BEFORE) {
        &code.before
    } else {
        &code.after
    };
    let count = u32::try_from(shown.lines().count()).unwrap_or(u32::MAX);
    (from < 1 || from > to || to > count)
        .then(|| format!("step {n} marks lines {from} to {to} in {lang}, the code has {count}"))
}

fn check_references(lesson: &Lesson) -> Vec<String> {
    let nodes: BTreeSet<&str> = lesson.diagram.nodes.iter().map(|n| n.id.as_str()).collect();
    let edges: BTreeSet<&str> = lesson.diagram.edges.iter().map(|e| e.id.as_str()).collect();
    let mut problems = Vec::new();
    for (n, step) in lesson.steps.iter().enumerate() {
        problems.extend(
            step.nodes
                .iter()
                .filter(|x| !nodes.contains(x.as_str()))
                .map(|x| format!("step {} names the unknown box {x}", n + 1)),
        );
        problems.extend(
            step.edges
                .iter()
                .filter(|x| !edges.contains(x.as_str()))
                .map(|x| format!("step {} names the unknown arrow {x}", n + 1)),
        );
    }
    problems
}

/// The constant of a message key in `I18N_KEYS`.
fn key_ref(id: &str) -> String {
    format!("I18N_KEYS.{}", id.to_ascii_uppercase().replace('-', "_"))
}

fn list(items: &[String]) -> String {
    format!("[{}]", items.join(", "))
}

fn quoted(items: &[String]) -> Vec<String> {
    items.iter().map(|i| format!("{i:?}")).collect()
}

fn render_diagram(out: &mut String, base: &str, d: &Diagram) {
    out.push_str("    diagram: {\n      nodes: [\n");
    for n in &d.nodes {
        let _ = writeln!(
            out,
            "        {{ id: {:?}, x: {}, y: {}, w: {}, title: {:?}, sub: {:?}, dashed: {} }},",
            n.id, n.x, n.y, n.w, n.title, n.sub, n.dashed
        );
    }
    out.push_str("      ],\n      edges: [\n");
    for e in &d.edges {
        let word = match (e.label_x, e.label_y) {
            (Some(x), Some(y)) => format!(
                "label: {{ x: {x}, y: {y}, key: {} }}",
                key_ref(&format!("{base}-edge-{}", e.id))
            ),
            _ => "label: null".to_string(),
        };
        let _ = writeln!(
            out,
            "        {{ id: {:?}, path: {:?}, {word} }},",
            e.id, e.path
        );
    }
    out.push_str("      ],\n    },\n");
}

fn render_steps(out: &mut String, base: &str, steps: &[Step]) {
    out.push_str("    steps: [\n");
    for (i, s) in steps.iter().enumerate() {
        let n = i + 1;
        let lines: Vec<String> = LESSON_LANGUAGES
            .iter()
            .map(|l| {
                let [a, b] = s.lines.get(*l).copied().unwrap_or_default();
                format!("{l}: [{a}, {b}]")
            })
            .collect();
        let _ = writeln!(
            out,
            "      {{ title: {}, text: {}, showBefore: {}, nodes: {}, edges: {}, lines: {{ {} }} }},",
            key_ref(&format!("{base}-step-{n}-title")),
            key_ref(&format!("{base}-step-{n}-text")),
            s.show.as_deref() == Some(SHOW_BEFORE),
            list(&quoted(&s.nodes)),
            list(&quoted(&s.edges)),
            lines.join(", "),
        );
    }
    out.push_str("    ],\n");
}

fn render_lesson(out: &mut String, l: &Lesson) {
    let base = format!("{LESSON_KEY_PREFIX}{}", l.id);
    let _ = writeln!(
        out,
        "  {{\n    id: {:?},\n    category: {:?},",
        l.id, l.category
    );
    for t in LESSON_TEXTS {
        let name = t.replace("when-not", "whenNot");
        let _ = writeln!(out, "    {name}: {},", key_ref(&format!("{base}-{t}")));
    }
    render_diagram(out, &base, &l.diagram);
    render_steps(out, &base, &l.steps);
    render_code_and_tryout(out, &base, l);
}

fn render_code_and_tryout(out: &mut String, base: &str, l: &Lesson) {
    out.push_str("    code: {\n");
    for lang in LESSON_LANGUAGES {
        let Some(c) = l.code.get(lang) else { continue };
        let _ = writeln!(
            out,
            "      {lang}: {{ before: {:?}, after: {:?} }},",
            c.before, c.after
        );
    }
    out.push_str("    },\n");
    let _ = writeln!(
        out,
        "    tryout: {{\n      event: {:?},\n      parts: [",
        l.tryout.event
    );
    for p in &l.tryout.parts {
        let _ = writeln!(
            out,
            "        {{ id: {:?}, name: {:?}, on: {}, log: {:?}, note: {} }},",
            p.id,
            p.name,
            p.on,
            p.log,
            key_ref(&format!("{base}-part-{}", p.id))
        );
    }
    out.push_str("      ],\n    },\n  },\n");
}

/// Renders the complete generated TypeScript file.
#[must_use]
pub fn render_ts(lessons: &[Lesson]) -> String {
    let mut out = format!("// {LESSONS_NOTICE}\n\n");
    out.push_str("import { I18N_KEYS } from \"../../shared/i18n/keys\";\n");
    out.push_str("import type { Lesson } from \"./types\";\n\n");
    out.push_str("/** The lessons of the page, in the order of the list. */\nexport const LESSONS: readonly Lesson[] = [\n");
    for l in lessons {
        render_lesson(&mut out, l);
    }
    out.push_str("];\n");
    out
}

/// Variant name of a label such as `single_instance` or `interface`.
fn variant(label: &str) -> String {
    label
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

fn strings(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("{item:?}")).collect();
    quoted.join(", ")
}

/// One line of the rule table.
fn render_rule(lesson: &Lesson) -> String {
    let d = &lesson.detect;
    let kinds: Vec<String> = d
        .base_kinds
        .iter()
        .map(|k| format!("SymbolKind::{}", variant(k)))
        .collect();
    let demands: Vec<String> = d
        .demands
        .iter()
        .map(|demand| format!("PatternDemand::{}", variant(demand)))
        .collect();
    let also = d.also.as_deref().map_or_else(
        || "None".to_owned(),
        |s| format!("Some(PatternShape::{})", variant(s)),
    );
    format!(
        "    PatternRule {{ id: {:?}, shape: PatternShape::{}, base_kinds: &[{}], min_variants: {}, type_hints: &[{}], member_hints: &[{}], measured: {}, hint_required: {}, demands: &[{}], also: {} }},\n",
        lesson.id,
        variant(&d.shape),
        kinds.join(", "),
        d.min_variants,
        strings(&d.type_hints),
        strings(&d.member_hints),
        d.measured,
        d.hint_required,
        demands.join(", "),
        also,
    )
}

/// Renders the table of the pattern rules for `codeskimr_domain`.
#[must_use]
pub fn render_rust(lessons: &[Lesson]) -> String {
    let mut out = format!("// {PATTERN_TABLE_NOTICE}\n\n");
    out.push_str("use crate::pattern_rule::{PatternDemand, PatternRule, PatternShape};\n");
    out.push_str("use crate::symbol::SymbolKind;\n\n");
    out.push_str(
        "/// The rules of every pattern that has a lesson, in the order of the lesson files.\n",
    );
    out.push_str("#[rustfmt::skip]\n");
    let _ = writeln!(
        out,
        "pub static PATTERN_RULES: [PatternRule; {}] = [",
        lessons.len()
    );
    for lesson in lessons {
        out.push_str(&render_rule(lesson));
    }
    out.push_str("];\n");
    out
}
