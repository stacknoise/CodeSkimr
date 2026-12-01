use codeskimr_domain::SymbolKind;

use crate::manifest::TestCodeRules;

fn rust() -> TestCodeRules {
    TestCodeRules {
        words: vec!["test".to_owned(), "rstest".to_owned()],
        except_words: vec!["not".to_owned(), "cfg_attr".to_owned()],
        ..TestCodeRules::default()
    }
}

fn marked(rules: &TestCodeRules, decoration: &str) -> bool {
    rules.marks(decoration, SymbolKind::Function, "run")
}

#[test]
fn a_word_of_the_pack_in_a_decoration_marks_the_declaration() {
    let rules = rust();
    for decoration in [
        "#[test]",
        "#[tokio::test]",
        "#[cfg(test)]",
        "#[cfg(all(test, unix))]",
        "#[rstest] #[case(1)]",
    ] {
        assert!(marked(&rules, decoration), "{decoration}");
    }
}

#[test]
fn only_whole_words_count() {
    let rules = rust();
    for decoration in [
        "#[testing]",
        "#[test_helper]",
        "#[contest]",
        "#[derive(Debug)]",
    ] {
        assert!(!marked(&rules, decoration), "{decoration}");
    }
}

#[test]
fn an_exception_word_takes_the_mark_back_wherever_it_stands() {
    let rules = rust();
    assert!(!marked(&rules, "#[cfg(not(test))]"));
    assert!(!marked(&rules, "#[cfg_attr(test, derive(Debug))]"));
    assert!(!marked(&rules, "#[test] #[cfg(not(unix))]"));
}

#[test]
fn text_in_double_quotes_is_not_read() {
    let rules = rust();
    assert!(!marked(&rules, "#[cfg(feature = \"test\")]"));
    assert!(marked(&rules, "#[cfg(feature = \"x\")] #[test]"));
}

#[test]
fn names_count_by_prefix_for_the_kinds_the_pack_names() {
    let rules = TestCodeRules {
        callable_prefixes: vec!["test_".to_owned()],
        type_prefixes: vec!["Test".to_owned()],
        ..TestCodeRules::default()
    };
    assert!(rules.marks("", SymbolKind::Function, "test_adds"));
    assert!(rules.marks("", SymbolKind::Method, "test_adds"));
    assert!(!rules.marks("", SymbolKind::Function, "adds"));
    assert!(!rules.marks("", SymbolKind::Field, "test_adds"));
    assert!(rules.marks("", SymbolKind::Class, "TestSuite"));
    assert!(!rules.marks("", SymbolKind::Class, "test_suite"));
    assert!(!rules.marks("", SymbolKind::Function, "Te"));
}

#[test]
fn a_callable_is_a_test_by_its_whole_name() {
    let rules = TestCodeRules {
        callable_names: vec!["TEST".to_owned(), "TEST_F".to_owned()],
        ..TestCodeRules::default()
    };
    assert!(rules.marks("", SymbolKind::Function, "TEST"));
    assert!(rules.marks("", SymbolKind::Method, "TEST_F"));
    assert!(!rules.marks("", SymbolKind::Function, "TEST_FLAG"));
    assert!(!rules.marks("", SymbolKind::Function, "TESTING"));
    assert!(!rules.marks("", SymbolKind::Function, "test"));
    assert!(!rules.marks("", SymbolKind::Class, "TEST"));
}

#[test]
fn a_class_is_a_test_by_the_end_of_its_name_as_written() {
    let rules = TestCodeRules {
        type_suffixes: vec!["Test".to_owned(), "TestCase".to_owned()],
        ..TestCodeRules::default()
    };
    assert!(rules.marks("", SymbolKind::Class, "OrderTest"));
    assert!(rules.marks("", SymbolKind::Class, "OrderTestCase"));
    assert!(!rules.marks("", SymbolKind::Class, "Contest"));
    assert!(!rules.marks("", SymbolKind::Class, "Test2"));
    assert!(!rules.marks("", SymbolKind::Function, "OrderTest"));
    assert!(!rules.marks("", SymbolKind::Class, "st"));
}

#[test]
fn the_case_is_ignored_only_if_the_pack_says_so() {
    let mut rules = TestCodeRules {
        words: vec!["TESTING".to_owned()],
        ..TestCodeRules::default()
    };
    assert!(!marked(&rules, "for testing"));
    rules.ignore_case = true;
    assert!(marked(&rules, "for testing"));
}

#[test]
fn with_ignored_arguments_only_the_name_of_a_decoration_counts() {
    let rules = TestCodeRules {
        words: vec!["Test".to_owned()],
        ignore_arguments: true,
        ..TestCodeRules::default()
    };
    assert!(marked(&rules, "@Test"));
    assert!(marked(&rules, "@Test(timeout = 1)"));
    assert!(marked(&rules, "@org.junit.Test"));
    assert!(marked(&rules, "[Theory, Test(1)]"));
    assert!(!marked(&rules, "@Import(Test.class)"));
    assert!(!marked(&rules, "[Authorize(Roles = Test)]"));
    assert!(!marked(&rules, "@Import(Other(Test))"));
}

#[test]
fn without_it_the_arguments_count_as_well() {
    let rules = TestCodeRules {
        words: vec!["test".to_owned()],
        ..TestCodeRules::default()
    };
    assert!(marked(&rules, "#[cfg(test)]"));
}
