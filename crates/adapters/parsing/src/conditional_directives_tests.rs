use std::borrow::Cow;

use super::prepare;

#[test]
fn the_lines_of_conditionals_become_spaces_of_the_same_width() {
    let source = "#if A\nint a;\n  #  else\nint b;\n#endif // A\n#ifndef X\n#elif defined(Y)\n";
    let fixed = prepare(source);
    assert_eq!(
        fixed,
        "     \nint a;\n         \nint b;\n           \n         \n                \n"
    );
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn other_directives_stay_as_they_are() {
    let source = "#include <a.h>\n#define IF 1\n#pragma once\n#ifdefined\n#error text\n";
    assert!(matches!(prepare(source), Cow::Borrowed(_)));
}

#[test]
fn a_directive_that_goes_on_in_the_next_line_is_blanked_as_a_whole() {
    let fixed = prepare("#if defined(A) && \\\n    defined(B)\nint a;\n");
    assert_eq!(fixed, "                   \n              \nint a;\n");
}

#[test]
fn windows_line_ends_stay() {
    let source = "#ifdef A\r\nint a;\r\n#endif\r\n";
    let fixed = prepare(source);
    assert_eq!(fixed, "        \r\nint a;\r\n      \r\n");
}
