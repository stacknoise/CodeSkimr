//! The `language.toml` of a language pack.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::consts::{EMPTY_STOP_MARK, TIER_BASIC, TIER_FULL};
use crate::error::ParsingError;
use crate::indexer::IndexerManifest;
use crate::modules::ModulePaths;
use codeskimr_shared::MANIFEST_FILE;

/// How the names of a language are compared (ADR 0113).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NameCase {
    /// Names are kept as written: upper and lower case are different names (most languages).
    #[default]
    Keep,
    /// Names are folded to lower case, for languages that do not tell the cases apart (ABAP).
    Lower,
}

/// What the explorer shows as the namespace of the symbols of a language (ADR 0113).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NamespaceSource {
    /// The namespace of the code (most languages).
    #[default]
    Code,
    /// The folder of the file: the package of an abapGit repository (ABAP).
    Folder,
}

/// The `[patterns]` table of `language.toml` (ADR 0185).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternFacts {
    /// Whether the pack delivers the facts that the pattern rules ask for: inheritance,
    /// implementation and type-use edges. A project in a language without them is not judged;
    /// the answer names the language.
    #[serde(default)]
    pub judged: bool,
    /// Whether the language types its values by the shape of their members (Python `Protocol`,
    /// TypeScript interfaces): a class that has the methods of an interface implements it without
    /// naming it (ADR 0227).
    #[serde(default)]
    pub structural: bool,
}

/// How much a language pack delivers (blueprint 8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Symbols with members, doc comments and references.
    Full,
    /// Types and functions only.
    Basic,
}

impl Tier {
    /// The word for the tier in the language table and on the wire.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Full => TIER_FULL,
            Self::Basic => TIER_BASIC,
        }
    }
}

/// A visibility that follows from the spelling of a name, such as the leading underscore of Python.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameRule {
    /// The name starts with this text; without it any name fits.
    #[serde(default)]
    pub prefix: String,
    /// The name starts with a capital letter (Go: an exported name); without it the first letter
    /// does not matter.
    #[serde(default)]
    pub capitalised: bool,
    /// The name also ends with this text; without it the end does not matter.
    #[serde(default)]
    pub suffix: Option<String>,
    /// Visibility label of a matching name.
    pub visibility: String,
}

/// Query files that a pack takes over from other packs and shared folders (ADRs 0056, 0236).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueriesFrom {
    /// Folder name of the pack that owns the files, or a list of folder names; it must not take
    /// files from a pack itself. A name that starts with `_` is a shared folder: it holds query
    /// files and no `language.toml`.
    #[serde(deserialize_with = "one_or_many")]
    pub from: Vec<String>,
    /// The query files (`symbols.scm`, `references.scm`, `metrics.scm`) whose text of the other
    /// folders comes first, in the order of `from`; the file of this pack, if there is one,
    /// follows and adds patterns.
    pub files: Vec<String>,
}

/// One folder name or a list of them.
#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

fn one_or_many<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Vec<String>, D::Error> {
    Ok(match OneOrMany::deserialize(reader)? {
        OneOrMany::One(name) => vec![name],
        OneOrMany::Many(names) => names,
    })
}

/// How the packages of a workspace are found (ADR 0136): a package is a folder whose source folder
/// holds a root file and whose manifest names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceRules {
    /// File name of the manifest of a package, such as `Cargo.toml`.
    pub manifest: String,
    /// Name of the folder inside the package that holds its source files, such as `src`.
    pub source_folder: String,
    /// File names of the root of a package inside the source folder, most wanted first (`lib.rs`
    /// before `main.rs`): its module is what code of other packages imports from.
    pub root_files: Vec<String>,
    /// Path of the key in the manifest that holds the name of the package.
    pub name_key: Vec<String>,
    /// Tables of the manifest whose keys name the packages the package depends on.
    pub dependency_tables: Vec<String>,
    /// Text of a package name that code writes differently (`-`) ...
    pub name_from: String,
    /// ... and how it writes it (`_`).
    pub name_to: String,
    /// Whether the names inside the files of a package start with the name of the package instead
    /// of the folders above its source folder (ADR 0287).
    #[serde(default)]
    pub names_from_package: bool,
}

