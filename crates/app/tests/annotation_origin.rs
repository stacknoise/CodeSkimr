//! Every place that turns the content of an annotation into an answer also says where its words
//! come from (ADR 0257, issue #1914): a task of the AI code review is no confirmed text of a
//! person and must never look like one. A new read path (an MCP tool, an export, the
//! instructions) has to use the one the list below knows, or be added to it on purpose.

#[cfg(test)]
mod product;

use std::fs;

/// The files that read `ContentTexts` or the text and title of `annotation.content`, and with
/// them the words of an annotation: the conversion itself and the two answers made from it (REST
/// and CLI through `annotation_wire`, MCP through `item`, which `get_context` and the briefing
/// reuse).
const READERS: [&str; 4] = [
    "application/src/annotations/read.rs",
    "application/src/annotations/mod.rs",
    "app/src/ui_commands/annotation_wire.rs",
    "mcp/src/tools/annotations.rs",
];

/// The consumers among them, which must name the origin themselves.
const ANSWERS: [&str; 2] = [
    "app/src/ui_commands/annotation_wire.rs",
    "mcp/src/tools/annotations.rs",
];

const WORDS: [&str; 3] = [
    "ContentTexts",
    "annotation.content.text",
    "annotation.content.title",
];

#[test]
fn only_the_known_read_paths_turn_annotation_words_into_answers() {
    let files = product::product_sources();
    assert!(
        files.len() > 50,
        "the scan found too few files: {}",
        files.len()
    );
    let offenders: Vec<_> = files
        .iter()
        .filter(|file| !READERS.iter().any(|known| file.ends_with(known)))
        .filter(|file| {
            let text = fs::read_to_string(file).unwrap();
            WORDS.iter().any(|word| text.contains(word))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "a new read path for annotations must show `origin` and be listed here: {offenders:?}"
    );
}

#[test]
fn the_answers_made_from_annotations_name_the_origin() {
    let files = product::product_sources();
    for answer in ANSWERS {
        let file = files
            .iter()
            .find(|file| file.ends_with(answer))
            .unwrap_or_else(|| panic!("{answer} is gone: update the list"));
        let text = fs::read_to_string(file).unwrap();
        assert!(
            text.contains("origin: ") || text.contains("origin:"),
            "{answer} does not fill the field `origin`"
        );
    }
}
