//! Fixed values of this crate: file names of a language pack, capture vocabulary, encodings.

use codeskimr_domain::SymbolKind;

/// Tree-sitter query that maps declarations onto symbol kinds.
pub const SYMBOLS_QUERY_FILE: &str = "symbols.scm";
/// Tree-sitter query for identifiers, calls and imports; optional.
pub const REFERENCES_QUERY_FILE: &str = "references.scm";

/// Tree-sitter query with the counts of the metrics (ADR 0015); optional.
pub const METRICS_QUERY_FILE: &str = "metrics.scm";
/// The query files a pack may take over from another pack (ADR 0056).
pub const SHAREABLE_QUERY_FILES: [&str; 3] = [
    SYMBOLS_QUERY_FILE,
    REFERENCES_QUERY_FILE,
    METRICS_QUERY_FILE,
];
/// Separator between the text of two query files that are joined (ADR 0056).
pub const QUERY_JOIN: &str = "\n";
/// Reason: `queries.from` is no folder name of a pack.
pub const QUERIES_FROM_INVALID: &str = "queries.from is not the folder name of a pack: ";
/// Reason: `queries.from` names the pack itself.
pub const QUERIES_FROM_SELF: &str = "queries.from names the pack itself: ";
/// Reason: `queries.from` names a shared folder that does not exist.
pub const QUERIES_FROM_MISSING: &str = "queries.from names a shared folder that is not there: ";
/// A folder name that starts with this is a shared folder of query files, not a pack (ADR 0236).
pub const SHARED_FOLDER_PREFIX: &str = "_";
/// Reason: `queries.files` names a file that cannot be taken over.
pub const QUERIES_FILE_UNKNOWN: &str = "queries.files names no query file that can be shared: ";
/// Reason: the pack named in `queries.from` takes files from a pack itself.
pub const QUERIES_FROM_CHAINED: &str = "queries.from names a pack that takes files itself: ";
/// Capture of a comment node in `metrics.scm`; line kinds come from `comment_nodes` of the pack.
pub const COMMENT_CAPTURE: &str = "comment";
/// Capture of a decision point in `metrics.scm`.
pub const DECISION_CAPTURE: &str = "decision";
/// Capture of an operator token in `metrics.scm`.
pub const OPERATOR_CAPTURE: &str = "operator";
/// Capture of an operand (identifier or literal) in `metrics.scm`.
pub const OPERAND_CAPTURE: &str = "operand";
/// Capture of a structure that adds to the cognitive complexity and more the deeper it is nested
/// (ADR 0048).
pub const COGNITIVE_CAPTURE: &str = "cognitive";
/// Capture of a structure that adds one to the cognitive complexity whatever its nesting (`else`).
pub const COGNITIVE_FLAT_CAPTURE: &str = "cognitive_flat";
/// Capture of the operator token of a boolean operation; the first of a run of the same operator
/// adds one to the cognitive complexity.
pub const COGNITIVE_SEQUENCE_CAPTURE: &str = "cognitive_sequence";
/// Capture of a structure that continues the chain of the one around it (`else if`): it neither
/// counts nor nests on its own.
pub const CONTINUATION_CAPTURE: &str = "continuation";
/// Capture of a node that nests what is inside it, for the cognitive complexity.
pub const NESTING_CAPTURE: &str = "nesting";
/// Capture of one parameter of a callable declaration, without a receiver.
pub const PARAMETER_CAPTURE: &str = "parameter";
/// Capture name of a literal that the rule of no literals reports (ADR 0058).
pub const LITERAL_CAPTURE: &str = "literal";
/// Capture name of a node whose literal is an exception of the rule (a docstring, a type string).
pub const LITERAL_EXEMPT_CAPTURE: &str = "literal_exempt";
/// Capture of the name of the function or method that a call names (the last part of a qualified
/// call); it pairs with `@literal_first_arg` in one pattern (ADR 0149).
pub const LITERAL_CALLEE_CAPTURE: &str = "literal_callee";
/// Capture of the first positional string argument of a call; the literal is no literal when the
/// project lists the callee as describing (ADR 0149).
pub const LITERAL_FIRST_ARG_CAPTURE: &str = "literal_first_arg";
/// Capture of one statement of a constructor body (ADR 0135).
pub const STEP_CAPTURE: &str = "step";
/// Capture of a statement of a constructor body that only stores a parameter in a field, calls the
/// parent constructor or documents (ADR 0135); it is captured together with `@step`.
pub const STEP_PLAIN_CAPTURE: &str = "step_plain";
/// Field name that holds the body of a callable declaration in the grammar; a callable without it
/// (abstract, interface member, extern) is not measured.
pub const BODY_FIELD: &str = "body";

/// Field that holds the value of a declaration (`const f = () => {}`).
pub const VALUE_FIELD: &str = "value";

/// The brackets around the name of a value parameter (`VALUE(result)`) and of an inline
/// declaration (`DATA(lo)`), which the grammar reads as one token.
pub const OPEN_BRACKET: char = '(';

/// Part of the node kind of a name (`identifier`, `type_identifier`).
pub const IDENTIFIER_KIND_PART: &str = "identifier";
/// Part of the node kind of a string literal in the grammars (`string`, `backtick_string`).
pub const STRING_KIND_PART: &str = "string";

/// The marks that enclose a string literal: a name written in one (`CALL FUNCTION 'NAME'`) is the
/// text between them.
pub const QUOTE_MARKS: [char; 3] = ['\'', '"', '`'];

