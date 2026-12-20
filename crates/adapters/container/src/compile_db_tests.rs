use super::*;

const ROOT: &str = "/work/project";

fn db(command: &str) -> String {
    serde_json::json!([{
        "directory": "/work/project/build",
        "file": "/work/project/src/a.cpp",
        "command": command,
    }])
    .to_string()
}

fn flag_of(command: &str) -> Option<String> {
    match check_compile_db(&db(command), ROOT) {
        Err(Rejection::Flag { flag, .. }) => Some(flag),
        _ => None,
    }
}

#[test]
fn a_usual_cmake_command_passes() {
    let command = "/usr/bin/c++ -DNDEBUG -DNAME=\"a b\" -I/work/project/include -isystem /usr/include/x \
        -O2 -g -std=c++17 -Wall -Wextra -fPIC -fno-exceptions -MD -MT a.o -MF a.o.d -o a.o -c /work/project/src/a.cpp";
    assert_eq!(check_compile_db(&db(command), ROOT), Ok(1));
}

#[test]
fn the_arguments_form_is_read_like_the_command_form() {
    let text = serde_json::json!([{
        "directory": "/work/project",
        "file": "src/a.c",
        "arguments": ["clang-18", "-c", "-Iinclude", "src/a.c", "-o", "a.o"],
    }])
    .to_string();
    assert_eq!(check_compile_db(&text, ROOT), Ok(1));
}

#[test]
fn flags_that_load_code_or_read_files_are_refused() {
    for flag in [
        "-fplugin=/tmp/evil.so",
        "-fpass-plugin=/tmp/evil.so",
        "-Xclang",
        "-Xpreprocessor",
        "-load",
        "@/work/project/args.rsp",
        "-Wl,-rpath,/x",
        "-Wp,-include,/etc/passwd",
        "-fprofile-use=/etc/passwd",
        "-specs=/tmp/specs",
        "-B/tmp",
        "--config=/tmp/x.cfg",
        "-mllvm",
    ] {
        let command = ["gcc -c ", flag, " /work/project/src/a.cpp"].concat();
        assert_eq!(flag_of(&command).as_deref(), Some(flag), "{flag}");
    }
}

#[test]
fn a_path_that_leaves_the_project_is_refused() {
    for command in [
        "gcc -I/home/user/other -c /work/project/src/a.cpp",
        "gcc -include /etc/passwd -c /work/project/src/a.cpp",
        "gcc -I../../.. -c /work/project/src/a.cpp",
        "gcc -o /tmp/out -c /work/project/src/a.cpp",
        "gcc -MF /etc/cron.d/x -c /work/project/src/a.cpp",
        "gcc -c /etc/passwd",
        "gcc -isystem /usr/../etc -c /work/project/src/a.cpp",
    ] {
        assert!(
            matches!(
                check_compile_db(&db(command), ROOT),
                Err(Rejection::Path { .. })
            ),
            "{command}"
        );
    }
}

#[test]
fn an_entry_outside_the_project_is_refused() {
    let text = serde_json::json!([{
        "directory": "/work/project",
        "file": "/work/project/../other/a.c",
        "command": "gcc -c a.c",
    }])
    .to_string();
    assert!(matches!(
        check_compile_db(&text, ROOT),
        Err(Rejection::Path { .. })
    ));
}

#[test]
fn a_program_that_is_no_compiler_is_refused() {
    for program in [
        "ccache",
        "sh",
        "/usr/bin/python3",
        "distcc",
        "gcc-wrapper",
        "my-gcc-x",
    ] {
        let command = [program, " -c /work/project/src/a.cpp"].concat();
        assert!(
            matches!(
                check_compile_db(&db(&command), ROOT),
                Err(Rejection::Program { .. })
            ),
            "{program}"
        );
    }
    for program in [
        "gcc",
        "g++-13",
        "x86_64-linux-gnu-gcc-13",
        "/usr/bin/clang++-18",
        "cc",
    ] {
        let command = [program, " -c /work/project/src/a.cpp"].concat();
        assert_eq!(check_compile_db(&db(&command), ROOT), Ok(1), "{program}");
    }
}

#[test]
fn text_that_is_no_database_is_refused() {
    assert_eq!(check_compile_db("not json", ROOT), Err(Rejection::NotJson));
    assert_eq!(check_compile_db("{}", ROOT), Err(Rejection::NoEntries));
    assert_eq!(check_compile_db("[]", ROOT), Err(Rejection::NoEntries));
    assert_eq!(
        check_compile_db("[{\"file\":\"a.c\"}]", ROOT),
        Err(Rejection::BadEntry { entry: 0 })
    );
    assert_eq!(
        check_compile_db(&db("gcc -DX=\"open"), ROOT),
        Err(Rejection::BadQuoting { entry: 0 })
    );
}