/// How the names inside the value of a markup attribute are read (ADR 0156): the value is one
/// token for the grammar, so the pack says where the names are in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueNames {
    /// Characters that may enclose the value and are dropped (`"` and `'`).
    pub quotes: Vec<char>,
    /// The forms a value can have; the first whose `open` the value starts with counts. A form
    /// with an empty `open` is a plain name and counts unless the value starts with one of its
    /// `except_prefix` texts.
    pub forms: Vec<ValueForm>,
    /// The text that separates a namespace prefix from a name (`:`): a segment `local:Total`
    /// gives the name `Total` (ADR 0156, step 2). Without it such a segment is no name.
    #[serde(default)]
    pub prefix: Option<String>,
    /// The attribute of the document that names the class the markup belongs to (`x:Class`). With
    /// it, the paths of the forms marked `bound` are read from that class (ADR 0284).
    #[serde(default)]
    pub class_attribute: Option<String>,
    /// Elements inside which a binding is not read from the class: its source is another one
    /// (`DataTemplate`). An element with the attribute `data_type_attribute` counts as one too.
    #[serde(default)]
    pub template_elements: Vec<String>,
    /// The attribute that gives an element a source of its own (`x:DataType`).
    #[serde(default)]
    pub data_type_attribute: Option<String>,
    /// The attribute that names an element (`x:Name`): the build makes it a field of the class of
    /// the page, and the pack reports a symbol for it (ADR 0294).
    #[serde(default)]
    pub name_attribute: Option<String>,
    /// The start of the attributes that bind a prefix to a namespace (`xmlns:`): `xmlns:local=
    /// "using:Demo.Views"` binds `local` (ADR 0306).
    #[serde(default)]
    pub namespace_attribute: Option<String>,
    /// The texts a namespace value may start with (`using:`, `clr-namespace:`); the namespace is
    /// what follows, up to a `;` (ADR 0306).
    #[serde(default)]
    pub namespace_schemes: Vec<String>,
}

/// One form of an attribute value that holds names (`{x:Bind Path.To.Name, Mode=OneWay}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueForm {
    /// The text the value starts with, after the quotes (`{x:Bind `); empty for a plain name.
    pub open: String,
    /// Texts a value must not start with to count, such as the opening of an expression the other
    /// forms read.
    #[serde(default)]
    pub except_prefix: Vec<String>,
    /// Characters that end the path of names (`,` and `}`).
    #[serde(default)]
    pub close: Vec<char>,
    /// The key that may name the path (`Path=`), dropped when the path starts with it.
    #[serde(default)]
    pub path_key: Option<String>,
    /// The text that separates the names of the path (`.`).
    pub separator: String,
    /// Reads every name of the path, also inside a call (`Format(Model.Total, 2)`) and behind a
    /// cast (`(local:Kind)Model.Title`), not only the names joined by the `separator`.
    #[serde(default)]
    pub scan: bool,
    /// A text that the last name may also carry: a markup extension `{local:Total}` is the class
    /// `TotalExtension`, so both names are read.
    #[serde(default)]
    pub suffix: Option<String>,
    /// The path is read from the class of the markup (`{x:Bind Model.Title}`): the first name is a
    /// member of the class, each later one a member of the type of the name before it.
    #[serde(default)]
    pub bound: bool,
}

/// A frame for a fragment of code that is no valid code on its own (`fragment_frames`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FragmentFrame {
    /// Text put in front of the fragment; it ends with a line break.
    pub before: String,
    /// Text put behind the fragment.
    pub after: String,
}