/// Part of the node kind of a field access (`field_expression`): a field number such as `.0` is no
/// magic number (ADR 0246).
pub const FIELD_KIND_PART: &str = "field";
/// The numbers that the language packs take out of `CHK-101` by default (ADR 0246); a project
/// can leave them out of its list.
pub const PACK_DEFAULT_NUMBERS: [&str; 2] = ["0", "1"];
/// The minus sign of a negative number (ADR 0246).
pub const NEGATIVE_MARK: char = '-';
/// The minus sign as a byte of the source.
pub const NEGATIVE_BYTE: u8 = b'-';
/// The separator inside a number (`100_000`) that the lists of allowed numbers leave out.
pub const NUMBER_SEPARATOR: char = '_';
/// The point of a decimal number.
pub const DECIMAL_POINT: char = '.';
/// How many quotes a triple-quoted string has besides the pair that every string has.
pub const EXTRA_QUOTES: usize = 2;

/// See [`OPEN_BRACKET`].
pub const CLOSE_BRACKET: char = ')';

/// Part of the node kind of every comment in the grammars (`comment`, `line_comment`, ...).
pub const COMMENT_KIND: &str = "comment";

/// Joins the words of a signature header.
pub const HEADER_SEPARATOR: &str = " ";

/// Prefix of a capture that marks a whole declaration; the rest is the symbol kind label.
pub const SYMBOL_CAPTURE_PREFIX: &str = "symbol.";
/// Start of the name of a capture that only a predicate uses and the adapter ignores (ADR 0113).
pub const HELPER_CAPTURE_PREFIX: &str = "_";
/// Prefix of a capture that marks an occurrence; the rest is the reference kind label.
pub const REFERENCE_CAPTURE_PREFIX: &str = "reference.";
/// Capture of the simple name of a declaration or of the target of a reference.
pub const NAME_CAPTURE: &str = "name";
/// Capture of the keyword that sets the visibility.
pub const VISIBILITY_CAPTURE: &str = "visibility";
/// Capture of any modifier keyword (`public`, `static`, `async` …); may occur several times.
pub const MODIFIER_CAPTURE: &str = "modifier";
/// Capture whose presence marks a static declaration.
pub const STATIC_CAPTURE: &str = "static";
/// Capture of a documentation comment; may occur several times.
pub const DOC_CAPTURE: &str = "doc";
/// Capture of the signature text.
pub const SIGNATURE_CAPTURE: &str = "signature";
/// Marks written in front of the name of a returned type: a pointer or a reference (ADR 0231).
pub const RESULT_MARKS: [char; 2] = ['*', '&'];
/// The one character besides letters and digits that a plain type name may hold (ADR 0231).
pub const IDENTIFIER_JOINER: char = '_';
/// Ends the namespace in a markup namespace value (`clr-namespace:Demo.Views;assembly=Demo`).
pub const NAMESPACE_END: char = ';';
/// Opens the type arguments of a type name.
pub const TYPE_ARGUMENTS_OPEN: char = '<';
/// Closes the type arguments of a type name.
pub const TYPE_ARGUMENTS_CLOSE: char = '>';
/// Starts a lifetime in a reference type.
pub const LIFETIME_MARK: char = '\'';
/// The keyword of a mutable reference type.
pub const MUT_WORD: &str = "mut";
/// Capture of the node that names the type a callable returns (ADR 0231).
pub const RETURN_TYPE_CAPTURE: &str = "return_type";
/// Capture of the node whose end closes the scope of a declaration that does not enclose its
/// members itself, such as a file-scoped namespace.
pub const SCOPE_END_CAPTURE: &str = "scope_end";
/// Capture of a block that is no symbol but belongs to the type its `@name` capture names, such as
/// a Rust `impl` block (ADR 0039).
pub const CONTAINER_CAPTURE: &str = "container";
/// Capture of the simple name of the type a declaration belongs to although it is written outside
/// the type (a Go method, a C++ method defined out of its class), see ADR 0042.
pub const OWNER_CAPTURE: &str = "owner";
/// Marker of a declaration that is written inside a symbol but belongs to the parent of that symbol,
/// such as a TypeScript parameter property of a constructor (ADR 0083).
pub const LIFT_CAPTURE: &str = "lift";
/// Marker of a declaration that opens a group: the declarations after it, up to the closing one,
/// are named after it (ABAP `BEGIN OF structure`, ADR 0129).
pub const GROUP_OPEN_CAPTURE: &str = "group.open";
/// Marker of the declaration that closes the group the last open one started; it is no symbol.
pub const GROUP_CLOSE_CAPTURE: &str = "group.close";
/// Marker of an occurrence that counts only where the name is declared in the same file (ADR 0129).
pub const FILE_BOUND_CAPTURE: &str = "file_bound";
/// Marker of an occurrence whose name is not written in the code: the call of the member that the
/// key `implied_name` of the pack names (ADR 0206).
pub const IMPLIED_CAPTURE: &str = "implied";
/// Marker of the name of an attribute written without its suffix: the occurrence means the name and
/// the name with the key `attribute_suffix` of the pack (`[Marker]` is `Marker` and
/// `MarkerAttribute`, ADR 0302).
pub const ATTRIBUTE_CAPTURE: &str = "attribute";
/// Marker of an import whose name stands for the whole module that the import names, so a name
/// written behind it is a member of that module (`styles` in `styles.card`, ADR 0313).
pub const BINDING_CAPTURE: &str = "binding";
/// Marker of an occurrence that is a member of a module: of the `@module` it carries, or of the
/// module that the name in front of it is bound to by a `@binding` import (ADR 0313).
pub const OF_MODULE_CAPTURE: &str = "of_module";
/// Marker of a value that holds a dotted name of which only the last segment is a use: the class
/// of a markup page (`x:Class`), whose earlier segments are the namespace (ADR 0284).
pub const LAST_NAME_CAPTURE: &str = "last_name";
/// Marker of a name that is no occurrence although another pattern reports it, as the name of a
/// macro (`name!(..)`) among the tokens of a macro call; the query cannot exclude it itself.
pub const NOT_REFERENCE_CAPTURE: &str = "not_reference";
/// Capture of a receiver that is a name: a variable, a field or a type.
pub const RECEIVER_CAPTURE: &str = "receiver";
/// Capture of the type name of a receiver that is a creation expression.
pub const RECEIVER_TYPE_CAPTURE: &str = "receiver.type";
/// Capture of a receiver that is the enclosing object itself.
pub const RECEIVER_OWN_CAPTURE: &str = "receiver.own";
/// Capture of a receiver that is a member named behind `this.`: a field or property, never a local.
pub const RECEIVER_MEMBER_CAPTURE: &str = "receiver.member";
/// Capture of a receiver that is the base of the enclosing object.
pub const RECEIVER_BASE_CAPTURE: &str = "receiver.base";
/// Capture of the first segment of the path of an import (ADR 0136).
pub const RECEIVER_ROOT_CAPTURE: &str = "receiver.root";
/// Capture of any other receiver; the syntax says nothing more about it.
pub const RECEIVER_OTHER_CAPTURE: &str = "receiver.other";
/// Capture of the name of the function or method whose call result is the receiver (ADR 0231).
pub const RECEIVER_CALL_CAPTURE: &str = "receiver.call";
/// Capture of the name of a local variable or parameter that hides members of the same name.
pub const LOCAL_CAPTURE: &str = "local";
/// Capture of the name of a field or property whose declared type tells the type of a receiver.
pub const FIELD_CAPTURE: &str = "field";
/// Capture of the type name written in a declaration or created by its initializer.
pub const DECLARED_TYPE_CAPTURE: &str = "declared_type";
/// Capture of the type of the elements, in the declared type of a variable that holds several
/// (`Entry` in `List<Entry> items` and `Entry[] items`; ADR 0293).
pub const DECLARED_ELEMENT_CAPTURE: &str = "declared_element";
/// Capture of the variable whose elements a local takes one of: the variable of `foreach`, the
/// parameter of a lambda given to a method of it (ADR 0293).
pub const ELEMENT_OF_CAPTURE: &str = "element_of";
/// Capture of the name of the function or method whose call result initialises a local
/// (ADR 0231).
pub const DECLARED_CALL_CAPTURE: &str = "declared_call";
/// Capture of the name of a type parameter that a constraint limits (ADR 0243).
pub const TYPE_PARAM_CAPTURE: &str = "type_param";
/// Capture of the type name that bounds the type parameter of the same match (ADR 0243).
pub const TYPE_BOUND_CAPTURE: &str = "type_bound";
/// Capture of a node that opens a scope for the names declared in it.
pub const SCOPE_CAPTURE: &str = "scope";
/// Separator between visibility keywords that together name one visibility.
pub const KEYWORD_SEPARATOR: &str = " ";