#[test]
fn the_first_bad_entry_is_named_by_its_position() {
    let good =
        serde_json::json!({"directory": "/work/project", "file": "a.c", "command": "gcc -c a.c"});
    let bad = serde_json::json!({"directory": "/work/project", "file": "b.c", "command": "gcc -fplugin=x -c b.c"});
    let text = serde_json::json!([good, bad]).to_string();
    assert_eq!(
        check_compile_db(&text, ROOT),
        Err(Rejection::Flag {
            entry: 1,
            flag: "-fplugin=x".to_owned()
        })
    );
}

#[test]
fn quotes_and_backslashes_group_like_in_a_shell() {
    assert_eq!(
        split_words(r#"gcc -DA="x y" 'b c' d\ e"#),
        Some(vec![
            "gcc".into(),
            "-DA=x y".into(),
            "b c".into(),
            "d e".into()
        ])
    );
    assert_eq!(split_words("gcc 'open"), None);
}

#[test]
fn the_words_are_split_like_the_indexer_splits_them() {
    // Inside single quotes a backslash is plain text.
    assert_eq!(
        split_words(r"gcc 'a\'"),
        Some(vec!["gcc".into(), r"a\".into()])
    );
    // Inside double quotes a backslash protects only the quote and itself.
    assert_eq!(
        split_words(r#"gcc "a\b\"c\\""#),
        Some(vec!["gcc".into(), r#"a\b"c\"#.into()])
    );
}

#[test]
fn a_relative_directory_is_refused() {
    let text =
        serde_json::json!([{"directory": "work/project", "file": "a.c", "command": "gcc -c a.c"}])
            .to_string();
    assert_eq!(
        check_compile_db(&text, ROOT),
        Err(Rejection::BadEntry { entry: 0 })
    );
}

#[test]
fn a_program_in_the_project_is_refused() {
    for program in [
        "/work/project/bin/gcc",
        "./evil-gcc",
        "../gcc",
        "bin/gcc",
        "/usr/../work/project/gcc",
    ] {
        let command = [program, " -c /work/project/src/a.cpp"].concat();
        assert!(
            matches!(
                check_compile_db(&db(&command), ROOT),
                Err(Rejection::Program { .. })
            ),
            "{program}"
        );
    }
    let strange = "g;cc -c /work/project/src/a.cpp";
    assert!(matches!(
        check_compile_db(&db(strange), ROOT),
        Err(Rejection::Program { .. })
    ));
}

#[test]
fn an_entry_with_command_and_arguments_is_refused() {
    let text = serde_json::json!([{
        "directory": "/work/project", "file": "a.c", "command": "gcc -c a.c", "arguments": ["gcc", "-c", "a.c"],
    }])
    .to_string();
    assert_eq!(
        check_compile_db(&text, ROOT),
        Err(Rejection::BadEntry { entry: 0 })
    );
}

#[test]
fn a_repeated_key_is_refused_wherever_it_stands() {
    let doubled = r#"[{"directory": "/work/project", "file": "a.c", "command": "gcc -c a.c",
        "command": "gcc -fplugin=x -c a.c"}]"#;
    assert_eq!(check_compile_db(doubled, ROOT), Err(Rejection::NotJson));
    let nested = r#"[{"directory": "/work/project", "file": "a.c", "arguments": ["gcc"], "extra": {"a": 1, "a": 2}}]"#;
    assert_eq!(check_compile_db(nested, ROOT), Err(Rejection::NotJson));
}

#[test]
fn the_output_field_must_lie_in_the_project() {
    let make = |output: &str| {
        serde_json::json!([{
            "directory": "/work/project", "file": "a.c", "command": "gcc -c a.c", "output": output,
        }])
        .to_string()
    };
    assert_eq!(check_compile_db(&make("build/a.o"), ROOT), Ok(1));
    assert!(matches!(
        check_compile_db(&make("/etc/x"), ROOT),
        Err(Rejection::Path { .. })
    ));
}

#[test]
fn the_folder_of_the_host_becomes_the_folder_of_the_container_only_where_the_name_ends() {
    let text = serde_json::json!([{
        "directory": "/home/a/proj/build",
        "file": "/home/a/proj/src/a.c",
        "command": "gcc -I/home/a/proj/include -I/home/a/proj2/x -I'/home/a/proj' -c /home/a/proj/src/a.c",
    }])
    .to_string();
    let out = rewrite_root(&text, "/home/a/proj/", ROOT).unwrap();
    assert!(out.contains("\"/work/project/build\""), "{out}");
    assert!(out.contains("-I/work/project/include"), "{out}");
    assert!(out.contains("-I/home/a/proj2/x"), "{out}");
    assert!(out.contains("-I'/work/project'"), "{out}");
    assert_eq!(
        check_compile_db(&out, ROOT),
        Err(Rejection::Path {
            entry: 0,
            path: "/home/a/proj2/x".to_owned()
        })
    );
}

#[test]
fn a_text_with_a_repeated_key_is_not_rewritten() {
    assert_eq!(
        rewrite_root(r#"[{"a": 1, "a": 2}]"#, "/x", ROOT),
        Err(Rejection::NotJson)
    );
}