/// Which declarations are test code by what is written at them or in their name (ADR 0141).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestCodeRules {
    /// Node kinds that decorate a declaration: the siblings directly above it (Rust
    /// `attribute_item`) and its children and grandchildren (Java `marker_annotation`, C#
    /// `attribute_list`); the body of the declaration is not searched.
    #[serde(default)]
    pub decoration_kinds: Vec<String>,
    /// Words that make a decoration mark test code, as whole words of its text (`test` in
    /// `#[tokio::test]` and `#[cfg(all(test, unix))]`). Text in double quotes is not read.
    #[serde(default)]
    pub words: Vec<String>,
    /// Words that take the mark back (`not` in `#[cfg(not(test))]`).
    #[serde(default)]
    pub except_words: Vec<String>,
    /// Prefixes of the names of functions and methods that are tests (`test_`).
    #[serde(default)]
    pub callable_prefixes: Vec<String>,
    /// Whole names of functions and methods that are tests (the macros of `GoogleTest`, `TEST_F`),
    /// compared as written. Unlike a prefix, `TEST_F` does not match `TEST_FLAG`.
    #[serde(default)]
    pub callable_names: Vec<String>,
    /// Prefixes of the names of classes that are tests (`Test`).
    #[serde(default)]
    pub type_prefixes: Vec<String>,
    /// Suffixes of the names of classes that are tests (`Test` in `Minitest` and `PHPUnit`, where
    /// `OrderTest` holds the tests and their helpers). Compared as written, so `Test` does not
    /// match `Contest`.
    #[serde(default)]
    pub type_suffixes: Vec<String>,
    /// Whether words, prefixes and suffixes are compared without regard to case.
    #[serde(default)]
    pub ignore_case: bool,
    /// Whether only the words outside parentheses count: the name of an annotation, not its
    /// arguments (`@Test(timeout = 1)` is a test, `@Import(Test.class)` is not).
    #[serde(default)]
    pub ignore_arguments: bool,
}

/// Which functions and methods the runtime or a framework calls by their name (ADR 0151): nothing in
/// the code uses them, so "no usage found" says nothing about them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryPointRules {
    /// A name that starts and ends with this is called by the runtime (`__` for `__post_init__`
    /// and `__str__`); empty for none.
    #[serde(default)]
    pub fence: String,
    /// Whole names of entry points of a framework (`async_setup_entry` of Home Assistant).
    #[serde(default)]
    pub names: Vec<String>,
    /// Beginnings of names of entry points of a framework (`async_step_` of Home Assistant).
    #[serde(default)]
    pub prefixes: Vec<String>,
    /// Whether only methods count (default `false`): a framework hook such as `render` is called
    /// on a member of a class, and a free function of the same name is not one (ADR 0226).
    #[serde(default)]
    pub members_only: bool,
    /// Whether the `prefixes` count only in test files of the pack (default `false`): the test
    /// tool of Go calls `TestX` only in `*_test.go`, and `Testimonial` of production code is no
    /// entry point. Whole `names` count everywhere.
    #[serde(default)]
    pub test_files_only: bool,
    /// Modifier keywords that make a method or property an entry point (`override` in
    /// TypeScript): a member that says it replaces one of a base type is called through that
    /// member, also when the base type stands outside the project (ADR 0226).
    #[serde(default)]
    pub modifiers: Vec<String>,
}

/// How a pack reads the parameter list of a callable for the number of arguments a call can pass
/// (ADR 0191). Each entry is a text that the parameter, as written in the signature, starts with
/// (`variadic`, `receiver`) or contains (`defaults`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgumentRules {
    /// A parameter that takes any number of arguments (`params `, `vararg `, `...`).
    #[serde(default)]
    pub variadic: Vec<String>,
    /// A parameter that has a default value (` = `): a call may leave it out.
    #[serde(default)]
    pub defaults: Vec<String>,
    /// A parameter that stands for the receiver of an extension method (`this `): the call writes
    /// it in front of the dot, so it is not counted.
    #[serde(default)]
    pub receiver: Vec<String>,
}

/// How a pack writes the type parameters of a declaration and the type arguments of a name
/// (`[generics]`, ADR 0274): the node kinds that hold them. A language in which types of one name
/// differ in their number of type parameters (C#: `Result` and `Result<T>`) lists them; without the
/// section a pack counts nothing and no type is ruled out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenericRules {
    /// The node of a declaration that lists its type parameters (`type_parameter_list`).
    pub declaration_list: String,
    /// The node of one type parameter inside that list (`type_parameter`).
    pub declaration_item: String,
    /// The node of a name written with type arguments (`generic_name`).
    pub use_node: String,
    /// The node inside it that lists the type arguments (`type_argument_list`).
    pub use_list: String,
    /// The token that separates two type arguments (`,`). The arguments are counted by it, so that
    /// an unbound name (`typeof(Pair<,>)`), which lists none, still has two.
    pub use_separator: String,
}

