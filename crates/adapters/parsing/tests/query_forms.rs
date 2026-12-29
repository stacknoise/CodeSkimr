//! The query files of the language packs hold no form twice. A form that stands twice does its work
//! twice in every scan (the captures of the second one are dropped as already seen), which showed
//! as a tenth of the time of the analysis of Rust files.

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// The top-level forms of a query file, comments left out and white space made equal.
    fn forms_of(source: &str) -> Vec<String> {
        let mut forms = Vec::new();
        let mut current = String::new();
        let mut depth = 0_i32;
        for line in source.lines() {
            if depth == 0 && (line.trim().is_empty() || line.starts_with(';')) {
                continue;
            }
            let code = code_of(line);
            for character in code.chars() {
                match character {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth -= 1,
                    _ => {}
                }
            }
            current.push(' ');
            current.push_str(&code.split_whitespace().collect::<Vec<_>>().join(" "));
            if depth == 0 {
                forms.push(std::mem::take(&mut current).trim().to_owned());
            }
        }
        forms
    }

    /// The line without its comment and without the text of its strings, so that a bracket or a
    /// semicolon inside a string counts for nothing in the depth; the strings stay in the form.
    fn code_of(line: &str) -> String {
        let mut code = String::new();
        let mut in_string = false;
        let mut escaped = false;
        for character in line.chars() {
            if in_string {
                code.push(if matches!(character, '(' | ')' | '[' | ']' | ';') {
                    '_'
                } else {
                    character
                });
                if escaped {
                    escaped = false;
                } else if character == '\\' {
                    escaped = true;
                } else if character == '"' {
                    in_string = false;
                }
            } else if character == ';' {
                break;
            } else {
                in_string = character == '"';
                code.push(character);
            }
        }
        code
    }

    fn query_files(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_none_or(|name| name != "tests") {
                    query_files(&path, found);
                }
            } else if path.extension().is_some_and(|extension| extension == "scm") {
                found.push(path);
            }
        }
    }

    #[test]
    fn no_query_file_of_a_pack_holds_a_form_twice() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let mut files = Vec::new();
        query_files(&root, &mut files);
        assert!(files.len() > 10, "only {} query files found", files.len());
        let mut doubled = Vec::new();
        for file in files {
            let mut seen = HashSet::new();
            for form in forms_of(&fs::read_to_string(&file).unwrap()) {
                if !seen.insert(form.clone()) {
                    let short: String = form.chars().take(80).collect();
                    doubled.push(format!("{}: {short}", file.display()));
                }
            }
        }
        assert!(
            doubled.is_empty(),
            "forms that stand twice:\n{}",
            doubled.join("\n")
        );
    }

    #[test]
    fn a_form_that_stands_twice_is_found() {
        let forms = forms_of("(a (b) @x)\n; note (\n(c \"(\" @y)\n(a (b) @x)\n");
        assert_eq!(forms.len(), 3);
        assert_eq!(forms[0], forms[2]);
    }
}
