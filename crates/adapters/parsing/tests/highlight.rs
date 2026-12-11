//! The highlighter colours code with the `highlights.scm` of the shipped packs (ADR 0064).

use std::path::Path;

use codeskimr_application::ports::{SyntaxHighlighter, TokenClass, TokenSpan};
use codeskimr_domain::RelativePath;
use codeskimr_parsing::TreeSitterHighlighter;

fn highlighter() -> TreeSitterHighlighter {
    TreeSitterHighlighter::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages"))
}

fn run(path: &str, code: &[&str]) -> Vec<TokenSpan> {
    let lines: Vec<String> = code.iter().map(|line| (*line).to_owned()).collect();
    // A path that is no path gives no runs, which the assertions of every test would notice.
    RelativePath::new(path).map_or_else(
        |_| Vec::new(),
        |path| highlighter().highlight(&path, &lines),
    )
}

/// The text of the runs that carry `class`.
fn texts(code: &[&str], spans: &[TokenSpan], class: TokenClass) -> Vec<String> {
    spans
        .iter()
        .filter(|span| span.class == class)
        .filter_map(|span| {
            let line = code.get(span.line as usize)?;
            line.get(span.start as usize..span.end as usize)
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn rust_keywords_strings_numbers_and_comments_get_their_classes() {
    let code = [
        "// note",
        "fn answer() -> u32 {",
        "    let s = \"x\"; 42",
        "}",
    ];
    let spans = run("src/lib.rs", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["// note"]);
    assert_eq!(texts(&code, &spans, TokenClass::Keyword), ["fn", "let"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["\"x\""]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["42"]);
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["answer"]);
    assert_eq!(texts(&code, &spans, TokenClass::Type), ["u32"]);
}

#[test]
fn a_block_comment_over_two_lines_is_one_run_per_line() {
    let code = ["/* one", "two */ let x = 1;"];
    let spans = run("a.rs", &code);
    assert_eq!(
        texts(&code, &spans, TokenClass::Comment),
        ["/* one", "two */"]
    );
}

#[test]
fn the_runs_do_not_overlap_and_follow_the_text() {
    let code = ["#[derive(Debug)]", "struct A { b: \"é\" }"];
    let spans = run("a.rs", &code);
    let order: Vec<_> = spans.iter().map(|s| (s.line, s.start)).collect();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(order, sorted);
    for pair in spans.windows(2) {
        assert!(pair[0].line != pair[1].line || pair[0].end <= pair[1].start);
    }
}

#[test]
fn other_languages_are_coloured_by_their_own_pack() {
    let py = ["def f(x):", "    return 'a'  # c"];
    let spans = run("m.py", &py);
    assert_eq!(texts(&py, &spans, TokenClass::Keyword), ["def", "return"]);
    assert_eq!(texts(&py, &spans, TokenClass::Comment), ["# c"]);
    let ts = ["const n: number = 1;"];
    assert_eq!(texts(&ts, &run("a.ts", &ts), TokenClass::Number), ["1"]);
}

#[test]
fn an_unknown_extension_or_empty_code_gives_no_runs() {
    assert_eq!(run("notes.txt", &["fn x"]).len(), 0);
    assert_eq!(run("noextension", &["fn x"]).len(), 0);
    assert_eq!(run("a.rs", &[]).len(), 0);
}

#[test]
fn a_missing_languages_folder_gives_no_runs() {
    let none = TreeSitterHighlighter::new(Path::new("/nowhere/languages"));
    let lines = vec!["fn x() {}".to_owned()];
    assert_eq!(
        none.highlight(&RelativePath::new("a.rs").expect("a path"), &lines)
            .len(),
        0
    );
}

#[test]
fn c_is_coloured_by_its_own_pack() {
    let code = [
        "#include <stdio.h>",
        "/* note */",
        "static int add(int a) {",
        "    return a + 42; // done",
        "}",
        "const char *s = \"x\\n\";",
    ];
    let spans = run("kernel/main.c", &code);
    assert_eq!(
        texts(&code, &spans, TokenClass::Comment),
        ["/* note */", "// done"]
    );
    assert_eq!(
        texts(&code, &spans, TokenClass::Keyword),
        ["static", "return", "const"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["42"]);
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["add"]);
    assert_eq!(
        texts(&code, &spans, TokenClass::Type),
        ["int", "int", "char"]
    );
    assert!(texts(&code, &spans, TokenClass::String).contains(&"<stdio.h>".to_owned()));
}

#[test]
fn cpp_is_coloured_by_its_own_pack() {
    let code = [
        "class Box { public: int size() const; };",
        "int main() { return 7; /* x */ }",
    ];
    let spans = run("a.cpp", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["/* x */"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["7"]);
    let keywords = texts(&code, &spans, TokenClass::Keyword);
    assert!(keywords.contains(&"class".to_owned()) && keywords.contains(&"public".to_owned()));
    assert!(texts(&code, &spans, TokenClass::Function).contains(&"main".to_owned()));
}

#[test]
fn go_is_coloured_by_its_own_pack() {
    let code = [
        "package main",
        "// note",
        "func add(a int) int { return a + 1 }",
        "var s = \"x\"",
    ];
    let spans = run("main.go", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["// note"]);
    assert_eq!(
        texts(&code, &spans, TokenClass::Keyword),
        ["package", "func", "return", "var"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["add"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["1"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["\"x\""]);
}

#[test]
fn ruby_is_coloured_by_its_own_pack() {
    let code = ["# note", "def add(a)", "  a + 1 if a", "end", "x = \"s\""];
    let spans = run("a.rb", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["# note"]);
    assert_eq!(
        texts(&code, &spans, TokenClass::Keyword),
        ["def", "if", "end"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["add"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["1"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["\"s\""]);
}

#[test]
fn swift_is_coloured_by_its_own_pack() {
    let code = [
        "/* note */",
        "struct P { let s = \"x\" }",
        "func add() -> Int { 1 }",
    ];
    let spans = run("a.swift", &code);
    let classes = |class| texts(&code, &spans, class);
    assert_eq!(classes(TokenClass::Comment), ["/* note */"]);
    assert_eq!(classes(TokenClass::String), ["\"x\""]);
    assert_eq!(classes(TokenClass::Keyword), ["struct", "let", "func"]);
    assert_eq!(classes(TokenClass::Function), ["add"]);
}

#[test]
fn abap_is_coloured_by_its_own_pack() {
    let code = [
        "* note",
        "CLASS zcl_a IMPLEMENTATION.",
        "  METHOD run.",
        "    IF a > 1.",
        "      x = 'q'.",
        "    ENDIF.",
        "  ENDMETHOD.",
        "ENDCLASS.",
    ];
    let spans = run("a.abap", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["* note"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["'q'"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["1"]);
    let keywords = texts(&code, &spans, TokenClass::Keyword);
    assert!(keywords.contains(&"CLASS".to_owned()), "{keywords:?}");
    assert!(keywords.contains(&"IF".to_owned()), "{keywords:?}");
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["run"]);
}

#[test]
fn php_is_coloured_by_its_own_pack() {
    let code = [
        "<?php",
        "// note",
        "function add($a) { return $a + 1; }",
        "$s = 'x';",
    ];
    let spans = run("a.php", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["// note"]);
    assert_eq!(
        texts(&code, &spans, TokenClass::Keyword),
        ["function", "return"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["add"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["1"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["'x'"]);
}

#[test]
fn r_is_coloured_by_its_own_pack() {
    let code = [
        "# note",
        "add <- function(a) {",
        "  if (a) 1 else NULL",
        "}",
        "x = \"s\"",
    ];
    let spans = run("a.R", &code);
    assert_eq!(texts(&code, &spans, TokenClass::Comment), ["# note"]);
    assert_eq!(
        texts(&code, &spans, TokenClass::Keyword),
        ["function", "if", "else"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Function), ["add"]);
    assert_eq!(texts(&code, &spans, TokenClass::Number), ["1", "NULL"]);
    assert_eq!(texts(&code, &spans, TokenClass::String), ["\"s\""]);
}

#[test]
fn types_and_escaped_strings_are_coloured_in_go_php_and_ruby() {
    let go = ["type Box struct{}", "var s = \"a\\n\""];
    let spans = run("a.go", &go);
    assert!(texts(&go, &spans, TokenClass::Type).contains(&"Box".to_owned()));
    assert_eq!(texts(&go, &spans, TokenClass::String), ["\"a\\n\""]);
    let php = ["<?php", "class Box {}", "$s = \"a\\n\";"];
    let spans = run("a.php", &php);
    assert_eq!(texts(&php, &spans, TokenClass::Type), ["Box"]);
    assert_eq!(texts(&php, &spans, TokenClass::String), ["\"a\\n\""]);
    let rb = ["class Box", "end", "x = \"a\\n\""];
    let spans = run("a.rb", &rb);
    assert_eq!(texts(&rb, &spans, TokenClass::Type), ["Box"]);
    assert_eq!(texts(&rb, &spans, TokenClass::String), ["\"a\\n\""]);
}

#[test]
fn ruby_constants_in_capitals_are_not_coloured_as_types() {
    let code = ["MAX_SIZE = 3", "class Box", "end", "y = Box.new(MAX_SIZE)"];
    let spans = run("a.rb", &code);
    // A constant has the class of the other constants (`true`, `nil`, numbers).
    assert_eq!(
        texts(&code, &spans, TokenClass::Number),
        ["MAX_SIZE", "3", "MAX_SIZE"]
    );
    assert_eq!(texts(&code, &spans, TokenClass::Type), ["Box", "Box"]);
}

/// The function and type runs of a fragment, to see how its pack reads it.
fn names(path: &str, code: &[&str], class: TokenClass) -> Vec<String> {
    texts(code, &run(path, code), class)
}

#[test]
fn a_csharp_interface_signature_is_a_method_not_a_local_function() {
    let code = ["JsonThing Convert(JsonThing file);"];
    assert_eq!(
        names("src/Mapper.cs", &code, TokenClass::Function),
        ["Convert"]
    );
}

#[test]
fn a_java_signature_is_coloured_inside_the_class_frame() {
    let code = ["int count(String name);"];
    assert_eq!(names("A.java", &code, TokenClass::Function), ["count"]);
    assert_eq!(names("A.java", &code, TokenClass::Type), ["int", "String"]);
}

#[test]
fn a_kotlin_signature_is_coloured_inside_the_class_frame() {
    let code = ["fun count(name: String): Int"];
    assert_eq!(names("A.kt", &code, TokenClass::Function), ["count"]);
}

#[test]
fn a_typescript_interface_member_is_coloured_inside_the_interface_frame() {
    let code = ["load(name: string): number;"];
    assert_eq!(names("a.ts", &code, TokenClass::Function), ["load"]);
}

#[test]
fn a_rust_trait_method_is_coloured_inside_the_trait_frame() {
    let code = ["fn load(&self, name: &str) -> u32;"];
    assert_eq!(names("a.rs", &code, TokenClass::Function), ["load"]);
    assert_eq!(names("a.rs", &code, TokenClass::Keyword), ["fn", "self"]);
}

#[test]
fn a_php_method_signature_is_coloured_inside_the_class_frame() {
    let code = ["public function load(string $name): int;"];
    assert_eq!(names("a.php", &code, TokenClass::Function), ["load"]);
}

#[test]
fn a_go_interface_method_is_coloured_inside_the_interface_frame() {
    let code = ["Load(name string) (n int, err error)"];
    assert_eq!(
        names("a.go", &code, TokenClass::Type),
        ["string", "int", "error"]
    );
}

#[test]
fn a_python_piece_and_a_normal_rust_function_are_coloured_as_before() {
    let python = ["def load(name):", "    return 1"];
    assert_eq!(
        names("a.py", &python, TokenClass::Keyword),
        ["def", "return"]
    );
    let rust = ["fn load() -> u32 {", "    42", "}"];
    assert_eq!(names("a.rs", &rust, TokenClass::Function), ["load"]);
    assert_eq!(names("a.rs", &rust, TokenClass::Number), ["42"]);
}

#[test]
fn a_whole_file_is_never_put_into_a_frame() {
    let mut code = vec!["class Alpha".to_owned(), "{".to_owned()];
    code.extend((0..20).map(|n| format!("    int Field{n} = {n};")));
    code.push("}".to_owned());
    let lines: Vec<&str> = code.iter().map(String::as_str).collect();
    let spans = run("A.cs", &lines);
    let types = texts(&lines, &spans, TokenClass::Type);
    assert_eq!(types.first().map(String::as_str), Some("Alpha"));
    assert_eq!(types.len(), 21);
}

#[test]
fn a_piece_that_is_coloured_or_has_no_colours_has_not_given_up() {
    let lines = vec!["fn f() {}".to_owned()];
    for path in ["src/a.rs", "notes/a.unknownext"] {
        let path = RelativePath::new(path).expect("a relative path");
        assert!(!highlighter().colour(&path, &lines).gave_up, "{path}");
    }
}

#[test]
fn a_piece_that_runs_out_of_time_gives_up_without_colours() {
    let lines: Vec<String> = vec!["fn f(a: u32) -> u32 { a + 1 }".to_owned(); 3000];
    let path = RelativePath::new("src/long.rs").expect("a relative path");
    let patient = highlighter().colour(&path, &lines);
    assert!(!patient.gave_up && !patient.spans.is_empty());
    let hurried = highlighter()
        .with_time_cap(std::time::Duration::ZERO)
        .colour(&path, &lines);
    assert!(hurried.gave_up, "no time, yet it did not give up");
    assert_eq!(hurried.spans, Vec::new());
}

#[test]
fn a_substitution_in_a_template_string_is_coloured_as_code() {
    let code = ["const t = tag`a ${count(1)} b ${ok ? \"x\" : name} c`;"];
    for path in ["a.ts", "a.tsx", "a.js"] {
        let spans = run(path, &code);
        let strings = texts(&code, &spans, TokenClass::String);
        assert_eq!(
            strings,
            ["`a ", " b ", "\"x\"", " c`"],
            "{path}: only the literal parts and real strings are strings"
        );
        assert_eq!(texts(&code, &spans, TokenClass::Function), ["tag", "count"]);
        assert_eq!(texts(&code, &spans, TokenClass::Number), ["1"]);
    }
}