/// How a pack writes the default value of a parameter in a signature (`[signature]`, ADR 0262).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureTable {
    /// Whether the colon of a keyword parameter starts a value (default: only before a number).
    #[serde(default)]
    pub colon: ColonRule,
    /// Marks that end the signature before the start marks are read (`:=` of Go).
    #[serde(default)]
    pub stop_marks: Vec<String>,
}

/// What follows the colon of a keyword parameter for it to start a default value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColonRule {
    /// Only a number (`b: 4711`).
    #[default]
    Number,
    /// Any value (`b: FOO`); a bare `b:` stays.
    Value,
}

/// The source preparations of a pack (`blank = { ... }` in `language.toml`): each one replaces a
/// part the grammar cannot read by spaces of the same width.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blanking {
    /// The question mark of a null-conditional assignment (`a?.B = x`, C# 14, ADR 0094).
    #[serde(default)]
    pub null_conditional_assignment: bool,
    /// The annotation name of a function type, `@Name () -> T` (Kotlin, ADR 0137).
    #[serde(default)]
    pub function_type_annotation: bool,
    /// What the grammar of C and C++ cannot read (ADR 0174).
    #[serde(default)]
    pub c_family: Vec<CFamilyStep>,
}

/// One preparation of C and C++ source for the grammar (ADR 0174).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CFamilyStep {
    /// The export macro in the head of a type, `class API_MACRO Name`.
    ExportMacro,
    /// The export macro in front of a function, `GTEST_API_ std::string Name()` in the first column.
    FunctionExportMacro,
    /// A line that holds only a macro call without a semicolon.
    MacroLine,
    /// The lines of `#if`, `#else`, `#endif` and their relatives.
    ConditionalDirectives,
    /// The annotation macro between a parameter list and the body of a function.
    AnnotationMacro,
}

/// Visibility rules of a language.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisibilityRules {
    /// Kind labels of symbols that have no visibility at all, such as namespaces.
    #[serde(default)]
    pub unrated_kinds: Vec<String>,
    /// Visibility label of a declaration without a visibility keyword.
    pub default: Option<String>,
    /// Visibility label of a declaration without a keyword, by the kind label of its parent.
    #[serde(default)]
    pub parent_defaults: HashMap<String, String>,
    /// Visibility label of a declaration without a keyword, by its own kind label. It wins over
    /// the default of the parent kind.
    #[serde(default)]
    pub kind_defaults: HashMap<String, String>,
    /// Keyword text to visibility label.
    #[serde(default)]
    pub keywords: HashMap<String, String>,
    /// Rules by the spelling of the name; the first matching rule counts. They apply when no
    /// keyword does.
    #[serde(default)]
    pub name_rules: Vec<NameRule>,
    /// Blocks in which a marker sets the visibility of the declarations behind it, such as the
    /// access specifiers of a C++ class (ADR 0174).
    pub sections: Option<VisibilitySections>,
}

/// Where a marker sets the visibility of the declarations that follow it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisibilitySections {
    /// Node kind of the block that holds the declarations (`field_declaration_list`).
    pub container: String,
    /// Node kind of the marker (`access_specifier`); its text is a keyword of the pack.
    pub marker: String,
}

/// Tags that enclose the summary inside a documentation comment, such as `<summary>` in C#.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocSummary {
    /// Opening tag.
    pub open: String,
    /// Closing tag.
    pub close: String,
}

/// Delimiters of a block documentation comment such as `JSDoc` (`/** ... */`, ADR 0021).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocBlock {
    /// Text that opens the comment, such as `/**`.
    pub open: String,
    /// Text that closes the comment, such as `*/`.
    pub close: String,
    /// Marker that may start every line inside the comment, such as `*`.
    pub line_prefix: String,
    /// A line that starts with this text, such as `@`, ends the description.
    pub stop_at: Option<String>,
}

