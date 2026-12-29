//! The files that imports name, on small invented project folders.

use std::fs;
use std::path::Path;

use crate::consts::{EXTENDS_DEPTH_DEFAULT, MODULE_CONFIG_MAX_BYTES};
use crate::modules::{ModulePaths, ModuleResolver};

fn rules() -> ModulePaths {
    ModulePaths {
        config: "tsconfig.json".to_owned(),
        extensions: ["ts", "tsx", "d.ts"].map(str::to_owned).to_vec(),
        index: "index".to_owned(),
        relative_first: false,
        search_folders: Vec::new(),
        dotted: false,
        bound_extensions: Vec::new(),
    }
}

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).expect("folders");
    }
    fs::write(&path, text).expect("file");
}

fn resolve(resolver: &ModuleResolver, root: &Path, from: &str, specifier: &str) -> Option<String> {
    resolver.resolve(&rules(), root, (from, specifier))
}

const ALIAS: &str =
    r##"{ "compilerOptions": { "paths": { "#/*": ["lib/*"], "tool": ["lib/tool.ts"] } } }"##;

#[test]
fn an_alias_without_a_star_names_one_file() {
    let folder = tempfile::tempdir().expect("folder");
    write(folder.path(), "tsconfig.json", ALIAS);
    write(folder.path(), "lib/tool.ts", "");
    write(folder.path(), "src/main.ts", "");
    let resolver = ModuleResolver::default();
    assert_eq!(
        resolve(&resolver, folder.path(), "src/main.ts", "tool").as_deref(),
        Some("lib/tool")
    );
}

#[test]
fn a_folder_stands_for_its_index_and_a_declaration_file_counts() {
    let folder = tempfile::tempdir().expect("folder");
    write(folder.path(), "src/ui/index.tsx", "");
    write(folder.path(), "src/types.d.ts", "");
    write(folder.path(), "src/main.ts", "");
    let resolver = ModuleResolver::default();
    let root = folder.path();
    assert_eq!(
        resolve(&resolver, root, "src/main.ts", "./ui").as_deref(),
        Some("src/ui/index")
    );
    assert_eq!(
        resolve(&resolver, root, "src/main.ts", "./types").as_deref(),
        Some("src/types.d")
    );
}

/// A project whose `tsconfig.json` reaches the aliases through `links` files that extend each other.
fn project_with_chain(links: usize) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("folder");
    let root = folder.path();
    write(root, "lib/x.ts", "");
    write(root, "src/main.ts", "");
    write(root, "c0.json", ALIAS);
    for step in 1..=links {
        let parent = format!("{{ \"extends\": \"./c{}\" }}", step - 1);
        write(root, &format!("c{step}.json"), &parent);
    }
    write(
        root,
        "tsconfig.json",
        &format!("{{ \"extends\": \"./c{links}\" }}"),
    );
    folder
}

#[test]
fn a_chain_of_extends_longer_than_the_limit_gives_no_aliases() {
    let folder = project_with_chain(EXTENDS_DEPTH_DEFAULT + 1);
    let resolver = ModuleResolver::default();
    assert_eq!(
        resolve(&resolver, folder.path(), "src/main.ts", "#/x"),
        None
    );
}

#[test]
fn a_longer_limit_follows_a_longer_chain_and_a_shorter_one_stops_sooner() {
    let folder = project_with_chain(EXTENDS_DEPTH_DEFAULT + 1);
    let longer = ModuleResolver::default().with_extends_depth(EXTENDS_DEPTH_DEFAULT + 2);
    assert!(resolve(&longer, folder.path(), "src/main.ts", "#/x").is_some());
    let short = project_with_chain(2);
    let shorter = ModuleResolver::default().with_extends_depth(1);
    assert_eq!(resolve(&shorter, short.path(), "src/main.ts", "#/x"), None);
}

#[test]
fn files_that_extend_each_other_in_a_circle_end_the_chain_at_any_depth() {
    let folder = tempfile::tempdir().expect("folder");
    let root = folder.path();
    write(root, "lib/x.ts", "");
    write(root, "src/main.ts", "");
    write(root, "a.json", "{ \"extends\": \"./b\" }");
    write(root, "b.json", "{ \"extends\": \"./a\" }");
    write(root, "tsconfig.json", "{ \"extends\": \"./a\" }");
    let resolver = ModuleResolver::default().with_extends_depth(usize::MAX);
    assert_eq!(resolve(&resolver, root, "src/main.ts", "#/x"), None);
}

#[test]
fn two_projects_and_a_changed_configuration_do_not_share_aliases() {
    let (first, second) = (
        tempfile::tempdir().expect("folder"),
        tempfile::tempdir().expect("folder"),
    );
    for root in [first.path(), second.path()] {
        write(root, "src/main.ts", "");
        write(root, "a/x.ts", "");
        write(root, "b/x.ts", "");
    }
    let alias = |target: &str| {
        format!("{{ \"compilerOptions\": {{ \"paths\": {{ \"@x\": [\"{target}\"] }} }} }}")
    };
    write(first.path(), "tsconfig.json", &alias("a/x.ts"));
    write(second.path(), "tsconfig.json", &alias("b/x.ts"));
    let resolver = ModuleResolver::default();
    let named = |root: &Path| resolve(&resolver, root, "src/main.ts", "@x");
    assert_eq!(named(first.path()).as_deref(), Some("a/x"));
    assert_eq!(named(second.path()).as_deref(), Some("b/x"));
    // Longer text, so the size differs even where the clock is coarse.
    write(
        first.path(),
        "tsconfig.json",
        &format!("{} ", alias("b/x.ts")),
    );
    assert_eq!(named(first.path()).as_deref(), Some("b/x"));
}