/// Separator between the lines of a joined documentation comment.
pub const LINE_SEPARATOR: &str = "\n";
/// Separator between the words of a collapsed documentation summary.
pub const WORD_SEPARATOR: &str = " ";
/// Separator of folders in a path inside the project.
pub const PATH_SEPARATOR: char = '/';
/// Between the parts of a package name made from folders (ADR 0119).
pub const PACKAGE_JOIN: &str = ".";
/// Between the package and the first name below it (ADR 0119).
pub const PACKAGE_SCOPE: &str = "::";
/// Characters that a part of a package name must not hold, because qualified names use them
/// (ADR 0119); a space, a control character and an invisible one are replaced too.
pub const PACKAGE_FORBIDDEN: [char; 5] = ['.', ':', '=', '>', ' '];
/// What replaces such a character in a part of a package name.
pub const PACKAGE_REPLACEMENT: char = '_';

/// Grammar name of Rust in `language.toml`.
pub const GRAMMAR_RUST: &str = "rust";
/// Grammar name of C# in `language.toml`.
pub const GRAMMAR_CSHARP: &str = "csharp";
/// Grammar name of TypeScript in `language.toml`.
pub const GRAMMAR_TYPESCRIPT: &str = "typescript";
/// Grammar name of TSX (TypeScript with JSX) in `language.toml`.
pub const GRAMMAR_TSX: &str = "tsx";
/// Grammar name of JavaScript (with JSX) in `language.toml`.
pub const GRAMMAR_JAVASCRIPT: &str = "javascript";
/// Grammar name of Python in `language.toml`.
pub const GRAMMAR_PYTHON: &str = "python";
/// Grammar name of Java in `language.toml`.
pub const GRAMMAR_JAVA: &str = "java";
/// Grammar name of Kotlin in `language.toml`.
pub const GRAMMAR_KOTLIN: &str = "kotlin";
/// Name of the XML grammar (the pack `xaml`, ADR 0156).
pub const GRAMMAR_XML: &str = "xml";
/// Separator of a node kind and a text in an entry of `symbols_not_inside` (`kind=text`).
pub const NOT_INSIDE_SEPARATOR: char = '=';
/// Name of the CSS grammar (the pack `css`, ADR 0313).
pub const GRAMMAR_CSS: &str = "css";

