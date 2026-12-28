use codeskimr_codes::Coded;

use super::*;

fn refused(kind: BaseKind, name: &str) -> bool {
    BaseRequest::parse(kind, name).is_err_and(|error| error.code() == ErrorCode::RequestInvalid)
}

#[test]
fn a_tag_a_branch_and_a_commit_are_taken_as_they_are() {
    for (kind, name) in [
        (BaseKind::Tag, "v1.2.0"),
        (BaseKind::Tag, "release/2026-12"),
        (BaseKind::Branch, "feature/new-thing"),
        (BaseKind::Commit, "3fa9c21"),
        (BaseKind::Commit, "0123456789abcdef0123456789ABCDEF01234567"),
    ] {
        let target = BaseRequest::parse(kind, name).unwrap();
        assert_eq!((target.kind(), target.name()), (kind, name));
    }
}

#[test]
fn a_name_that_is_a_path_an_option_or_a_revision_expression_is_refused() {
    for name in [
        "",
        "-x",
        "--upload-pack=evil",
        "../outside",
        "a..b",
        "a b",
        "/abs",
        "dir/",
        "a//b",
        ".hidden",
        "a/.hidden",
        "x.lock",
        "a/b.lock",
        "name.",
        "HEAD~1",
        "HEAD^",
        "main@{1}",
        "a:b",
        "a?b",
        "a*b",
        "a[b",
        "a\\b",
        "line\nbreak",
        "tab\there",
    ] {
        assert!(refused(BaseKind::Tag, name), "{name:?}");
        assert!(refused(BaseKind::Branch, name), "{name:?}");
    }
}

#[test]
fn a_commit_needs_seven_to_forty_hexadecimal_characters() {
    for name in ["", "abc", "3fa9c2", "3fa9c2g", "main", &"a".repeat(41)] {
        assert!(refused(BaseKind::Commit, name), "{name:?}");
    }
}

#[test]
fn a_release_and_a_name_that_is_too_long_are_refused() {
    assert!(refused(BaseKind::Release, "v1.0.0"));
    assert!(refused(BaseKind::Tag, &"a".repeat(201)));
}
