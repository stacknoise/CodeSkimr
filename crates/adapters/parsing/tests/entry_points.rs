//! The packs mark the functions and methods that the runtime or a framework calls by name
//! (ADR 0151).

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/inline.rs"]
mod inline;

#[cfg(test)]
mod tests {
    use super::inline::facts_of;

    const PYTHON: &str = "class Config:\n    def __post_init__(self):\n        pass\n\n    \
        def __str__(self):\n        return ''\n\n    def __mangled(self):\n        pass\n\n    \
        def orphan(self):\n        pass\n\n\
        async def async_setup_entry(hass, entry):\n    return True\n\n\
        async def async_step_user(self, user_input=None):\n    return None\n";

    const PHP: &str = "<?php\nclass Money {\n    public function __toString() { return ''; }\n    \
        public function orphan() {}\n}\n";

    /// The names of the symbols of `source` that the pack marked as entry points.
    fn entries(language: &str, file: &str, source: &str) -> Vec<String> {
        let facts = facts_of(language, file, source);
        let mut names: Vec<String> = facts
            .symbols
            .iter()
            .filter(|symbol| symbol.is_entry)
            .map(|symbol| symbol.name.to_string())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn python_marks_dunders_and_framework_entry_points() {
        assert_eq!(
            entries("python", "config.py", PYTHON),
            [
                "__post_init__",
                "__str__",
                "async_setup_entry",
                "async_step_user"
            ]
        );
    }

    #[test]
    fn php_marks_the_magic_methods() {
        assert_eq!(entries("php", "money.php", PHP), ["__toString"]);
    }

    #[test]
    fn a_pack_without_the_table_marks_nothing() {
        let source =
            "struct A;\nimpl A {\n    fn __proto__(&self) {}\n    fn async_step_x(&self) {}\n}\n";
        assert_eq!(entries("rust", "a.rs", source), Vec::<String>::new());
    }

    const LIT: &str = "export class Dial extends LitElement {\n  connectedCallback() {}\n  \
        render() {}\n  updated() {}\n  spin() {}\n  override reset() {}\n  \
        override get label() { return ''; }\n}\n\
        export function render() {}\n";

    #[test]
    fn typescript_marks_lifecycle_methods_and_members_that_say_override() {
        assert_eq!(
            entries("typescript", "dial.ts", LIT),
            ["connectedCallback", "label", "render", "reset", "updated"]
        );
    }

    #[test]
    fn a_free_function_of_a_lifecycle_name_is_no_entry_point() {
        let source = "export function render() {}\nexport function updated() {}\n";
        assert_eq!(entries("typescript", "a.ts", source), Vec::<String>::new());
    }

    #[test]
    fn javascript_marks_lifecycle_methods_but_has_no_override_keyword() {
        let source = "export class W {\n  disconnectedCallback() {}\n  hostDisconnected() {}\n  \
            spin() {}\n}\n";
        assert_eq!(
            entries("javascript", "w.js", source),
            ["disconnectedCallback", "hostDisconnected"]
        );
    }

    const GO: &str =
        "package p\n\nfunc Testimonial() {}\n\nfunc TestUser(t *T) {}\n\nfunc main() {}\n";

    #[test]
    fn go_prefixes_count_in_test_files_only() {
        assert_eq!(
            entries("go", "p_test.go", GO),
            ["TestUser", "Testimonial", "main"]
        );
        assert_eq!(entries("go", "p.go", GO), ["main"]);
    }

    #[test]
    fn an_abap_report_is_an_entry_point() {
        let source = "REPORT zdemo.\nWRITE 'hi'.\n";
        assert_eq!(entries("abap", "zdemo.prog.abap", source), ["zdemo"]);
    }
}