/// Grammar name of ABAP in `language.toml` (basic tier, ADR 0113).
#[cfg(feature = "basic-grammars")]
pub const GRAMMAR_ABAP: &str = "abap";
/// Grammar name of Go in `language.toml` (always built in, ADR 0207).
pub const GRAMMAR_GO: &str = "go";
/// Grammar name of C in `language.toml` (always built in, ADR 0174).
pub const GRAMMAR_C: &str = "c";
/// Grammar name of C++ in `language.toml` (always built in, ADR 0174).
pub const GRAMMAR_CPP: &str = "cpp";
/// Grammar name of Ruby in `language.toml` (basic tier).
#[cfg(feature = "basic-grammars")]
pub const GRAMMAR_RUBY: &str = "ruby";
/// Grammar name of PHP in `language.toml` (always built in, ADR 0210).
pub const GRAMMAR_PHP: &str = "php";
/// Grammar name of Dart in `language.toml` (basic tier).
#[cfg(feature = "basic-grammars")]
pub const GRAMMAR_DART: &str = "dart";
/// Grammar name of R in `language.toml` (basic tier).
#[cfg(feature = "basic-grammars")]
pub const GRAMMAR_R: &str = "r";
/// Grammar name of Swift in `language.toml` (basic tier, ADR 0208).
#[cfg(feature = "basic-grammars")]
pub const GRAMMAR_SWIFT: &str = "swift";

/// Start of the reason when the `id` of a pack differs from its folder name.
pub const ID_MISMATCH: &str = "id differs from the folder name: ";
/// Reason of an invalid pack whose `[[tools]]` entry is wrong; the entry follows.
pub const TOOL_INVALID: &str = "invalid tool: ";

/// Ends every token, and every part of a text, in a content hash, so that where one ends is part of
/// the hash (the unit separator).
pub const TOKEN_SEPARATOR: u8 = 0x1f;

/// Bytes of a token stream that are collected before they go to the hasher (one call per token
/// costs more than hashing the bytes).
/// Fixed limit (ADR 0221): internal batch size, no user effect.
pub const HASH_CHUNK_BYTES: usize = 16_384;

/// Capacity of that buffer: a chunk and the token that crosses its end.
/// Fixed limit (ADR 0221): internal buffer size, no user effect.
pub const HASH_BUFFER_BYTES: usize = 32_768;

/// The start of a block that no token delimits, in a content hash (a control character, which no
/// token of source text consists of on its own).
pub const BLOCK_OPEN: u8 = 0x02;

/// The end of such a block, in a content hash.
pub const BLOCK_CLOSE: u8 = 0x03;

/// Replacement extension that removes the extension of a path.
pub const NO_EXTENSION: &str = "";

/// Symbol kinds whose bodies get syntax fingerprints.
pub const CALLABLE_KINDS: [SymbolKind; 3] = [
    SymbolKind::Function,
    SymbolKind::Method,
    SymbolKind::Constructor,
];

/// Symbol kinds that may report a type for what they hold or return (ADR 0231, 0283): a callable
/// its return type, a field or property its declared type.
pub const RESULT_KINDS: [SymbolKind; 5] = [
    SymbolKind::Function,
    SymbolKind::Method,
    SymbolKind::Constructor,
    SymbolKind::Field,
    SymbolKind::Property,
];

/// Fewest threads that load language packs.
pub const MIN_LOAD_THREADS: usize = 1;

/// Reason of the error when the thread that loads a pack panics.
pub const LOAD_PANICKED: &str = "loading the pack panicked";
/// Stands between `LOAD_PANICKED` and the message of the panic.
pub const LOAD_PANIC_SEPARATOR: &str = ": ";
/// Name of the threads that compile the queries of a pack.
pub const COMPILE_THREAD_NAME: &str = "codeskimr-pack-query";
/// Stack of a thread that compiles a query: that of a main thread on Linux (8 MiB), because the
/// query compiler of tree-sitter recurses and a spawned thread gets 2 MiB by default.
/// Fixed limit (ADR 0221): the query compiler needs this stack.
pub const COMPILE_STACK_BYTES: usize = 8 * 1024 * 1024;

/// Label of the full tier, as the language table shows it.
pub const TIER_FULL: &str = "full";
/// Label of the basic tier.
pub const TIER_BASIC: &str = "basic";

/// Reason: the program of an `[indexer]` is empty or a path.
pub const INDEXER_BAD_PROGRAM: &str = "indexer program must be a bare name: ";
/// Reason: a version of an `[indexer]` cannot be read.
pub const INDEXER_BAD_VERSION: &str = "indexer version cannot be read: ";
/// Reason: an argument of an `[indexer]` holds a placeholder that does not exist.
pub const INDEXER_UNKNOWN_PLACEHOLDER: &str = "indexer argument has an unknown placeholder: ";
/// Reason: a `home_dirs` entry of an `[indexer]` is empty, absolute or leaves the home.
pub const INDEXER_BAD_HOME_DIR: &str = "indexer home_dirs must name a folder below the home: ";
/// Reason: the compilation database of an `[indexer.container]` is not a plain file name.
pub const INDEXER_BAD_COMPILE_DB: &str = "indexer container compile_db must be a plain file name: ";
/// Reason: the image of an `[indexer.container]` is not named by a sha256 digest.
pub const INDEXER_BAD_IMAGE: &str = "indexer container image must be pinned by sha256 digest: ";
/// Reason: `network` of an `[indexer]` is not `off`, or `off` is given together with allowed hosts.
pub const INDEXER_BAD_NETWORK: &str =
    "indexer network must be \"off\" and names no allowed hosts: ";