#[cfg(unix)]
#[test]
fn a_configuration_that_is_a_link_to_the_outside_is_not_read() {
    let (project, outside) = (
        tempfile::tempdir().expect("folder"),
        tempfile::tempdir().expect("folder"),
    );
    write(outside.path(), "config.json", ALIAS);
    write(project.path(), "lib/x.ts", "");
    write(project.path(), "src/main.ts", "");
    std::os::unix::fs::symlink(
        outside.path().join("config.json"),
        project.path().join("tsconfig.json"),
    )
    .expect("link");
    let resolver = ModuleResolver::default();
    assert_eq!(
        resolve(&resolver, project.path(), "src/main.ts", "#/x"),
        None
    );
}

#[cfg(unix)]
#[test]
fn an_extended_configuration_that_is_a_link_to_the_outside_is_not_read() {
    let (project, outside) = (
        tempfile::tempdir().expect("folder"),
        tempfile::tempdir().expect("folder"),
    );
    write(outside.path(), "base.json", ALIAS);
    write(project.path(), "lib/x.ts", "");
    write(project.path(), "src/main.ts", "");
    write(
        project.path(),
        "tsconfig.json",
        r#"{ "extends": "./base" }"#,
    );
    std::os::unix::fs::symlink(
        outside.path().join("base.json"),
        project.path().join("base.json"),
    )
    .expect("link");
    let resolver = ModuleResolver::default();
    assert_eq!(
        resolve(&resolver, project.path(), "src/main.ts", "#/x"),
        None
    );
}

#[test]
fn a_configuration_over_the_size_limit_is_not_read() {
    let folder = tempfile::tempdir().expect("folder");
    let root = folder.path();
    write(root, "lib/x.ts", "");
    write(root, "src/main.ts", "");
    let padding = " ".repeat(usize::try_from(MODULE_CONFIG_MAX_BYTES).expect("size"));
    write(root, "tsconfig.json", &format!("{ALIAS}{padding}"));
    let resolver = ModuleResolver::default();
    assert_eq!(resolve(&resolver, root, "src/main.ts", "#/x"), None);
    write(root, "tsconfig.json", ALIAS);
    assert_eq!(
        resolve(&resolver, root, "src/main.ts", "#/x").as_deref(),
        Some("lib/x")
    );
}

fn python_rules() -> ModulePaths {
    ModulePaths {
        config: String::new(),
        extensions: ["py", "pyi"].map(str::to_owned).to_vec(),
        index: "__init__".to_owned(),
        relative_first: false,
        search_folders: ["", "src"].map(str::to_owned).to_vec(),
        dotted: true,
        bound_extensions: Vec::new(),
    }
}

fn python(resolver: &ModuleResolver, root: &Path, from: &str, module: &str) -> Option<String> {
    resolver.resolve(&python_rules(), root, (from, module))
}

#[test]
fn a_dotted_module_names_a_file_or_the_init_file_of_a_package() {
    let folder = tempfile::tempdir().expect("folder");
    let root = folder.path();
    for file in [
        "src/app/core.py",
        "src/app/util/__init__.py",
        "src/app/util/text.py",
        "src/app/main.py",
    ] {
        write(root, file, "");
    }
    let resolver = ModuleResolver::default();
    assert_eq!(
        python(&resolver, root, "src/app/main.py", ".core").as_deref(),
        Some("src/app/core")
    );
    assert_eq!(
        python(&resolver, root, "src/app/main.py", ".util").as_deref(),
        Some("src/app/util/__init__")
    );
    assert_eq!(
        python(&resolver, root, "src/app/main.py", ".util.text").as_deref(),
        Some("src/app/util/text")
    );
    assert_eq!(
        python(&resolver, root, "src/app/util/text.py", "..core").as_deref(),
        Some("src/app/core")
    );
    assert_eq!(
        python(&resolver, root, "src/app/main.py", "app.core").as_deref(),
        Some("src/app/core")
    );
}

#[test]
fn a_dotted_module_that_is_a_library_or_only_dots_names_no_file() {
    let folder = tempfile::tempdir().expect("folder");
    let root = folder.path();
    write(root, "src/app/main.py", "");
    write(root, "src/app/__init__.py", "");
    let resolver = ModuleResolver::default();
    assert_eq!(python(&resolver, root, "src/app/main.py", "os.path"), None);
    assert_eq!(python(&resolver, root, "src/app/main.py", "."), None);
    assert_eq!(python(&resolver, root, "src/app/main.py", ".."), None);
    assert_eq!(
        python(&resolver, root, "src/app/main.py", "...far.away"),
        None
    );
}