/// Parsed `language.toml`. Unknown keys are rejected so typos do not pass silently.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    /// Id of the language, equal to the folder name.
    pub id: String,
    /// Language family: packs of one family may use each other's symbols (TypeScript, TSX and
    /// JavaScript call each other), packs of different families do not (a Rust struct is never
    /// the target of a JSX tag). Without it the pack is a family of its own.
    #[serde(default)]
    pub family: Option<String>,
    /// Families of single file extensions that differ from `family`: a file with such an extension
    /// is of that family (ADR 0301). `{ mjs = "node" }` makes the files of Node alone a family of
    /// their own, which no TypeScript file is in.
    #[serde(default)]
    pub extension_families: std::collections::BTreeMap<String, String>,
    /// Name of the built-in grammar.
    pub grammar: String,
    /// Tier of the pack.
    pub tier: Tier,
    /// File extensions without the dot.
    pub extensions: Vec<String>,
    /// Extensions another pack owns, which this pack takes when the project holds files of this
    /// pack and none of the other (`h` in C++ projects, ADR 0174).
    #[serde(default)]
    pub shared_extensions: Vec<String>,
    /// Separator inside qualified names.
    pub separator: String,
    /// Whether the path of the file is the first part of every qualified name inside it. True
    /// for languages whose module path is the file path (Rust, Python, `TypeScript`); false for
    /// languages with their own namespaces (ADR 0036).
    #[serde(default = "file_in_names_default")]
    pub file_in_names: bool,
    /// Folder names that the path of the file leaves out of the names (`src` of Rust, ADR 0052).
    /// Only read where `file_in_names` is true.
    #[serde(default)]
    pub skip_path_segments: Vec<String>,
    /// File names, without extension, that stand for their folder (`lib`, `main` and `mod` of
    /// Rust, ADR 0052): the names inside such a file start with the path of the folder.
    #[serde(default)]
    pub root_files: Vec<String>,
    /// Where the explorer takes the namespace of a symbol from: `folder` is the folder of its
    /// file, so the tree reads package, type, member (the packages of an abapGit repository,
    /// ADR 0113).
    #[serde(default)]
    pub namespace: NamespaceSource,
    /// How names are compared: `lower` folds every name of a declaration and of a reference to
    /// lower case, so `PERFORM Do_It` finds `FORM do_it` (ABAP, ADR 0113).
    #[serde(default)]
    pub name_case: NameCase,
    /// Whether a name without receiver inside a function can mean a member of the enclosing type
    /// (Java, C#: `count` is `this.count`). False for languages where a member always needs its
    /// receiver (Python: `self.count`), so the name there is a local or an outer name (ADR 0053).
    #[serde(default = "bare_names_default")]
    pub bare_names_reach_members: bool,
    /// What the pack gives the design pattern rules (ADR 0185).
    #[serde(default)]
    pub patterns: PatternFacts,
    /// Whether the names of the top-level declarations are visible from every file of the project
    /// (ABAP: the repository is one flat namespace of classes, interfaces and programs, ADR 0178).
    /// A name that only one such declaration bears is then `certain` without an import.
    #[serde(default)]
    pub global_names: bool,
    /// How a member of a receiver of unknown type is looked for (`member_lookup`, ADR 0309).
    #[serde(default)]
    pub member_lookup: MemberLookup,
    /// The mark that the code puts before a declared name (ABAP: `!` in `!io_row`). A pack that
    /// sets it also writes names in brackets (`VALUE(result)`) and in strings (`CALL FUNCTION
    /// 'NAME'`): the adapter takes the marks off before names meet (ADR 0178). Other languages
    /// read names as they stand.
    #[serde(default)]
    pub name_escape: Option<char>,
    /// The name of the member that a creation expression calls although the code does not write
    /// it (ABAP `constructor`): an occurrence marked `@implied` is a call of it (ADR 0206).
    #[serde(default)]
    pub implied_name: Option<String>,
    /// Wrapper types that give access to the members of what they hold (Rust `Box`, `Arc`, `Rc`
    /// through `Deref`): in a declared type the wrapper is looked through, and a reference mark,
    /// a lifetime and `mut` in front of it are dropped (ADR 0283, addendum ADR 0304).
    #[serde(default)]
    pub transparent_types: Vec<String>,
    /// The suffix that an attribute may leave out in the code (C# `Attribute`: `[Marker]` names
    /// `MarkerAttribute` or `Marker`): an occurrence marked `@attribute` is then two occurrences
    /// (ADR 0302).
    #[serde(default)]
    pub attribute_suffix: Option<String>,
    /// Joins the name of a group and the name of a member (`c_style-width`): declarations written
    /// between a `@group.open` and a `@group.close` get the names of the open groups in front of
    /// their own, and a name in the code followed by this separator and another name is read as
    /// one qualified name (ABAP structures, ADR 0129).
    #[serde(default)]
    pub group_separator: Option<String>,
    /// Kind labels of symbols whose bare name, written anywhere else in the same file, is a read
    /// (`@file_bound` occurrences, ADR 0129).
    #[serde(default)]
    pub file_bound_kinds: Vec<String>,
    /// Kind labels of symbols that one name gives once per file, at its first place: the later
    /// declarations of the name are the same symbol (the class of a CSS module, ADR 0313).
    #[serde(default)]
    pub unique_kinds: Vec<String>,
    /// Node kinds that hold no symbols: a declaration inside one of them is left out. `kind=text`
    /// limits the rule to nodes that have a named child with that text (`:global(.name)` in a CSS
    /// module, ADR 0313).
    #[serde(default)]
    pub symbols_not_inside: Vec<String>,
    /// What is blanked out of the source before parsing, for a grammar that cannot read it.
    #[serde(default)]
    pub blank: Blanking,
    /// Frames the highlighter tries for a short piece of code, such as the signature of an
    /// interface method, that the grammar cannot read alone: the first frame that parses without
    /// a syntax error is used for the colours and then cut away again. Without frames a piece is
    /// coloured as it is.
    #[serde(default)]
    pub fragment_frames: Vec<FragmentFrame>,
    /// Syntax node kinds that are comments.
    pub comment_nodes: Vec<String>,
    /// Syntax node kinds that are blocks without a token at their start and end (the indentation
    /// of Python). The content hash of a symbol takes their start and end into account (ADR 0068).
    #[serde(default)]
    pub block_nodes: Vec<String>,
    /// Project manifest files such as `Cargo.toml`; used by later stages, not by parsing.
    #[serde(default)]
    pub manifest_files: Vec<String>,
    /// Glob patterns of test files; used by later stages, not by parsing.
    #[serde(default)]
    pub test_patterns: Vec<String>,
    /// Prefixes removed from documentation comment lines.
    #[serde(default)]
    pub doc_prefixes: Vec<String>,
    /// Documentation is the run of comments directly before the declaration; the listed node kinds
    /// (attributes) may stand between. Without it the query captures the comments with `@doc`.
    /// A query with a quantified comment in front of a declaration is slow, this is not.
    #[serde(default)]
    pub doc_before_declaration: Option<Vec<String>>,
    /// Node kinds that wrap a single declaration (`type_declaration` of Go): the comments before
    /// the wrapper document its only declaration, unless the declaration has comments of its own.
    #[serde(default)]
    pub doc_wrappers: Vec<String>,
    /// Documentation text between these tags is the doc of the symbol; without them the whole
    /// comment is.
    #[serde(default)]
    pub doc_summary: Option<DocSummary>,
    /// Block documentation comments (`JSDoc`); with it and without `doc_prefixes` only block
    /// comments are documentation.
    #[serde(default)]
    pub doc_block: Option<DocBlock>,
    /// File name suffix to symbol kind label: a file whose name ends with the suffix holds a symbol of
    /// that kind named after the file without the suffix, such as an ABAP program or include that
    /// other files call by the name of the file (ADR 0206).
    #[serde(default)]
    pub file_symbols: HashMap<String, String>,
    /// Modifier keyword to symbol kind label; a declaration with the keyword gets that kind.
    #[serde(default)]
    pub modifier_kinds: HashMap<String, String>,
    /// Kind label of the parent to (kind label of a declaration to kind label it gets there), such
    /// as a `function` inside a `class` being a `method`.
    #[serde(default)]
    pub kinds_by_parent: HashMap<String, HashMap<String, String>>,
    /// Modifier keywords that make a declaration static.
    #[serde(default)]
    pub static_keywords: Vec<String>,
    /// Node kinds of the list of type parameters of a declaration (`type_parameters` in Java); a
    /// result type named like one of them is no type of the project (ADR 0308).
    #[serde(default)]
    pub type_parameter_lists: Vec<String>,
    /// Syntax node kinds that make a child a body when the grammar has no `body` field; a callable
    /// with such a child is measured.
    #[serde(default)]
    pub body_nodes: Vec<String>,
    /// Syntax node kinds that are identifiers; fingerprints treat them all alike.
    #[serde(default)]
    pub identifier_nodes: Vec<String>,
    /// Syntax node kinds that are literals, taken as one token each; fingerprints ignore values.
    #[serde(default)]
    pub literal_nodes: Vec<String>,
    /// Visibility rules.
    #[serde(default)]
    pub visibility: VisibilityRules,
    /// The indexer that gives level 2 references (ADR 0033); without it the language stays on
    /// level 1.
    #[serde(default)]
    pub indexer: Option<IndexerManifest>,
    /// Query files taken over from another pack (ADR 0056); without it every file is the pack's own.
    #[serde(default)]
    pub queries: Option<QueriesFrom>,
    /// How the packages of a workspace are found (ADR 0136); without it the language has no
    /// notion of packages that other code names.
    #[serde(default)]
    pub workspace: Option<WorkspaceRules>,
    /// Which declarations are test code although their file is none (ADR 0141); without it the
    /// language has no such convention.
    #[serde(default)]
    pub test_code: Option<TestCodeRules>,
    /// Where the names are inside the value of an attribute, for markup packs (ADR 0156).
    #[serde(default)]
    pub value_names: Option<ValueNames>,
    /// How the module of an import names a file (ADR 0146); without it imports are read by the
    /// names they import only.
    #[serde(default)]
    pub module_paths: Option<ModulePaths>,
    /// Which functions and methods the runtime or a framework calls by name (ADR 0151); without it
    /// the language has none.
    #[serde(default)]
    pub entry_points: Option<EntryPointRules>,
    /// How the parameters of a callable give the number of arguments of a call (ADR 0191); without
    /// it a pack counts nothing and no overload is ruled out.
    #[serde(default)]
    pub arguments: Option<ArgumentRules>,
    /// Which nodes hold type parameters and type arguments (ADR 0274); without it a pack counts
    /// nothing and no type is ruled out for its number of type parameters.
    #[serde(default)]
    pub generics: Option<GenericRules>,
    /// How a default value is written in a signature (ADR 0262); without it the defaults hold.
    #[serde(default)]
    pub signature: Option<SignatureTable>,
}