/// The value of `network` that switches the network off.
pub const NETWORK_OFF: &str = "off";
/// What precedes the hexadecimal digest in an image name.
pub const IMAGE_DIGEST_MARK: &str = "@sha256:";
/// Length of a sha256 digest in hexadecimal characters.
pub const IMAGE_DIGEST_HEX_CHARS: usize = 64;
/// Reason: a kind of `[indexer.symbol_kinds]` is not a symbol kind of the model.
pub const INDEXER_BAD_SYMBOL_KIND: &str = "indexer symbol_kinds names an unknown symbol kind: ";
/// Reason: no argument of an `[indexer]` names the index file.
pub const INDEXER_NO_OUTPUT: &str = "indexer args must contain {output}";
/// Opens a placeholder in an indexer argument.
pub const PLACEHOLDER_OPEN: char = '{';
/// Closes a placeholder in an indexer argument.
pub const PLACEHOLDER_CLOSE: char = '}';
/// What `scratch_files` of an indexer says when an entry is not the name of one file.
pub const INDEXER_BAD_SCRATCH_FILE: &str =
    "indexer scratch_files must name files in the project folder, without a folder part: ";
/// The mark of a drive (`C:`) or of an alternate stream of a file on Windows; no file name of a
/// manifest has it.
pub const DRIVE_MARK: char = ':';
/// Characters that make a program name a path.
pub const PATH_SEPARATORS: [char; 2] = ['/', '\\'];
/// The separator of paths on Windows, which a path of the platform is read with.
pub const WINDOWS_PATH_SEPARATOR: char = '\\';
/// Character that a folder name taken from a manifest must not contain (no `..`).
pub const PATH_DOT: char = '.';
/// Between a broken test pattern and the reason in the message about it.
pub const TEST_PATTERN_SEPARATOR: &str = ": ";
/// Nothing: what a placeholder is replaced with when the rest of an argument is checked.
pub const NOTHING: &str = "";

/// Between a language and its rule in the text of the naming rules.
pub const NAMING_RULE_SEPARATOR: &str = "=";
/// Between the rules of two languages in the text of the naming rules.
pub const NAMING_RULES_SEPARATOR: &str = ";";
/// Rule of a pack whose qualified names start with the file.
pub const NAMING_FILE_IN_NAMES: &str = "file";
/// Rule of a pack whose qualified names start with its own namespaces (ADR 0036).
pub const NAMING_NAMESPACED: &str = "namespace";

/// Between the naming rule of a pack and its test patterns.
pub const NAMING_TESTS: &str = "+tests:";
/// Between two test patterns in the text of the naming rules.
pub const NAMING_PATTERN_SEPARATOR: &str = ",";
/// Marks the rules of a pack for test code inside source files in the naming rules (ADR 0141).
pub const NAMING_TEST_CODE: &str = "+test_code:";
/// Marks the module path rules (ADR 0146) of a pack in the naming rules.
pub const NAMING_MODULE_PATHS: &str = "+module_paths:";
/// Marks the flag `global_names` of a pack in the naming rules (ADR 0178).
pub const NAMING_GLOBAL_NAMES: &str = "+global_names";
/// The part of the naming rules that lists the folders the names leave out (ADR 0052).
pub const NAMING_PATH_PARTS: &str = "+skip:";
/// The part of the naming rules that lists the files that stand for their folder (ADR 0052).
pub const NAMING_PATH_ROOTS: &str = "+roots:";

/// Marks the flag `names_from_package` of a pack in the naming rules (ADR 0287).
pub const NAMING_PACKAGE_NAMES: &str = "+package_names";

/// Stands for a flag that a pack does not set, in the naming rules.
pub const NAMING_NOTHING: &str = "";

/// Marks the entry point rules of a pack in the naming rules (ADR 0151).
pub const NAMING_ENTRY_POINTS: &str = "+entry_points:";

/// Open frames a lifted declaration (`@lift`) needs: the module, the type it joins and the symbol it
/// is written in.
pub const LIFT_MIN_FRAMES: usize = 3;

/// Revision of the naming rules of the engine itself, part of the text of the naming rules: it
/// changes when names change for reasons other than a pack key (2: members of an `impl` carry
/// their type, ADR 0039; 3: methods of Go and C++ carry their owner, ADR 0042; 4: types and members
/// carry the hash of their tokens, ADR 0068, which an earlier snapshot lacks; 5: a parameter
/// property of a TypeScript constructor is a field of the class, ADR 0083; 6: a symbol carries the mark
/// of test code inside a source file, ADR 0141; 7: a symbol carries the mark of an entry point,
/// ADR 0151; 8: the module paths of a pack, ADR 0146).
pub const NAMING_REVISION: &str = "revision=8";

/// Ends a signature that was cut at `scan.max_signature_chars`.
pub const SIGNATURE_CUT: &str = "…";

/// Tree-sitter query that colours the code of a language in the UI (blueprint 8.1); optional.
pub const HIGHLIGHT_QUERY_FILE: &str = "highlights.scm";
/// Time the highlighter may take to parse a short piece of code (#1340).
/// Fixed time (ADR 0221): a slow parse must not block the answer.
pub const HIGHLIGHT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);
/// Extra time for every full block of `HIGHLIGHT_LINES_PER_STEP` lines, so that a whole long
/// declaration keeps its colours (#1340).
/// Fixed time (ADR 0221): long code gets more time.
pub const HIGHLIGHT_TIMEOUT_PER_STEP: std::time::Duration = std::time::Duration::from_millis(150);
/// Number of lines that earn `HIGHLIGHT_TIMEOUT_PER_STEP`.
/// Fixed limit (ADR 0221): step of the extra time.
pub const HIGHLIGHT_LINES_PER_STEP: usize = 1_000;
/// The most time the highlighter ever takes for one answer, however long the code is.
/// Fixed time (ADR 0221): upper end of the highlight time.
pub const HIGHLIGHT_TIMEOUT_MAX: std::time::Duration = std::time::Duration::from_secs(5);
/// Separates the parts of a capture name (`function.call`).
pub const CAPTURE_PART_SEPARATOR: char = '.';
/// Joins lines into the text that is parsed.
pub const LINE_BREAK: &str = "\n";

/// The most lines of a piece that counts as a fragment: only a fragment is tried inside the frames
/// of its pack (`fragment_frames`), a whole file is coloured as it is, so it costs one parse.
/// Fixed limit (ADR 0221): tells a fragment from a whole file.
pub const FRAGMENT_MAX_LINES: usize = 12;

/// Capture of a comment in `highlights.scm`.
pub const HIGHLIGHT_COMMENT: &str = "comment";
/// Capture of a string or character literal, and its escapes.
pub const HIGHLIGHT_STRING: &str = "string";
/// Capture of a number.
pub const HIGHLIGHT_NUMBER: &str = "number";
/// Capture of a constant, built in or not.
pub const HIGHLIGHT_CONSTANT: &str = "constant";
/// Capture of a keyword.
pub const HIGHLIGHT_KEYWORD: &str = "keyword";
/// Capture of a type, built in or not.
pub const HIGHLIGHT_TYPE: &str = "type";
/// Capture of a tag of a markup language.
pub const HIGHLIGHT_TAG: &str = "tag";
/// Capture of a function name, declared or called, and of a macro.
pub const HIGHLIGHT_FUNCTION: &str = "function";
/// Capture of an attribute or annotation.
pub const HIGHLIGHT_ATTRIBUTE: &str = "attribute";
/// Capture of a label such as a lifetime.
pub const HIGHLIGHT_LABEL: &str = "label";
/// Capture of the object itself (`self`, `this`); it is coloured like a keyword.
pub const HIGHLIGHT_VARIABLE_BUILTIN: &str = "variable.builtin";

/// The question mark of a null-conditional access (ADR 0094).
pub const NULL_CONDITIONAL_MARK: char = '?';
/// What replaces that question mark: a space is as wide and means nothing.
pub const BLANK: char = ' ';
/// The keywords that open the head of a type; an export macro may stand behind them.
pub const TYPE_HEAD_KEYWORDS: [&str; 4] = ["class", "struct", "union", "enum"];
/// The brace that opens a function body.
pub const BODY_OPEN: char = '{';
/// The words that may stand between a parameter list and the body of a function.
pub const SIGNATURE_QUALIFIERS: [&str; 4] = ["const", "override", "final", "noexcept"];
/// The character that ends a line.
pub const LINE_FEED: char = '\n';
/// The character that may precede it.
pub const CARRIAGE_RETURN: char = '\r';
/// The words looked at together in a type head: keyword, name and the word after it.
pub const TYPE_HEAD_WORDS: usize = 3;
/// The comma that separates the items of a list.
pub const LIST_SEPARATOR: char = ',';
/// The sign that opens a preprocessor directive.
pub const DIRECTIVE_MARK: char = '#';
/// The backslash at the end of a line that goes on in the next one.
pub const LINE_CONTINUATION: char = '\\';
/// The directives that open, split or close a conditional block of the preprocessor.
pub const CONDITIONAL_DIRECTIVES: [&str; 8] = [
    "if", "ifdef", "ifndef", "elif", "elifdef", "elifndef", "else", "endif",
];
/// The parenthesis that opens the arguments of a call.
pub const CALL_OPEN: char = '(';
/// The parenthesis that closes the arguments of a call.
pub const CALL_CLOSE: char = ')';
/// The bracket that opens a list of type parameters behind the name of a callable.
pub const TYPE_LIST_OPEN: char = '<';
/// The bracket that closes a list of type parameters.
pub const TYPE_LIST_CLOSE: char = '>';
/// The words looked at together when an attribute stands in a type head: keyword, attribute, name,
/// the word after it.
pub const ATTRIBUTE_HEAD_WORDS: usize = 4;
/// The brackets around an attribute in a type head (`class [[nodiscard]] API Name`).
pub const ATTRIBUTE_OPENING: &str = "[[";
/// The closing brackets of an attribute.
pub const ATTRIBUTE_CLOSING: &str = "]]";
/// The bracket that opens an attribute in a type head (`class API [[nodiscard]] Name`).
pub const ATTRIBUTE_OPEN: char = '[';
/// The blanks that may stand between an export macro and the word behind it.
pub const INLINE_BLANKS: [char; 2] = [' ', '\t'];
/// The start of a line comment of the C family.
pub const LINE_COMMENT: &str = "//";
/// The parts of a macro name (split at the underscores) that mark an export macro
/// (`GTEST_API_`, `LIB_EXPORT`).
pub const EXPORT_MACRO_PARTS: [&str; 2] = ["API", "EXPORT"];
/// The node of a conversion operator (`operator bool() const`), whose name is the text before its
/// declarator.
pub const CONVERSION_OPERATOR_NODE: &str = "operator_cast";
/// The field of a node that holds the declarator.
pub const DECLARATOR_FIELD: &str = "declarator";
/// The characters that open a type body or a base list.
pub const DEFINITION_OPENERS: [char; 2] = ['{', ':'];
/// The word that may follow a type name in its head; it is no name of its own.
pub const FINAL_KEYWORD: &str = "final";
/// The dot of a member access.
pub const MEMBER_DOT: char = '.';
/// The bracket that opens an element access.
pub const BRACKET_OPEN: char = '[';
/// The bracket that closes an element access.
pub const BRACKET_CLOSE: char = ']';
/// The sign of an assignment.
pub const ASSIGN_SIGN: char = '=';
/// The null-coalescing assignment, which is an assignment sign of its own.
pub const COALESCE_ASSIGN: &str = "??=";
/// Signs that, in front of `=`, make a compound assignment.
pub const ASSIGN_COMPOUND_SIGNS: &str = "+-*/%&|^";
/// What may not follow the `=`: `==` is a comparison and `=>` a lambda arrow.
pub const NON_ASSIGN_FOLLOWERS: &str = "=>";
/// The mark of an annotation (ADR 0137).
pub const ANNOTATION_MARK: char = '@';
/// The parenthesis that opens the parameter list of a function type.
pub const PAREN_OPEN: char = '(';
/// The parenthesis that closes it.
pub const PAREN_CLOSE: char = ')';
/// The arrow between the parameter list and the result of a function type.
pub const FUNCTION_ARROW: &str = "->";
/// The character that may be part of a member name besides letters and digits.
pub const NAME_JOINER: char = '_';
/// The character that ends the last word when a value is read name by name.
pub const WORD_BREAK: char = ' ';
/// The end of a statement, where the search for the closing bracket of `?[` stops.
pub const STATEMENT_END: char = ';';