impl PackManifest {
    /// Reads and parses the `language.toml` in `dir`.
    ///
    /// # Errors
    /// [`ParsingError::PackInvalid`] if the file is missing or malformed.
    pub fn read(dir: &Path) -> Result<Self, ParsingError> {
        let folder = dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let invalid = |reason: String| ParsingError::invalid(folder.clone(), reason);
        let text =
            fs::read_to_string(dir.join(MANIFEST_FILE)).map_err(|e| invalid(e.to_string()))?;
        let manifest: Self = toml::from_str(&text).map_err(|e| invalid(e.to_string()))?;
        if manifest
            .signature
            .as_ref()
            .is_some_and(|table| table.stop_marks.iter().any(String::is_empty))
        {
            return Err(invalid(EMPTY_STOP_MARK.to_owned()));
        }
        Ok(manifest)
    }
}

/// The default of `bare_names_reach_members`: most languages see the members by their bare name.
const fn bare_names_default() -> bool {
    true
}

/// The default of `file_in_names`: the file is part of the names.
const fn file_in_names_default() -> bool {
    true
}

/// How the candidates of a member of a receiver of unknown type are chosen (ADR 0309).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemberLookup {
    /// Every symbol of the name is a candidate.
    #[default]
    Name,
    /// The symbols that the file declares or reaches through an import are the candidates, if
    /// there are any; otherwise every symbol of the name is.
    Reach,
}