/// How many syntax problems of one file are kept: a broken file can hold thousands, and the first
/// ones say what is wrong (the later ones mostly follow from them).
/// Fixed limit (ADR 0221): the first problems say what is wrong.
pub const MAX_SYNTAX_PROBLEMS: usize = 20;
/// How many characters of a line or of unexpected text are kept for a syntax problem.
/// Fixed limit (ADR 0221): keeps one problem short.
pub const MAX_PROBLEM_TEXT_CHARS: usize = 200;

/// The key of a dependency that names the package it really is.
pub const PACKAGE_KEY: &str = "package";
/// The folder of a package that sits directly in the project root.
pub const WORKSPACE_ROOT_FOLDER: &str = "";

/// How many levels below a declaration its decorations are searched (a Java annotation sits in the
/// `modifiers` of the declaration).
/// Fixed limit (ADR 0221): bounds the search for decorations.
pub const DECORATION_DEPTH: usize = 2;
/// The quote that ends and starts text the test words are not read from.
pub const STRING_QUOTE: char = '"';
/// The character besides letters and digits that a word of a decoration may hold.
pub const WORD_JOINER: char = '_';

/// Length of the marks `//`, `/*` and `*/` that start and end a comment.
pub const COMMENT_MARK_LEN: usize = 2;
/// What the `*` of an alias pattern without star stands for.
pub const NO_STAR_TEXT: &str = "";
/// Folders the search for configuration files of imports does not enter: what a package manager
/// puts there is not part of the project (ADR 0146).
pub const MODULE_CONFIG_SKIPPED_FOLDERS: &[&str] = &["node_modules"];
/// A folder whose name starts with this is hidden; the search for configuration files skips it.
pub const HIDDEN_FOLDER_PREFIX: char = '.';
/// What the fingerprint of the configuration files holds for a file that cannot be read.
pub const MODULE_CONFIG_UNREADABLE: &[u8] = &[0];
/// How deep a configuration file may extend others when the aliases of imports are read (ADR 0146)
/// until `scan.max_tsconfig_depth` is given to the analyzer; the same as `config/default.toml`.
pub const EXTENDS_DEPTH_DEFAULT: usize = 5;

/// The folder, relative to the project root, where the search for configuration files starts.
pub const ROOT_RELATIVE: &str = "";
/// The largest configuration file (`tsconfig.json`) that is read: 1 MiB; a larger one is treated as
/// unreadable (a repository of unknown origin must not make a scan use unbounded memory).
/// Fixed limit (ADR 0221): a hostile repository must not use unbounded memory.
pub const MODULE_CONFIG_MAX_BYTES: u64 = 1 << 20;
/// The object of the compiler options in a `tsconfig.json`.
pub const MODULE_OPTIONS_KEY: &str = "compilerOptions";
/// The key of the aliases of imports in the compiler options.
pub const MODULE_PATHS_KEY: &str = "paths";
/// The key of the folder that bare imports and aliases count from.
pub const MODULE_BASE_URL_KEY: &str = "baseUrl";
/// The key of the file a configuration extends.
pub const MODULE_EXTENDS_KEY: &str = "extends";
/// The character of an alias that stands for any text.
pub const MODULE_WILDCARD: char = '*';
/// Capture of the node that holds the arguments of a call (ADR 0191).
pub const ARGUMENTS_CAPTURE: &str = "arguments";
/// Capture inside a call that makes its number of arguments unknown: a spread (ADR 0191).
pub const SPREAD_CAPTURE: &str = "spread";
/// Capture of the module an import comes from: its text without the quotes (ADR 0146).
pub const MODULE_CAPTURE: &str = "module";
/// The folder of the importing file and the one above it, as an import writes them.
pub const MODULE_DOT: &str = ".";
/// The dot of a dotted module name, as a character.
pub const MODULE_DOT_CHAR: char = '.';
/// The folder above, as an import writes it.
pub const MODULE_PARENT: &str = "..";
/// What a relative import starts with.
pub const MODULE_RELATIVE_PREFIXES: [&str; 2] = ["./", "../"];
/// The extension of the file a configuration extends when its name leaves it out.
pub const MODULE_JSON_EXTENSION: &str = "json";
/// The separator of the parts of a path as text.
pub const PATH_SEPARATOR_TEXT: &str = "/";
/// A quote of a JSON text.
pub const JSON_QUOTE: char = '"';
/// The escape character of a JSON text.
pub const JSON_BACKSLASH: char = '\\';
/// The slash that starts a comment in a configuration file.
pub const JSON_SLASH: char = '/';
/// The star of a block comment in a configuration file.
pub const JSON_STAR: char = '*';
/// The end of a line comment.
pub const JSON_NEWLINE: char = '\n';
/// The comma between the entries of a JSON text.
pub const JSON_COMMA: char = ',';
/// The characters that close an object or a list.
pub const JSON_CLOSERS: [char; 2] = ['}', ']'];

/// Tree-sitter query that tells which statements are branches, loops and exits (ADR 0158);
/// optional.
pub const FLOW_QUERY_FILE: &str = "flow.scm";
/// How deep statements may nest before the flow takes the rest for one step.
/// Fixed limit (ADR 0221): bounds the nesting of a flow.
pub const FLOW_MAX_DEPTH: usize = 40;
/// Capture: the body of a callable.
pub const FLOW_BODY_CAPTURE: &str = "body";
/// Capture: a statement; it tells the statements of a block from the other nodes inside it.
pub const FLOW_STATEMENT_CAPTURE: &str = "statement";
/// Capture: a node that only holds statements and is no step of its own (a block).
pub const FLOW_TRANSPARENT_CAPTURE: &str = "transparent";
/// Capture: a statement with a condition and one or two ways.
pub const FLOW_BRANCH_CAPTURE: &str = "branch";
/// Capture: the condition of a branch or a loop.
pub const FLOW_CONDITION_CAPTURE: &str = "condition";
/// Capture: the statement run when the condition holds.
pub const FLOW_THEN_CAPTURE: &str = "then";
/// Capture: the statement run when it does not.
pub const FLOW_OTHERWISE_CAPTURE: &str = "otherwise";
/// Capture: a loop.
pub const FLOW_LOOP_CAPTURE: &str = "loop";
/// Capture: the body of a loop.
pub const FLOW_LOOP_BODY_CAPTURE: &str = "loop_body";
/// Capture: a statement that switches on a value.
pub const FLOW_SWITCH_CAPTURE: &str = "switch";
/// Capture: the value that is switched on.
pub const FLOW_VALUE_CAPTURE: &str = "value";
/// Capture: one case of a switch.
pub const FLOW_SECTION_CAPTURE: &str = "section";
/// Capture: a case of a switch that takes every other value.
pub const FLOW_DEFAULT_CAPTURE: &str = "default_section";
/// Capture: a statement with a guarded body and handlers.
pub const FLOW_TRY_CAPTURE: &str = "try";
/// Capture: the guarded body of a `try`.
pub const FLOW_TRY_BODY_CAPTURE: &str = "try_body";
/// Capture: the body of one handler of a `try`.
pub const FLOW_HANDLER_CAPTURE: &str = "handler";
/// Capture: the statements that run in every case after a `try`.
pub const FLOW_FINALLY_CAPTURE: &str = "finally";
/// Capture: a `return`.
pub const FLOW_RETURN_CAPTURE: &str = "return";
/// Capture: a `throw`.
pub const FLOW_THROW_CAPTURE: &str = "throw";
/// Capture: a `break`.
pub const FLOW_BREAK_CAPTURE: &str = "break";
/// Capture: a `continue`.
pub const FLOW_CONTINUE_CAPTURE: &str = "continue";
/// Capture of `flow.scm`: a statement that always stands as a step of its own.
pub const FLOW_ALONE_CAPTURE: &str = "alone";
/// Capture of `flow.scm`: a statement that holds a body under a head, such as `using` or `lock`.
pub const FLOW_SCOPE_CAPTURE: &str = "scope";
/// Capture of `flow.scm`: the body of a scope statement.
pub const FLOW_SCOPE_BODY_CAPTURE: &str = "scope_body";

/// The largest file that the look for imports of a file that came or went reads (ADR 0146,
/// addendum); a larger one counts as importing it. The scan leaves out such a file anyway
/// (`scan.max_source_mb`), so reading it would only cost time.
/// Fixed limit (ADR 0221): a larger file is not read for the import filter.
pub const IMPORT_FILTER_MAX_BYTES: u64 = 8 * 1024 * 1024;
/// The digit zero, which ends the fraction of `1.0` (ADR 0246).
pub const ZERO_DIGIT: char = '0';
/// Why a pack is invalid when an entry of `[signature] stop_marks` is empty (ADR 0262).
pub const EMPTY_STOP_MARK: &str = "[signature] stop_marks holds an empty text";

/// Node kinds of the XML grammar that the markup packs read (ADR 0284).
pub const XML_ATTRIBUTE: &str = "Attribute";
/// The value of an attribute in the XML grammar.
pub const XML_ATTRIBUTE_VALUE: &str = "AttValue";
/// An element in the XML grammar.
pub const XML_ELEMENT: &str = "element";
/// The name of an element or attribute in the XML grammar.
pub const XML_ELEMENT_NAME: &str = "Name";
/// The start tag of an element in the XML grammar.
pub const XML_START_TAG: &str = "STag";
/// The tag of an element without content in the XML grammar.
pub const XML_EMPTY_TAG: &str = "EmptyElemTag";
/// The mark that separates a property from its element in a name (`Page.Resources`).
pub const PROPERTY_ELEMENT_MARK: char = '.';

/// Bytes of the word that the fast hasher takes at a time.
pub const WORD_BYTES: usize = 8;
/// Rotation of the state before a word is added (as in the hasher of the Rust compiler).
pub const FAST_HASH_ROTATE: u32 = 5;
/// Rotation of the state at the end: it moves the well mixed high bits to the low bits that a table
/// takes its slot from.
pub const FAST_HASH_FINISH_ROTATE: u32 = 26;
/// Odd multiplier that mixes the bits of the fast hasher (the one of `rustc-hash` 2).
pub const FAST_HASH_MULTIPLIER: u64 = 0xf135_7aea_2e62_a9c5;
