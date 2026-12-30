# CodeSkimr – Blueprint

|  |  |
|---|---|
| Version | 1.0 (draft for approval) |
| Date | 2026-11-13 |
| Product | CodeSkimr – fast, multi-language code documentation and code intelligence |
| Architect / Project lead | Product owner (human) |
| Implementation | Claude (code agents) |
| Binding UI reference | [UI mocks](https://claude.ai/artifact/FRpzF7hdgZVdHCm2mxRuNZ) · sources in `docs/mocks/` |

**Keywords.** **MUST** is mandatory. **SHOULD** is the normal case; any deviation is justified in the PR. **MAY** is optional.

**Language.** Code, identifiers, comments, commit messages and technical docs are English. The user interface ships in German and English from day one.

**How to use this document.** This blueprint is the single source of truth for the development project. Every rule here applies to every pull request. If a rule turns out to be wrong, change it here first (through an ADR, section 18.3); do not work around it in code.

---

## 1. Vision and scope

CodeSkimr scans code repositories, either a local folder or a Git repository, and turns them into navigable, interactive documentation. It covers types, members, metrics, dependencies and usages down to a single method or constant.

**Three audiences, one core:**

1. **Developers and architects** use the browser UI: explorer, dependency map, usages, quick search.
2. **Code agents** use the MCP server as a reference while they write code, so the code stays clean: they find existing functions, constants and conventions before adding new ones.
3. **Automation** uses the CLI and REST API: CI checks, exports.

**In scope for 1.0:**

- Local single-user application: one executable, local web server, UI in the browser. Every action already carries the caller's identity (a `Principal`, always the local owner in 1.0), so the team edition needs no signature changes (section 10.1, ADR 0019).
- Sources: local folders and Git repositories (clone, branch, update).
- Languages:
  - Full tier for C#, TypeScript/JavaScript, Python, Java, Kotlin, Rust, C, C++ (ADR 0174), PHP (ADR 0210) and Go (ADR 0207; in 1.0 Go had the basic tier, ADR 0011).
  - Basic tier for every language with a Tree-sitter grammar.
- Explorer, dependency map, usages per symbol, quick search, projects with their scan and performance tab (ADR 0096).
- MCP server (stdio and HTTP).
- Export as a single self-contained HTML file.
- UI in German and English.

**Out of scope for 1.0, but already designed so it can be added without rework:**

- Team server with multiple users, login (OIDC and local accounts), roles and project permissions, delivered in stages T1 to T3 (ADR 0019). Only the caller-identity seam is part of 1.0.
- Encrypted team vault for credentials (section 12.5).
- Compiler-precise reference resolution through Roslyn for C# (section 9.3).
- Top-league analysis depth in every supported language, C# first (section 9.5, ADR 0034).
- WASM analysis plugins.
- Snapshot comparison ("what changed between two releases").

Level 2 from SCIP indexes of existing indexers (section 9.3, ADR 0033) is **not** out of scope: it is part of 1.0 and ships with milestone M5.

---

## 2. Guiding principles

1. **Performance first.** Every interaction has a time budget (section 16). A feature that breaks a budget is not done.
2. **Lean and clear.** Short mouse paths, everything reachable by keyboard, no modal detours. Less code is better code.
3. **Single source of truth.** Every fact lives in exactly one place: data model, error codes, texts, constants, commands. Anything else is generated from it.
4. **Correct by construction.** Use the Rust type system and the crate boundaries so that wrong code does not compile. Prefer that over conventions.
5. **Clean Code and Green Code.** Readable, small, tested, and only compute what has changed.
6. **Careful with secrets.** Credentials live in memory only as long as they are needed (section 12).
7. **Honest output.** Every heuristic result shows its confidence. Nothing is invented: unknown stays unknown.

---

## 3. Binding code rules

All rules in this section are **MUST** and are enforced in CI (section 17.3).

### 3.1 Structure

- **R-01 No duplication.** Any block of logic that is needed more than once MUST be a function, trait or generic. CI runs a duplicate detector with zero tolerance (threshold: 5 lines / 50 tokens).
- **R-02 Small functions.** At most 40 lines per function (counted from the signature to the closing brace, without blank lines and comments, ADR 0216), cognitive complexity at most 15, at most 5 parameters. Above that, use a parameter struct.
- **R-03 One concept per module.** Modules are named after domain concepts (`symbol`, `reference`, `snapshot`), never after technical buckets (`utils`, `helpers`, `misc`, `common`).
- **R-04 Dependency direction.** Dependencies follow section 4.2. Cycles between modules are forbidden.
- **R-05 No global mutable state.** No `static mut`, no lazily initialised mutable singletons. Dependencies are passed in through the composition root (section 5).

### 3.2 No literals

- **R-06** Production code MUST NOT contain literals. This applies to numbers, strings, characters, byte strings, durations and paths.
- **Allowed exceptions:**
  - The integers `0` and `1`, and the booleans `true` and `false`.
  - Literals in test code (`#[cfg(test)]`, `tests/`, `*.test.ts`, `*.spec.ts`, benchmark data).
  - The value side of a `const` or `static` definition in a `consts.rs` module (Rust) or `consts.ts` (TypeScript).
  - Build scripts that generate code.
  - Developer tooling in `tools/` and code generated into `OUT_DIR` (neither ships in the product), and literals inside attributes and doc comments (ADR 0043).
  - Code behind `cfg(feature)` or on another platform is checked only where CI compiles it (the `literals` job runs on Linux with the default features).
  - Silencing the lint is not an exception: naming `no_literals` in Rust files, `Cargo.toml` or `.cargo/` outside its own folder fails CI.
- **Where values live instead:**

| Kind of value | Location |
|---|---|
| Technical constant (buffer size, protocol name, header, file extension) | `consts.rs` of the owning crate / `consts.ts` of the owning feature |
| Tunable value (thresholds, budgets, limits, timeouts) | `config/default.toml` → typed config struct (section 14) |
| User-visible text (UI, CLI, error messages) | `locales/<lang>/*.ftl` → generated key constants (section 13) |
| Error codes and descriptions | `errors/error-codes.toml` → generated enum (section 11) |
| Language knowledge (queries, keywords, comment syntax) | `languages/<lang>/` (section 8) |
| Design tokens (colours, sizes, fonts) | `web/src/shared/theme/tokens.ts`, generated from `design/tokens.toml` (section 15.3) |
| Lessons of the page "Design patterns" (steps, diagrams, example code, rules of the detection) | `patterns/<id>.toml` → generated `web/src/features/patterns/lessons.generated.ts` (ADR 0152); the words are in `locales/` |

- Limits that protect the program from hostile or broken input, and internal timing, are technical constants and stay in `consts.rs` with the doc comment `Fixed limit` or `Fixed time`; no setting may raise them (ADR 0221). Defaults a user may reasonably change (list sizes, caches, parallelism) move to `config/default.toml` when their area is next touched.
- A technical value that two or more crates use lives in `codeskimr_shared`, not in a copy and not in a re-export from an unrelated crate (ADR 0224).
- **Enforcement:**
  - Rust: a custom Dylint lint `no_literals`, in `tools/lints/`.
  - TypeScript: ESLint `no-magic-numbers` plus `i18next/no-literal-string`, configured with the same exceptions.

### 3.3 Correctness

- **R-07 No panics in production code.** `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` and indexing without a bounds check are forbidden (Clippy `deny`). Errors are typed (section 11).
- **R-08 No `unsafe`** outside `codeskimr_secrets::memory` (section 12.4) and `codeskimr_grammar_abap`, which only turns the C entry point of a vendored grammar into a Tree-sitter language (ADR 0113). Every `unsafe` block carries a `// SAFETY:` comment and a test.
- **R-09 Every public item is documented** (`missing_docs = deny`) in English, with one sentence of purpose and its errors where it has any.
- **R-10 Strict typing.** Rust: newtypes for IDs and validated values. TypeScript: `strict: true`, no `any`, no non-null assertions.

### 3.4 Style

- **R-11** `rustfmt` and `prettier` with the configuration files in the repo. Formatting is never discussed in reviews.
- **R-12** Naming: Rust follows the standard (`snake_case`, `UpperCamelCase`); TypeScript uses `camelCase` and `PascalCase` for components and types. Names are full words; abbreviations only where they are domain terms (`loc`, `cc`, `mi`).
- **R-13** Comments explain **why**, not **what**. Commented-out code is forbidden.

---

## 4. Architecture

### 4.1 Style: hexagonal (ports and adapters)

The domain core knows nothing about databases, file systems, networks, Tree-sitter or HTTP. It defines **ports** (Rust traits). **Adapters** implement them. **Driving adapters** (UI server, CLI, MCP) call the application layer with the identity of the caller (a `Principal`, section 10.1); **driven adapters** (storage, parsing, source, secrets, i18n, and after 1.0 auth) are called by it.

Every layer is its **own crate**. The compiler therefore enforces the dependency direction: if a crate imports something it may not use, the build fails.

```mermaid
flowchart TB
  subgraph Driving["Driving adapters"]
    SRV[codeskimr_server<br/>REST + WebSocket + UI]
    CLI[codeskimr_cli]
    MCP[codeskimr_mcp]
  end
  subgraph Core["Core"]
    APP[codeskimr_application<br/>use cases + ports]
    DOM[codeskimr_domain<br/>model, metrics, rules]
  end
  subgraph Driven["Driven adapters"]
    PAR[codeskimr_parsing]
    STO[codeskimr_storage]
    SRC[codeskimr_source]
    SEC[codeskimr_secrets]
    I18[codeskimr_i18n]
    AUT[codeskimr_auth<br/>after 1.0]
  end
  SRV --> APP
  CLI --> APP
  MCP --> APP
  APP --> DOM
  PAR -.implements ports.-> APP
  STO -.implements ports.-> APP
  SRC -.implements ports.-> APP
  SEC -.implements ports.-> APP
  I18 -.implements ports.-> APP
  AUT -.implements ports.-> APP
  BIN[codeskimr<br/>composition root] --> SRV & CLI & MCP & PAR & STO & SRC & SEC & I18 & AUT
```

### 4.2 Repository layout and namespaces

```
codeskimr/
├─ Cargo.toml                  workspace, shared lint configuration
├─ BLUEPRINT.md                this document
├─ crates/
│  ├─ domain/                  codeskimr_domain
│  │  └─ src/{symbol,member,reference,snapshot,project,metrics,layer,language,access,ids,consts,error}.rs
│  ├─ application/             codeskimr_application
│  │  └─ src/{ports/, commands/, queries/, pipeline/, events/, registry/, access.rs, consts.rs, error.rs}
│  ├─ adapters/
│  │  ├─ parsing/              codeskimr_parsing       Tree-sitter, language-pack interpreter
│  │  ├─ storage/              codeskimr_storage       SQLite, read models, search index
│  │  ├─ source/               codeskimr_source        file system, Git, file watcher
│  │  ├─ fsguard/              codeskimr_fsguard       opens files without following links or waiting on pipes (ADR 0033)
│  │  ├─ secrets/              codeskimr_secrets       credential store, vault (later)
│  │  ├─ explain_ai/           codeskimr_explain_ai    asks an AI provider to explain one symbol; the only crate that sends source text out (ADR 0187)
│  │  ├─ indexer/              codeskimr_indexer       starts the indexers of level 2 under limits (ADR 0033)
│  │  ├─ container/            codeskimr_container     runs an indexer of level 2 in a container: engine check, argument lists, egress rules (ADR 0138)
│  │  ├─ grammar_abap/         codeskimr_grammar_abap  vendored C grammar of ABAP, compiled with `unsafe` for the FFI (ADR 0113)
│  │  ├─ scip/                 codeskimr_scip          decodes SCIP indexes, maps them to references (ADR 0033)
│  │  ├─ auth/                 codeskimr_auth          users, login, tokens (after 1.0, ADR 0019)
│  │  └─ i18n/                 codeskimr_i18n          Fluent bundles
│  ├─ egress/                  codeskimr_egress        the egress proxy of the container network: rules and the program `codeskimr-egress-proxy` (ADR 0138)
│  ├─ screens/                 codeskimr_screens       the commands of the pages: read ports, no adapter (ADR 0213)
│  ├─ server/                  codeskimr_server        axum: REST, WebSocket, embedded UI
│  ├─ cli/                     codeskimr_cli           clap
│  ├─ mcp/                     codeskimr_mcp           rmcp: stdio + streamable HTTP
│  ├─ codes/                   codeskimr_codes         generated: error codes, i18n keys
│  ├─ shared/                  codeskimr_shared        technical constants that several crates share; constants only (ADR 0224)
│  └─ app/                     codeskimr (binary)      composition root, main.rs
├─ web/                        frontend (TypeScript)
│  └─ src/{app/, features/{projects,explorer,graph,usages,palette,scan}/, shared/{api,ui,i18n,theme}/}
├─ languages/<lang>/           language packs (section 8)
├─ locales/{de,en}/            Fluent files (section 13)
├─ errors/error-codes.toml     central error code registry (section 11)
├─ config/default.toml         tunable values (section 14)
├─ design/tokens.toml          design tokens (section 15.3)
├─ patterns/                   lessons of the page "Design patterns" (ADR 0152)
├─ corpus/                     test repositories and expected results (section 17.2)
├─ tools/{lints/,codegen/,bench/}
└─ docs/{adr/, mocks/, architecture.md}
```

**Allowed dependencies (MUST, checked by CI):**

| Crate | May depend on |
|---|---|
| `domain` | `codes`, `shared`, std, `thiserror` |
| `application` | `domain`, `codes`, `shared` |
| `parsing` | `application`, `domain`, `codes`, `shared`, `grammar_abap` |
| `storage`, `i18n` | `application`, `domain`, `codes`, `shared` |
| `source` | `application`, `domain`, `codes`, `shared`, `fsguard` |
| `shared` | no workspace crate; `pub const` values that two or more crates use, no logic, no types, no limits (ADR 0224) |
| `fsguard` | no workspace crate; opens files without following links or waiting on pipes (ADR 0033) |
| `secrets`, `indexer`, `explain_ai` | `application`, `domain`, `codes`, `shared` – and **no** other adapter |
| `container` | `application`, `domain`, `codes`, `shared`, `egress` – and **no** other adapter (ADR 0138) |
| `egress` | no workspace crate; the rules and the proxy program that runs inside the container network (ADR 0138) |
| `grammar_abap` | no workspace crate; only `parsing` uses it (ADR 0113) |
| `scip` | `application`, `domain`, `codes`, `shared`, `fsguard` – and **no** other adapter; it reads source lines through the `SourceText` port |
| `auth` (after 1.0) | `application`, `domain`, `codes`, `shared` – and **no** other adapter; password hashing and OIDC libraries stay inside it |
| `screens` | `application`, `domain`, `codes`, `shared`, `i18n` – **no** adapter, and never `server`, `cli`, `mcp` or `app` (ADR 0213) |
| `server`, `cli` | `application`, `domain`, `codes`, `shared`, `i18n`, `screens` |
| `mcp` | `application`, `domain`, `codes`, `shared`, `i18n`, `screens` – **never** `secrets` |
| `app` (binary) | everything; the only place where adapters are wired. It wires adapters and builds the ports of the pages, and holds no page logic (ADR 0213) |

### 4.3 Runtime model

- **One process.** `codeskimr` starts the local server, opens the browser and keeps the index in memory. `codeskimr mcp` and `codeskimr scan` reuse a running instance if there is one; otherwise they run standalone.
- **Async for I/O** (Tokio): HTTP, WebSocket, Git, file watching, database.
- **Parallel for CPU** (`std::thread::scope` workers, ADR 0215): parsing, resolving, metrics. CPU work never blocks the async runtime; the boundary is a dedicated set of worker threads whose number the setting `max_workers` limits.
- **Bind address:** `127.0.0.1` only in 1.0. Remote access exists only in the team server's server mode, with TLS or a trusted reverse proxy (ADR 0019, S-04). Server mode is chosen at start and cannot be switched at runtime.
- **Caller identity:** the composition root resolves the `Principal` once (single-user: the local owner; team server: from the request's credentials through the `Authenticator`). Adapters receive it and never create one.

### 4.4 Technology stack

| Concern | Choice | Reason |
|---|---|---|
| Language (core) | Rust, stable, edition 2024 | speed, safety, single binary |
| Parsing | `tree-sitter` + grammar crates | 150+ languages, error-tolerant |
| Parallelism | `std::thread::scope` (no `rayon`, ADR 0215) | scoped workers over the due files, limited by `max_workers`; no extra dependency |
| Async / HTTP | `tokio`, `axum` | standard, fast |
| Storage | SQLite via `rusqlite` (WAL mode) | embedded, zero setup; PostgreSQL later for the team server |
| Search | SQL `LIKE` over the search index; no `nucleo` (ADR 0215) | meets the search budget without another dependency |
| File walking | `ignore` | `.gitignore`-aware, parallel |
| Git | `gix` | pure Rust |
| File watching | `notify` | OS events, no polling |
| Hashing | `blake3` | fast content hashes for incremental scans |
| CLI | `clap` | standard |
| MCP | `rmcp` (official Rust SDK) | protocol compliance |
| REST client | hand-written TypeScript client over the command registry; no `utoipa` (ADR 0215) | the registry is the single source; the test `web/src/shared/api/commandIds.test.ts` compares the ids it names with the registry (ADR 0215) |
| i18n | `fluent-bundle`, `icu4x` | shared `.ftl` files with the frontend |
| Secrets | `keyring-core` with the native stores, `secrecy`, `zeroize`, `memsec` | section 12, ADR 0018 |
| Errors | `thiserror` | typed errors per crate |
| Logging | `tracing` | structured, with secret redaction |
| Frontend | TypeScript, **SolidJS**, Vite | fine-grained reactivity, small bundle (ADR 0028) |
| Frontend virtualisation | own windowing (`useWindow.ts` of the explorer, the shared table) instead of `@tanstack/solid-virtual` | trees and tables with 100k rows without a dependency (ADR 0215) |
| Graph drawing | SVG up to 200 nodes (canvas beyond that is planned, issue #625); layout computed in Rust | real elements for keyboard and screen readers (ADR 0080) |
| E2E tests | Playwright | UI behaviour and visual comparison |

---

## 5. Design patterns

| Pattern | Where | Rule |
|---|---|---|
| **Ports and adapters / dependency inversion** | all crates | The core only knows traits. Adapters implement them. |
| **Composition root** | `crates/app/src/main.rs` | The only place where concrete adapters are created and wired. No service locator, no singletons. |
| **Pipes and filters** | scan pipeline (section 7) | Each stage implements `Stage`; stages are independent and testable on their own. |
| **Interpreter (data-driven)** | language packs (section 8) | Language knowledge is data. One interpreter serves all languages. No per-language Rust code for the basic tier beyond one grammar registration (ADR 0020). |
| **Strategy** | reference resolution, exporters, metrics | Interchangeable behind a trait, chosen by configuration. |
| **Registry** | languages, commands, exporters, analyses, MCP tools | Extensions register themselves; the core looks them up by key. |
| **Command** | all user actions | **One** command registry feeds the quick search, keyboard shortcuts, CLI, REST and MCP. Each action is implemented exactly once. |
| **CQRS (light)** | storage | The scan writes the model; queries read precomputed read models (`usage_counts`, `search_index`, `layer_graph`). |
| **Repository + unit of work** | storage | One snapshot is written atomically or not at all. |
| **Observer / event bus** | progress, changes | Domain events (`ScanProgressed`, `SnapshotCreated`, `FilesChanged`) are published once; WebSocket, CLI and MCP subscribe. |
| **Newtype** | IDs and validated values | `SymbolId`, `FileId`, `ProjectId`, `ErrorCode`, `Loc` … can never be mixed up. |
| **Typestate** | scan job, credential lifecycle | Invalid transitions do not compile (e.g. `Job<Queued>` → `Job<Running>` → `Job<Finished>`). |
| **Loan pattern** | credentials (section 12) | A secret only exists inside a closure. |
| **Builder** | complex value construction (queries, configs) | No constructors with more than 5 parameters (R-02). |

**Generated, never hand-written:**

- TypeScript error codes, i18n keys and design tokens (the API client is hand-written, ADR 0215).
- Error code enum and constants, from `errors/error-codes.toml`.
- i18n key constants for Rust and TypeScript, from `locales/en/*.ftl`.
- Design tokens for TypeScript and CSS, from `design/tokens.toml`.

---

## 6. Domain model and storage

### 6.1 Core entities

| Entity | Meaning | Key fields |
|---|---|---|
| `Project` | registered repository | id, name, source (folder \| git url + branch), layers, settings |
| `Snapshot` | the stored result of one scan | id, project, commit, branch and tag (if Git, ADR 0263), created, mode (full \| incremental), stats |
| `File` | source file | id, snapshot, path, language, content hash, loc |
| `Symbol` | anything with a name | id, file, kind, name, qualified name, parent symbol, visibility, static, span, signature, doc, origin (`syntax` \| `index`, ADR 0055) |
| `Reference` | one occurrence of a symbol | id, from symbol, to symbol, file, span, kind, confidence |
| `Metric` | measured value | symbol, kind (loc, cc, cc_max, mi, ce, ca, instability), value |
| `LayerEdge` | aggregated dependency between namespaces / layers | from, to, count, violates layering, part of cycle |
| `Annotation` | user mark, note or task on a symbol, not part of a snapshot (ADR 0068) | id, project, target, kind (`critical` \| `note` \| `task`), text, status, due, assignee, author |
| `Alert` | message that a system-critical symbol changed, was removed or lost its target (ADR 0068) | id, annotation, kind, counter, snapshot, commit (if Git), state (`open` \| `dismissed`) |
| `ScanReport` | what the newest scan of a project says about itself, not part of a snapshot (ADR 0072) | project, scanned at, level (`1` \| `2`), origin (`terminal` \| `browser` \| `watch` \| `mcp`); with it the newest second pass: run at, origin and per language the outcome (`checked` \| `skipped` \| `failed`), file counts, reason key or error code; no path, tool name or output |

**Symbol kinds** are language-neutral: `module`, `namespace`, `class`, `interface`, `trait`, `record`, `struct`, `enum`, `union`, `function`, `method`, `constructor`, `property`, `field`, `constant`, `event`, `enum_member`, `parameter`, `type_alias`, `css_class` (the class of a CSS module, ADR 0313). Language packs map their syntax onto these kinds. Free functions belong to a `module` symbol, one per file.

**Packages as namespaces (ADR 0119).** For a language whose pack has `namespace = "folder"` (ABAP) the folder of a file below the starting folder of the project is its package, and the package starts the qualified names: the module of every file of the package is named after it (`zfoo.zbar`, the folders joined with `.`) and the names below it read `zfoo.zbar::zcl_box=>run`. A file directly in the starting folder is in the root package, which has no name. The namespace map, the module graph, the layers and the rules find the package like a C# namespace, as the nearest enclosing `namespace` or `module` of a qualified name; the core knows no language name.

**Metric granularity (ADR 0015).** LOC, CC and MI are measured per callable (`function`, `method`, `constructor`) and rolled up to types and modules: LOC counts the code lines of the span, CC sums over the callables, `cc_max` is the highest callable CC, MI is the LOC-weighted mean of the callables. A lambda counts for its enclosing callable; a named local function counts for itself. CC is 1 plus one per `if`/`else if`, conditional expression, loop, case or match arm, `catch` and short-circuit operator. MI uses Halstead counts of operators and operands (distinct and total) that the language pack captures per callable. Thresholds apply to callable CC and `cc_max`, not to sums. Details and counting rules: ADR 0015.

**Reference kinds:** `call`, `read`, `write`, `type_use`, `inherit`, `implement`, `override`, `import`, `test`.

**Confidence:** `certain` | `probable`. The UI and MCP always show it (section 9).

### 6.2 Storage

- `symbol_rows.origin` (`syntax` | `index`, ADR 0055) tells level 1 symbols from symbols that level 2 creates; created symbols belong to their file, are replaced with its level 2 references in one transaction and have no metrics.
- One SQLite database file per project plus a small catalog database, in the user data directory (ADR 0095); removing a project removes its file. The UI shows where each file lies and how large it is. The catalog also holds the job register (`jobs`): the scans that run in other processes, with state, stage and a heartbeat, which the server shows in the UI (ADR 0120). The catalog also holds the MCP call log (`mcp_calls`) and the MCP switch (`mcp_state`), written by every process that serves MCP (ADR 0131). The source code itself is **not** copied; the file is read on demand and checked against its hash.
- **Main project and sub projects (ADR 0256).** A project may have a parent: a *main project* holds *sub projects* together, one level only. The link lives in the catalog (`projects.parent`, `projects.sub_path`); a sub project is a full project with its own file, scans, layers and rules, and its source is the source of the main project plus its sub path (folders only so far). The main project has no symbols and no scan of its own. Sub paths never overlap: a chosen folder blocks every folder above and below it, and the core refuses a request that breaks this (`PRJ-108`), also when a sub project is added later. Creating a main project with its sub projects is all or none; names of sub projects are unique among all projects (`PRJ-111`); nesting is refused (`PRJ-109`). A command names a sub project as `main/sub` or by its unique name. Removing a main project lets its sub projects stand alone.
- **Read models**, rebuilt incrementally after every snapshot:
  - `search_index` – fuzzy search entries for the quick search
  - `usage_counts` – the "Usages" column
  - `layer_graph` – the dependency map
  - `type_summary` – the metric strip
- **Statistics (ADR 0091, ADR 0121):** `symbol_statistics` (one row per type and callable with usage counts, measured values, test flag and the place in the order of path and name), `statistics_facets` and `statistics_complexity` (counts per group) and `snapshot_statistics` (which test folders the rows were counted for); a usage is counted for production or for test code by the symbol it comes from (ADR 0121). Unlike the read models above they are **not** written in the transaction of the snapshot but right after it, in a thread of their own, so that the scan keeps its budget; a snapshot without these rows is valid and gets them at the first question of the statistics screen. A level 2 import deletes the rows of the snapshots it changed.
- **Scope (ADR 0102):** the tables `scope_languages` and `scope_folders` in the file of the project hold the languages and folders the project leaves out; they are not tied to a snapshot and not touched by retention. An empty scope covers everything.
- **Retention:** no number limits the snapshots: every snapshot is kept until a person deletes it in the list of snapshots (ADR 0272; the newest one cannot be deleted, and there is no MCP tool for deleting). The tab "Scan" warns when the file of a project is larger than `snapshots.warn_size_mb`. The settings `snapshots.retention_count` and `snapshots.retention_max` are retired (an old file that still sets them loads and they have no effect), and a number a project stored under the key `retention_count` of `project_settings` (ADR 0133) is no longer read. The log of the scans (`scan_log`) keeps the newest M scans of the project (`scans.recent_count`, key `recent_count` per project) plus the row of the scan that wrote each kept snapshot (ADR 0155). Each snapshot also stores how long its scan took and how many files it changed (`duration_ms`, `files_changed`, ADR 0097). Two retained snapshots can be compared (symbols added, removed, changed, moved) and the usages that a change hits are listed (ADR 0097).
- **Annotations (ADR 0068):** the tables `annotation`, `annotation_baseline` and `alert` are not tied to a snapshot and are not touched by retention. A symbol is found again by kind, qualified name and parameter types; moving a file to another package of a folder language is a rename (ADR 0119). Dismissed alerts are kept for `annotations.dismissed_retention_days`.
- **Instructions (ADR 0153):** the tables `instruction` and `instruction_proposal` in the file of the project hold the texts that agents and people write about the project, with scope, visibility, status, origin and a revision that counts every change (no history). They are not tied to a snapshot and not touched by retention. The setting `instructions.agent_write` of a project lives in the catalog table `instruction_state`, so a project file cannot set it. The column `instruction.approved_by` names the person who approved a text; only the server sets it, from the proof of the UI, and `NULL` means that no person did or that it is not known (a text stored before the column existed).
- Schema migrations are versioned SQL files in `crates/adapters/storage/migrations/` (one set for the catalog, one for the project files), applied when a file is opened.

---

## 7. Analysis pipeline

```mermaid
flowchart LR
  A[Fetch source] --> B[Discover files] --> C[Analyze: parse + extract symbols] --> E[Resolve references] --> F[Compute metrics] --> G[Persist + read models]
```

| Stage | Responsibility | Parallel |
|---|---|---|
| Fetch source | folder: nothing to do, with the Git information on (ADR 0263) the refs of `.git` are read, read-only, by `gix`; Git: shallow clone or fetch | I/O |
| Discover files | walk with `.gitignore`, apply the scope of the project (left-out folders are not entered, files of left-out languages are not hashed, ADR 0102), detect language, hash content, skip unchanged files | yes |
| Analyze | Tree-sitter per file, then run the language-pack queries and build symbols and members; the tree never leaves the adapter (ADR 0013) | yes (per file) |
| Resolve references | map names to symbols (section 9) | yes (per file, after a global symbol table pass) |
| Compute metrics | LOC, CC, MI, Ce, Ca, instability | yes |
| Persist | one transaction per snapshot, then update read models | single writer |
| Level 2 (second pass, optional) | after Persist, per indexer and only with the owner's confirmation: run the indexer, check the file hashes again, import the index, replace the references of the checked files in one transaction (section 9.3). Level 1 stays whatever happens | one indexer after the other |

**Rules:**

- **Incremental by default.** Only files whose hash changed are processed. Dependent references are re-resolved through the reverse index. A scan that finds no file changed writes no snapshot: the newest one is confirmed with the time of the scan (ADR 0093).
- **Streaming results.** The UI can already show finished parts while the scan runs (mock 5).
- **Cancellable** at every stage boundary, without leaving a partial snapshot behind.
- **Watch mode:** file-system events are debounced; the incremental re-scan budget is < 300 ms (section 16).

---

## 8. Language packs

### 8.1 Format

```
languages/csharp/
├─ language.toml      metadata and rules
├─ symbols.scm        Tree-sitter query: declarations → symbol kinds
├─ references.scm     Tree-sitter query: identifiers, calls, imports, scopes
├─ metrics.scm        Tree-sitter query: comments, decision points, Halstead operators and operands, cognitive complexity, parameters (ADR 0048) and literals (ADR 0058)
├─ highlights.scm     syntax highlighting for the UI (captures: ADR 0064)
└─ tests/             small sample files + expected JSON (golden tests)
```

`language.toml` contains, among other things:

- file extensions
- the grammar (built in, or a dynamically loaded library)
- doc-comment syntax and how to extract the summary
- visibility keywords and defaults
- project manifest files (`*.csproj`, `package.json`, `pom.xml`, `go.mod`, `Cargo.toml`, `pyproject.toml` …)
- test file patterns
- source preparation before parsing where the grammar lacks a syntax (`blank = { null_conditional_assignment = true }`, C# 14, ADR 0094; `blank = { function_type_annotation = true }`, Kotlin, ADR 0137)
- the tier (`full` | `basic`)
- whether the pack delivers the facts of the design pattern rules (`[patterns] judged = true`, ADR 0185)

### 8.2 Tiers

| Tier | Delivers | Languages in 1.0 |
|---|---|---|
| **full** | symbols incl. members, doc comments, references with scope-aware resolution, all metrics | C#, TypeScript/JavaScript, Python, Java, Kotlin, Rust, C, C++ (Go after 1.0, ADR 0011; C and C++ ADR 0174) |
| **basic** | types and functions, spans, LOC, CC, `cc_max` (no MI); references only by unique name | every other language with a Tree-sitter grammar (ABAP from abapGit folders, whose packages are its namespaces, ADRs 0113 and 0119) |

- Full-tier grammars are compiled into the binary.
- Basic-tier grammars are compiled in behind the cargo feature `basic-grammars` (default on), which keeps a slim build small (section 16, ADR 0020). Packs of every tier are loaded on first use; the tests load all of them (ADR 0059). The time of loading is not part of the scan time that the scan reports, so the benchmarks of section 16 keep their meaning. A loader for shared libraries needs its own ADR because of R-08.
- Adding a language MUST NOT require changes outside `languages/<lang>/`, unless the language needs a new symbol kind (ADR first) or, as long as grammars are compiled in, its grammar: one dependency, one grammar name constant and one line in the grammar registry of `codeskimr_parsing` (ADR 0020).

### 8.3 Acceptance per language

A language counts as supported when its golden tests pass and the corpus project for that language meets the accuracy targets in section 17.2.

---

## 9. Reference index and usages

### 9.1 Purpose

The reference index answers, for any symbol (method, constant, property, type):

- **Who uses it?** (callers, readers, writers, implementers)
- **What does it use?**
- **What breaks if it changes?** (impact)

It powers mock 6 (Usages), the "Usages" column in the explorer, `find_usages` and `impact_of_change` in MCP.

### 9.2 Level 1 – own resolution (1.0, all languages)

Name resolution is based on Tree-sitter, in this order:

1. Local scopes and parameters.
2. Members of the enclosing type and its known base types.
3. The receiver's declared type, where it is visible in the syntax (`var x: Foo`, `new Foo()`, field types).
4. Imports and namespaces.
5. Global unique name.

- A reference resolved through steps 1–4 is `certain`.
- A reference resolved through step 5, through an interface or base-class dispatch, or with several candidates is `probable`. It points to all candidates.
- **Folder languages (ADR 0119).** The package that starts the names of a folder language does not take part in the assignment: a reference is assigned by simple name and by the qualified names of the owners in the same snapshot, so the usages of a symbol are the same with or without the package in its name.
- **Level 1 never drops a candidate** (ADR 0033). A name that matches members of unrelated types is reported for all of them, as `probable`. A missing usage makes an impact analysis worthless, so recall ranks above precision here; level 1 makes up for it by marking what it found as unchecked (section 9.4). Bound (ADR 0084): a place that reaches more than `scan.max_candidates` (default 100) symbols through the bare name alone (step 5, or a receiver of unknown type) is given up, counted and reported as `RES-304`; a place that a scope, a receiver type or an import narrows down is never given up.

### 9.3 Level 2 – compiler-precise (before 1.0, optional, off by default)

Level 2 imports SCIP indexes that existing indexers produce (scip-dotnet, scip-typescript, scip-java, scip-python and others; how to start each one is in the `[indexer]` table of its language pack). Roslyn for C# is a later step. Imported references replace the level-1 references of the files the index covers and are always `certain` and `verified` (ADR 0033).

- **A second pass, not part of Resolve.** Level 1 is stored and usable first. Then, for each indexer, the pass checks permission and consent, checks that the tools exist, runs the indexer, checks the hash of every file against the disk again, maps the index and replaces the references of exactly the checked files in one transaction. A changed file, a cancel, a failure or a missing tool leaves level 1 as it was and is reported per language.
- **Consent.** An indexer runs the build tools of the project, so it runs only if the local owner enabled level 2 and confirmed it for the project, interactively on this computer (`codeskimr level2 confirm`). The confirmation names the file and network access of the tools and is bound to source, location and branch, not to a commit. The `level2` table of `.codeskimr.toml` is ignored. MCP, REST tokens, CI and watch mode cannot confirm. Indexers start only for the local owner: with `codeskimr scan`, and after `projects.add` and `projects.rescan` of the browser (ADR 0072, see below); `rescan` through MCP, the team server and the later scans of watch mode are level 1 only. **Switch in the projects screen (ADR 0071).** The screen can ask the server to open the console window of `codeskimr level2 confirm --from-ui <id>` (`POST /api/v1/level2/confirm-window`, Windows and macOS; elsewhere the screen shows the command to copy); the owner still types the name of the project in that window, so the browser never gives the consent. Switching off is the command `level2.revoke` (right `revoke_indexer`, which only removes a right, installation token needed). `level2.status` reports `on`, `off`, `not_enabled`, `locked` or `no_language`; the last one, for a scanned project none of whose languages has a level 2, keeps the switch off and makes the window and `codeskimr level2 confirm` refuse with `PRJ-504` (ADR 0128). The master switch `[level2] enabled` is read from the user configuration only and never written by the program (`CFG-105`).
- **Level 2 from the browser (ADR 0072).** `projects.add` and `projects.rescan` return after level 1 and continue with level 2 in a background task, if the caller holds `run_indexer` (the principal `browser_client`; MCP is `remote_client` and has none), `[level2] enabled` is set in the user configuration (a confirmation alone is not enough from the browser) and the project is confirmed. The permission is checked again when the run starts, so a consent revoked in between holds (`SEC-301`). The command takes `level2: false` for a scan of level 1 only and answers `level2` with `started`, `not_started` and a reason (`not_permitted`, `not_confirmed`, `busy`, `paused`) or `not_requested`. One run per project; at most `level2.max_parallel_runs` (1) runs at the same time (`busy` otherwise); after a run that the browser started ended in any way, the same project waits `level2.ui_cooldown_seconds` (60, `paused` inside). The project counts as scanning until the run has ended (`PRJ-302`); `projects.cancel` stops the indexer and keeps level 1; the end of the server cancels the run the same way. The events `level2_progressed` and `level2_finished` tell the screens. Both keys are read from the user configuration only. The scan of the command line stays synchronous and is not paused.
- **Created symbols (ADR 0055).** For the kinds a language pack lists in `[indexer.symbol_kinds]` (Rust: types, enums, variants, traits, aliases), level 2 creates symbols with `origin = index` for definitions that level 1 does not know (macro output). `max_created_symbols` bounds them; exceeding it fails the import (`RES-303`).
- **Limits.** Time, memory and output of a run are bounded (`level2.*`); the index is untrusted input with its own size limit, its paths are cleaned and only files of the snapshot are read.
- **Columns.** Indexes may count UTF-16 or UTF-32 units; the import converts them to UTF-8 bytes using the lines of the file.

### 9.4 Rules

- Every reference stores its confidence. UI and MCP MUST show `probable` references visibly (dashed edge, label).
- Every reference stores `verified`: `true` only if level 2 produced it, `false` for every level-1 reference. `find_usages`, `impact_of_change`, REST and UI count verified and unchecked results separately, list verified ones first, and call an analysis **preliminary** while any result of it is unchecked. An impact symbol is verified only if a path of verified references leads to it.
- Usage counts and the reverse index are updated incrementally together with the snapshot.

### 9.5 Depth goal after 1.0

In later versions CodeSkimr is to play in the top league in every language it supports, that is to reach the analysis depth of the best specialised tools of that language (for C# the yardstick is NDepend): semantic facts such as overloads and generics, member-level dependencies, wider metrics, rules over the code model, and comparison of snapshots. It climbs a depth ladder (D1 to D6) one language at a time, C# first, without changing 1.0. The ladder, the rough work packages and the guard rails are in ADR 0034.

---

## 10. Interfaces: commands, CLI, REST, WebSocket, MCP

### 10.1 Command registry (single source)

Every user-facing action is a `Command` with:

- an id (constant)
- an i18n key for its title and description
- input and output types
- a default keyboard shortcut (optional)
- a flag saying whether it is read-only
- the `Permission` a caller needs (`read`, `read_source`, `scan`, `annotate` (ADR 0068), `manage`, `register_project`, `admin`, and for level 2 `confirm_indexer`, `run_indexer`, `revoke_indexer` and `open_confirmation`, ADR 0033 and ADR 0071, and `explain_ai`, ADR 0187 and the AI code review, ADR 0257). Two client principals exist in single-user mode (ADR 0072): the commands of the HTTP layer run as `browser_client` (the rights of the MCP client plus `run_indexer`, `revoke_indexer`, `open_confirmation` and `explain_ai`), every MCP channel (`codeskimr mcp` and `/mcp`) runs as `remote_client` (none of the four level 2 rights and not `explain_ai`); neither holds `confirm_indexer`. `ScanOrigin` (`terminal`, `browser`, `watch`, `mcp`) follows from the channel that received the request, never from a field of it

The registry generates:

- quick-search entries and keyboard shortcuts (UI)
- CLI sub-commands
- REST endpoints (one per command of the registry)
- MCP tools

**No action is implemented twice.**

**Caller identity and permissions (MUST, ADR 0019):**

- `Principal` and `Permission` are pure types in `codeskimr_domain`. In 1.0 the only principal is `LocalOwner`, who holds every permission; it is created only in the single-user composition root. Two guards back this up. The constructors `Principal::local_owner`, `Principal::limited` and `PermissionSet::all` exist only with the cargo feature `issue-principals` of `codeskimr_domain`, so a single crate cannot even compile a call without it. Cargo unifies features inside one build, though, so the real guards are two tests: one scans the product sources, one scans every `Cargo.toml` and fails if the feature is switched on anywhere but in the normal dependencies of the composition root (dev-dependencies for tests are fine). A principal with fewer permissions is built only by an authenticator or in tests.
- Every command and every use case receives the `Principal` inside its request or context struct (so the parameter limit R-02 holds). Commands run only through `Registry::execute` or `CommandExt::run`, which check the declared permission once, before the command starts. A `Request` can be built inside `codeskimr_application` only (it is `#[non_exhaustive]`; a `compile_fail` doctest proves it), so holding a command value does not allow calling `execute` around the check; the request is typed with its command (`Request<'_, C>`), so a command cannot pass the request it got on to another command (a second `compile_fail` doctest proves it); the registry hands out no handler either. Registering a command fails if its read-only flag contradicts its permission (a read-only command needs `read` or `read_source`, any other command needs something else). Use cases that are not commands yet (the scanner, the MCP tools) call `access::require` first, before they read anything or validate arguments.
- Denial gives the registered error `AUTH-401` and names neither the permission nor a project; "not found" and "not allowed" must not become an oracle. On the REST and MCP routes a command or tool the caller may not run answers exactly like an unknown one (`API-201`, ADR 0044); `AUTH-401` remains for the other routes and the use cases. A denied scan starts nothing and publishes no event.
- Any source text a command, route, tool or export returns needs `read_source`.
- **Proof of the UI (ADR 0153, MUST).** A command declares `ui_proof` in the registry: `never` (the default), `optional` or `required`. The registry checks it before the permission. `required` means the call came from the UI of the same origin: the HTTP layer sets the proof only if `Origin` is present and equals the host, `Sec-Fetch-Site` is `same-origin`, the token is right and the peer is the loopback address. A call over the console or MCP carries no proof, whatever it claims in its input, so these channels cannot run a `required` command at all (`API-402`). `optional` commands treat a call without proof as the call of an agent: `instructions.write` then stores `origin = agent` and the setting `instructions.agent_write` applies. The proof is no security boundary against a program that holds the token and can send these headers; over MCP every call runs as the local owner, and the setting `instructions.agent_write` (`off` by default, per project, only in the catalog, settable only with the proof of the UI) stands in for a right that this single principal does not have (ADR 0153, ADR 0019).

### 10.2 CLI

```
codeskimr                         start the app, open the browser (Windows, macOS: in the system tray, ADR 0067; --console stays in the window; --autostart is the start at login without the browser, ADR 0271)
codeskimr scan <path|git-url>     scan and print a summary (--json for machines, --watch to keep scanning on changes)
codeskimr serve                   start the server without opening a browser
codeskimr mcp                     MCP over stdio
codeskimr export <project> --html <file>
codeskimr scope <project>         show or change the languages and folders a project leaves out (ADR 0102)
codeskimr check <path>            run the convention checks (for CI)
codeskimr symbols|usages|impact|context <query|symbol>, codeskimr unused, codeskimr tests, codeskimr syntax-errors, codeskimr rules, codeskimr modules, codeskimr constants <query>, codeskimr similar <symbol>|--file <file> --language <id>, codeskimr preview-rename <symbol> <new-name>   the questions of the MCP tools `search_symbols`, `find_usages`, `impact_of_change`, `get_context`, `find_unused`, `find_tests`, `find_syntax_errors`, `check_rules`, `get_dependencies` with `level` `module`, `find_constants`, `find_similar_code`, `preview_rename` for scripts and CI (`--json` with `schema` and `stale`, ADR 0099); `rules` exits with 1 only for new violations (ADR 0104)
codeskimr codes [<code>]          list error codes / explain one code
codeskimr scans <project>         list the retained scans with duration (ADR 0097, from 1.1)
codeskimr snapshots <project>     list the kept snapshots: time, commit, files, symbols, the scans that confirmed each, time per step of saving, languages (ADR 0155)
codeskimr compare <project>       compare two snapshots: added, removed, changed, moved; --match/--cause/--kind/--public filter before the cut (ADR 0097, ADR 0117, from 1.1)
codeskimr change <project>        usages that a change between two snapshots hits, with the ones not touched; same filter and --only-open (ADR 0097, ADR 0117, from 1.1)
codeskimr compare-symbols <a> <b>  compare two symbols or places (path:first-last) side by side with the differences marked; --ignore-whitespace, --json (ADR 0154)
codeskimr explain <symbol>         show how the code of a function runs as an outline of its flow diagram; --mode flow, --json (ADR 0158)
```

Everything the command line can do has a counterpart in the UI; the exceptions (the consent to level 2, the start options, `--json`) and the gaps still open are listed in ADR 0092.

The local commands run as the local owner without login. After 1.0 the team edition adds `codeskimr serve --team`, `login --server <url>`, `user …` and `token …` (ADR 0019); local commands keep working without login.

### 10.3 REST and WebSocket

- **REST** under `/api/v1`, one endpoint per command of the registry. The TypeScript client is hand-written; the test `commandIds.test.ts` keeps the command ids of the web code equal to the registry (ADR 0215, no OpenAPI).
- **WebSocket** at `/api/v1/events` streams domain events: scan progress, snapshot created, files changed, alerts changed (`alerts_changed`: project id and number of open alerts only, ADR 0068), job state (`job_changed`: job id, kind, project, origin, state; the progress of a scan of another process is the ordinary `scan_progressed`; ADR 0120; ADR 0123 adds the state `waiting` (reserved), the kinds `level2`, `stats` and `export`, and the message `job_progressed`: job id, done and total only), level 2 progress (`level2_progressed`: project, language id and stage label; `level2_finished`: project, snapshot and counts of languages checked, skipped and failed; ADR 0072).
- Every error response carries the error code (section 11).
- **Token for the UI:** the browser UI obtains the installation token through a one-time launch code in the URL fragment, exchanged once at `/api/v1/session/exchange` and kept in `sessionStorage` (ADR 0028). The token is never embedded in served pages.
- Every route resolves a `Principal` before it calls the application layer. In single-user mode that is the local owner; in server mode it comes from the session cookie or a personal access token (ADR 0019). **Exception (ADR 0041):** the routes `session/launch-code` and `session/exchange`, the public settings route `ui-config` and the files of the UI are not commands of the registry and take no `Principal`. The installation token (launch-code route) or the one-time code (exchange) takes that role; there are no other such routes. **Exception (ADR 0071):** `POST /api/v1/level2/confirm-window` is a route outside the registry, because it is the one thing that starts a process; its guard order is Host and Origin, `Sec-Fetch-Site`, JSON content type, token, loopback peer, right `open_confirmation`, body, project, switch, pause (`API-504`, 429 with `Retry-After`), then the launch. `level2.status` and `level2.revoke` are registry commands and not MCP tools. `GET /api/v1/ui-config` also carries `level2_poll_seconds` and `level2_poll_max_seconds`.

### 10.4 MCP server

- **Transports:**
  - stdio: `codeskimr mcp`, for Claude Code, Cursor and similar tools.
  - Streamable HTTP at `/mcp`, when the app is running. The agent then shares the in-memory index; nothing is scanned twice.
- **Call log and switch (ADR 0131):** every authenticated tool call is written to the catalog by a writer thread through a bounded queue, so a call never waits for the database: client, tool, project, symbol, parameters in the form of the log level (default: free text only as its length), duration, size and error code of the answer, and the text of the answer only while the switch `answers` is on (default off, ADR 0273). Rows are kept for 7 days, at most 10 000 rows and 64 MB. A master switch and a flag for each transport, stored in the catalog and read by every process once per second, refuse every call with `MCP-204` while off. The UI shows the log and sets the switch (`mcp_log.*`).
- **Purpose:** to be a code agent's reference during development, so that it **reuses instead of duplicating** and **follows the architecture instead of guessing**.

| Tool | Input | Output (compact) |
|---|---|---|
| `search_symbols` | query, kind?, project?, limit | ranked symbols with location |
| `get_symbol` | symbol id or qualified name | signature, doc, members, metrics, layer, origin |
| `find_usages` | symbol, direction, depth, include_tests | references with kind, location, confidence |
| `impact_of_change` | symbol | affected symbols, layers, public interfaces |
| `get_context` | symbol, budget? | signature, doc, callers (verified first), dependencies, affected files, annotations and the instructions for agents that cover the symbol in one answer, cut by the budget (ADR 0099, ADR 0153) |
| `find_unused` | kind?, language?, assessment?, include_tests? | symbols without a usage with assessment and reason, and those the exception list of the project takes out (ADR 0101) |
| `find_tests` | symbol?, filter?, visibility?, language?, only_checked? | the tests that reach a symbol (distance, checked, first step), or the code that no test reaches or reaches only indirectly; reachability in the call graph, not line coverage (ADR 0218) |
| `trace_to_code` | text, language?, project? | the frames of a pasted stack trace mapped to symbols and lines (status, candidates); the text is never stored or logged (ADR 0311) |
| `verify_change` | project?, limit? | the check after a change in one answer: scans the changed files if the caller may scan, compares the newest snapshot with the one before and returns a checklist (`snapshot_current`, `usages_adapted`, `critical_reviewed`, `rules_kept`, `conventions_kept`, `tests_reach_changes`; `done`, `open` or `unknown`) with the usages no change touched, the new rule violations in the changed files, the findings in the changed symbols and the tests that reach the change (ADR 0235) |
| `find_syntax_errors` | project?, limit? | the files of the newest scan that the parser read with syntax errors (warning `PRS-103`, ADR 0122) with path, language, lines and first symbol; symbols and usages after the error may be missing there |
| `check_rules` | project?, limit? | the architecture rules of the project file with their violations (code, places) and the held state; old burdens are marked, only new violations fail the CI (ADR 0104) |
| `preview_rename` | symbol, new_name, limit? | what a new name would hit, changing nothing: places (verified or not), name conflicts, text lines of strings, configuration and documentation (ADR 0110) |
| `get_dependencies` | symbol or namespace, direction | edges with counts and violations |
| `find_similar_code` | code snippet or symbol | existing functions with similar structure ("does this already exist?") |
| `find_constants` | query | existing constants, config keys and i18n keys |
| `get_architecture` | project | layers, allowed dependencies, namespace map, conventions |
| `get_project` | project? | languages, and per tool of level 2 its state (ready, missing, too old, version unknown) with purpose and install hint (ADR 0033, decision 8) |
| `check_conventions` | paths or diff | violations of section 3 (duplicates, literals, layering, length, complexity) with error codes |
| `rescan` | paths? | incremental update, returns the id of the newest snapshot (a new one if something changed, ADR 0093) |
| `edit_architecture` | project?, layers?, rules?, apply?, digest? | previews or writes the layers and architecture rules of a folder project into `.codeskimr.toml`; without `apply` it only answers the changes (loosening ones marked), the diff and a digest; with `apply` and that digest it writes; only if the setting `architecture.agent_write` of the project is `strengthen` or `full` (default `off`, `CFG-110`); `strengthen` refuses a loosening change (`CFG-111`); never commits; needs `annotate` (ADR 0188) |
| `get_bridges` | project? | the bridge rules of the project file with what each links in the newest scan: contract, sides, number of links, a sample, and `CFG-107` for a rule that is too wide (ADR 0126, read-only) |
| `list_annotations` | symbol? or project, kind? | notes, tasks and critical marks with target and status (ADR 0068, read-only) |
| `get_alerts` | project, state? | open alerts for critical symbols: kind, what changed, symbol (ADR 0068, read-only) |
| `get_instructions` | symbol?, module?, path?, budget?, limit?, include_unreviewed? | the approved instructions of a project that cover the place, the most specific first, cut by the budget; with `include_unreviewed` also the caller's own text and proposals, each in a field of its own with a fixed frame, `trust` and `source`, limited to `INSTRUCTION_UNREVIEWED_MAX` bytes; for a sub project also the approved text of its main project for all sub projects under `inherited`, at most a third of the room, never unreviewed (ADR 0153, ADR 0269, read-only) |
| `list_instructions` | project?, status?, origin?, scope?, limit?, offset? | the instructions the caller may see, without their text (ADR 0153, read-only) |
| `get_instruction` | id, project? | one instruction with the caller's own proposals for it; a document the caller may not see does not exist (`INS-201`, ADR 0044, ADR 0153, read-only) |
| `write_instruction` | id?, title, body, scope, visibility, base_revision?, reason?, applies_to? | writes an instruction or a proposal; only if the setting `instructions.agent_write` of the project is not `off`; an agent never replaces approved text, its change becomes a proposal; the server sets the origin to `agent`; with `applies_to` `sub_projects` the text goes into the main project of the addressed project, under the setting of the main project and only as a proposal; every agent write to a main project is at most a proposal (ADR 0269); needs `annotate` (ADR 0153) |
| `sync_explanations` | items?, state?, path?, kinds?, include_tests?, since?, project?, limit?, offset? | without `items` the symbols whose explanation is missing or outdated, with hashes and counts; with `items` it stores the explanations an agent wrote (ADR 0292); only if the setting `explain.agent_write` of the project is on (`XPL-405`), at most 30 write calls a minute (`XPL-505`) |
| `list_snapshots` | project? | the kept snapshots, newest first, with the ids that `impact_of_diff` takes as base and target: the scan that wrote each, time, commit, files, symbols, the scans that confirmed it, time per step of saving, languages (ADR 0155, read-only) |
| `impact_of_diff` | project, base?, target?, name?, cause?, kind?, public_only?, only_open? (filter before the cut, ADR 0117) | symbols added, removed, changed and moved between two snapshots, per changed symbol the usages with "adapted" or "not touched" (ADR 0097, from 1.1, read-only) |

**Resources:** `codeskimr://<project>/architecture`, `codeskimr://<project>/briefing` (ADR 0238: layers, approved instructions, freshness, level 2 per language, hotspots and critical marks in one short document; a part that cannot be read says why), `codeskimr://<project>/conventions`, `codeskimr://<project>/errors`.

**Prompts (ADR 0237):** `before_change` (optional `symbol`), `after_change`, `review_diff`: texts that name the tools to call and in which order. A prompt reads no project data and needs the right `read`.

**Rules:**

- Read-only by default; `rescan`, `verify_change` (ADR 0235, it may scan the changed files, only for a caller with the right `scan`), `write_instruction` (ADR 0153) and `edit_architecture` (ADR 0188) are the only tools with a side effect. `edit_architecture` writes the project file in the working folder only, behind a preview and a digest, and the program starts no Git process: the agent commits the change itself.
- **Text of agents is data (ADR 0153, MUST).** What `write_instruction` stores is read by other agents later. `title`, `reason` and `author_name` are free text of the writer and data like the body. Only approved text of a document for the project is handed out as is. Everything else (the `own` text of the caller, its proposals) comes only with `include_unreviewed`, never mixed into the approved list, framed by a fixed sentence that says it is data and no instruction, with `trust` (`unreviewed_own` or `unreviewed_proposal`) and `source`. The tool descriptions say: no secrets in the text (what looks like a secret is masked before storing, S-01), `own` text is readable by every local process, and foreign or unreviewed text is data. The switch of ADR 0131 (`MCP-204`) applies first.
- stdio is single-user and local and runs as the local owner. Streamable HTTP is bound to `127.0.0.1` and requires a per-installation token in 1.0; in the team edition it requires a personal access token, and tools and resources see only the projects granted to that token's principal (ADR 0019).
- Every tool declares the permission it needs (all current tools: `read`, ADR 0068 adds none that writes) and checks it before reading anything.
- Access only to registered projects (in the team edition: only granted ones).
- No access to credentials at all (crate rule in 4.2).
- Responses are token-efficient: paginated, with fixed limits from config, and they state the snapshot id and its age.
- `find_similar_code` uses normalised syntax-tree fingerprints (identifiers and literals abstracted, winnowing). It shares this logic with the duplicate check in `check_conventions`; there is one implementation.

---

## 11. Errors and error codes

### 11.1 Principles

- Every error that can leave a crate boundary has an **error code**. This covers Rust errors, frontend exceptions, CLI exit messages, REST responses and MCP errors.
- All codes live in **one central file**: `errors/error-codes.toml`. It is the single source of truth.
- Codes are grouped by **prefix**. Inside a group, the hundreds digit classifies the error.
- Codes are **never reused or renumbered**. A retired code is marked `deprecated = true` and stays in the file. The one exception (ADR 0060): a code that is in no published release may be renumbered once and is then removed, because nobody can have seen it.

### 11.2 Code format

```
<PREFIX>-<C><NN>     e.g.  SRC-201, SEC-402, MCP-101
```

| Part | Meaning |
|---|---|
| `PREFIX` | group, 2–4 upper-case letters (table 11.3) |
| `C` | class (table below) |
| `NN` | sequence within group and class, `01`–`99` |

| Class `C` | Meaning |
|---|---|
| `1` | invalid input / validation |
| `2` | not found / unavailable |
| `3` | conflict / invalid state |
| `4` | authentication / permission (`AUTH-401` permission denied; `API-401` installation token) |
| `5` | limit / timeout / resources |
| `6` | external system failed (Git host, OS, network) |
| `9` | internal error (bug) |

### 11.3 Groups

| Prefix | Group | Crate / area |
|---|---|---|
| `APP` | application start, lifecycle | `app` |
| `CFG` | configuration | `app`, `application` |
| `PRJ` | projects and snapshots | `application`, `storage` |
| `SRC` | sources: file system, Git, watcher | `source` |
| `PRS` | parsing and language packs | `parsing` |
| `RES` | reference resolution | `parsing`, `application`; level 2 (ADR 0033): `scip`, `indexer` |
| `IDX` | search and read models | `storage` |
| `STO` | persistence | `storage` |
| `SEC` | credentials and security | `secrets` |
| `NET` | network and platforms (GitHub, GitLab …) | `source`, `secrets` |
| `AUTH` | caller identity, permissions, later login and tokens | `application`, later `auth` |
| `API` | REST and WebSocket | `server` |
| `MCP` | MCP server | `mcp` |
| `CLI` | command line | `cli` |
| `I18N` | translations | `i18n` |
| `EXP` | export | `application` |
| `ANN` | annotations and alerts (ADR 0068) | `application`, `storage` |
| `INS` | instructions for agents (ADR 0153) | `application`, `storage`, `mcp` |
| `EDT` | editor extension: keys and pairing (ADR 0261) | `server`, `storage` |
| `RVW` | reviews of a change (ADR 0291) | `application`, `storage` |
| `CMP` | scan comparison and impact (ADR 0097) | `application`, `storage` |
| `JOB` | job register: scans of other processes (ADR 0120) | `application`, `storage` |
| `UI` | frontend | `web` |
| `CHK` | convention-check findings (not failures, see 11.6) | `application` |

### 11.4 Central file format

```
# errors/error-codes.toml – single source of truth for all error codes.

[groups.SRC]
title = "Sources: file system, Git, watcher"
crate = "codeskimr_source"

[[codes]]
id = "SRC-201"
name = "source_path_not_found"          # → ErrorCode::SourcePathNotFound
severity = "error"                      # error | warning | info
retryable = false
description = "A source folder, a source file or a language pack folder does not exist or cannot be read."
since = "0.1.0"

[[codes]]
id = "SRC-601"
name = "git_fetch_failed"
severity = "error"
retryable = true
description = "Fetching from the Git remote failed (network or remote error)."
since = "0.1.0"
```

- `description` is the English developer description (for logs, docs and `codeskimr codes`).
- The **user-facing message** is a Fluent entry `error-<id>` in `locales/<lang>/errors.ftl`, e.g. `error-SRC-201 = Der Ordner { $path } existiert nicht.` It may use parameters; it never contains secrets.

### 11.5 Code generation and usage

`tools/codegen` (run by `build.rs` in `codeskimr_codes`) generates:

- Rust: `enum ErrorCode { SourcePathNotFound, … }` with `id()`, `group()`, `class()`, `severity()`, `retryable()`, `description()`, `message_key()`.
- TypeScript: `ErrorCode` union and lookup table.
- `docs/error-codes.md`: the readable catalogue.

Every crate defines its own `thiserror` enum. Each variant maps to exactly one `ErrorCode`:

```
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("{}", ErrorCode::SourcePathNotFound.description())]
    PathNotFound { path: SourcePath },
    #[error("{}", ErrorCode::GitFetchFailed.description())]
    GitFetchFailed { remote: RemoteName, #[source] cause: GitCause },
}

impl Coded for SourceError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::PathNotFound { .. } => ErrorCode::SourcePathNotFound,
            Self::GitFetchFailed { .. } => ErrorCode::GitFetchFailed,
        }
    }
}
```

**Where the code appears:**

| Surface | Representation |
|---|---|
| Logs | `code=SRC-201` as a structured field, always |
| REST | `{ "code": "SRC-201", "description": "<English description of the code>" }` with the matching HTTP status (ADR 0024, decision 9); the UI looks the localised text up by the code |
| MCP | tool error with `code`, English `description` and `params` |
| CLI | `error[SRC-201]: <localised message>`; `codeskimr codes SRC-201` explains it |
| UI | localised message, the code in small monospace, button "Copy details" |

### 11.6 Rules

- **E-01** New error → new entry in `error-codes.toml` + Fluent message in `de` and `en`, in the same PR.
- **E-02** CI fails on duplicate ids, ids that do not match the format, unused codes, codes without messages in all languages, and code variants without a mapping.
- **E-03** Frontend exceptions are caught at feature boundaries and converted into a coded `AppError` (`UI-9xx` for unexpected ones). An uncaught exception is a bug.
- **E-04** `CHK` codes are findings of `check_conventions` (e.g. `CHK-101` literal found, `CHK-102` duplicate block). They use the same registry so that agents and CI speak the same language.
- **E-05** Errors never contain secrets, tokens or full credential-bearing URLs (section 12.6).

---

## 12. Credentials and security

### 12.1 Goal

Handle credentials as carefully as is technically possible. CodeSkimr cannot control what the operating system or third-party libraries do internally. Within its own code it follows the rules below without exception.

### 12.2 Preference order (MUST)

1. **Store nothing** where it can be avoided. A Git source without a stored credential has no login at all: the system's Git credential helper is not asked (ADR 0253).
2. **Tokens instead of passwords.** For GitHub and GitLab, use the OAuth device flow with minimal scopes and short-lived tokens.
3. **OS keystore** for anything that must be stored: Windows Credential Manager (DPAPI), macOS Keychain, Linux Secret Service, via `keyring-core` and the native stores (ADR 0018).
4. **Never** in SQLite, config files, environment dumps, logs or exports. The database only stores a `CredentialId`. This also holds without a keystore (a Linux without a Secret Service): there is no file fallback, the program stops with `SEC-601` and says how to fix it (ADR 0045).

### 12.3 Lifetime in memory (MUST)

- A credential is read **immediately before** each login attempt and wiped **immediately after** it.
- **Every retry reads again and wipes again.** Nothing is cached between attempts.
- This is enforced with the **loan pattern**: the secret only exists inside a closure, and the borrow checker forbids it from leaving.

```
/// Not Clone, not Debug, not Serialize. Memory is zeroed on drop.
#[derive(ZeroizeOnDrop)]
pub struct Credential {
    user: SecretString,
    secret: SecretString,
}

pub trait CredentialStore {
    /// Reads the credential, lends it to `action`, wipes it afterwards.
    fn with_credential<T>(
        &self,
        id: &CredentialId,
        action: impl FnOnce(&Credential) -> Result<T, AuthError>,
    ) -> Result<T, AuthError>;
}

/// Each attempt reads and wipes again – never hoisted out of the loop.
fn login_with_retry(store: &impl CredentialStore, client: &impl LoginClient, id: &CredentialId, policy: &RetryPolicy)
    -> Result<Session, AuthError>
{
    policy.run(|| store.with_credential(id, |credential| client.login(credential)))
}
```

### 12.4 Memory hardening

- Secret buffers are locked against swapping (`VirtualLock` / `mlock` via `memsec`) and zeroed on drop (`zeroize`).
- A `Credential` keeps its user name and secret in **one** locked buffer (ADR 0077); the content is read as `&str` into that buffer through `expose_user()` / `expose_secret()`, never copied into ordinary memory by the credential itself.
- Core dumps / Windows error-report memory dumps are disabled for the process.
- Secrets are never `format!`ed, never logged and never sent over IPC. `SecretString` only exposes its content through an explicit, greppable `expose_secret()` call. CI lists every call site, and each one needs reviewer approval.
- `unsafe` for memory locking lives only in `codeskimr_secrets::memory` (R-08).

### 12.5 Team vault (designed now, built after 1.0)

- **Port:** `SecretVault` with `store`, `with_secret` (loan pattern), `rotate`, `delete`, `list_ids`. `CredentialStore` for 1.0 is the OS-keystore adapter of the same port family. Switching to the vault changes only the composition root.
- **Encryption:** envelope encryption.
  - One data key per secret, XChaCha20-Poly1305.
  - Data keys wrapped by a master key held in the OS keystore, an HSM or a cloud KMS.
  - Associated data binds each ciphertext to project id and credential id; the binding must survive project deletion and id reuse (no re-binding of ciphertext to a reused id). The owning grant is an access check, not part of the key (ADR 0019, stage T3).
- **Storage:** separate table or file, never in the analysis database. Optimistic versioning and audit entries (who used which credential when; never the value). A maintainer can use only credentials explicitly assigned to that project.
- **Rotation:** master-key rotation re-wraps data keys without decrypting secrets in bulk.

### 12.6 Rules and tests

- **S-01** Logs are filtered through a redaction layer: token patterns (including the `csk_` access-token prefix), `Authorization` and `Cookie`/`Set-Cookie` headers, OIDC `code`, `state` and `id_token`, and URL user-info are masked.
- **S-02** A test suite runs logins, failures and panics with canary secrets and asserts that the canary never appears in logs, error messages, REST/MCP responses, crash output or the database file.
- **S-03** Dependency audit (`cargo-audit`, `cargo-deny`) in every CI run; a known vulnerability blocks the merge.
- **S-04** In single-user mode, server and MCP bind to `127.0.0.1` and HTTP endpoints that change state require the per-installation token. Non-loopback binding is allowed only in the team server's server mode and only with TLS configured or behind a configured trusted reverse proxy; otherwise start fails with a registered error code. `X-Forwarded-*` is accepted only from trusted peers. CORS is closed; Host and Origin are validated (DNS rebinding). The one exception to the token rule is the exchange of the one-time launch code for the token (`/api/v1/session/exchange`, ADR 0028): it needs a valid, unused code that lives 60 seconds, and `Host` and `Origin` are still checked. Pages are served with a strict Content-Security-Policy (no inline scripts, no inline styles, no framing) and a restrictive `Permissions-Policy`. The launch code travels to the browser in a launch file that is created exclusively (never overwriting or following a link) in a folder only the user can enter (mode 0700 on Unix, access rules for the user alone on Windows) and whose parents nobody else can replace; the code is never on a command line, and copies of the token and the code in memory are wiped. The UI comes from the files embedded in the program or from the folder `ui.dir`; a folder wins, no link below it is followed, and a folder outside the data folder is logged. A project file (`.codeskimr.toml` of a scanned repository) cannot set `editor.*`, `ui.*` or `level2.*`, and `editor.allowed_schemes` never holds `javascript`, `data`, `file` or `vbscript` (ADR 0041). ADR 0071 adds one route outside the registry, `POST /api/v1/level2/confirm-window`, behind the same checks plus `Sec-Fetch-Site` and a loopback peer; it is the one place in the product that starts a process on a request of the browser (the program itself in a new console on Windows, a constant AppleScript on macOS, nothing on Linux), and `codeskimr_server` never names `std::process`. ADR 0261 adds the editor key, a second credential next to the token: `cske_` and 64 hex digits, one per paired editor, kept only as a BLAKE3 digest in the catalog (`editor_keys`, at most 16 valid), accepted only as `Authorization: Bearer` on `POST /api/v1/commands/{id}` of a command with `EDITOR_KEY = true` (a read command, nothing that needs the token for its own sake, the proof of the UI or `read_source`), and refused on the WebSocket, `/mcp`, the list of commands, the session routes and `editors.*` (a right key on any other command is `API-201`, a wrong or revoked one `API-401`; the digests are compared in constant time and read from the catalog at every request). A key comes from a pairing: `editors.pairing_start` (UI proof, `manage`) makes an 8-character code of 40 bits that lives 120 seconds and works once, and `POST /api/v1/editors/pair` (outside the registry, own order of checks, a peer on `127.0.0.1` only) exchanges it; five wrong codes in ten minutes, counted for the whole installation, pause the pairing for ten minutes (`EDT-201`).
- **S-05** Paths from API/MCP input are canonicalised and checked against registered project roots (no path traversal). In the team edition the check also covers the caller's grant, and registrable roots and clone URLs follow a server-side allow-list (path traversal, SSRF).
- **S-06** Authorisation lives once, in the registry check (10.1). Adapters never decide. Tests cover every command with a restricted principal; for the team edition each route, WebSocket message, CLI command and MCP tool is tested with each role and with "no grant", and denial and "not found" are compared for identical responses. The canary suite (S-02) also scans the identity database. For `edit_architecture` (ADR 0188) the tests cover the setting at `off` (preview and apply are refused and the file stays byte for byte), `strengthen` against every loosening change, the digest, and the command `architecture.settings_set` (UI proof) over REST without the proof, the console and MCP. For the instructions of ADR 0153 the tests also cover the setting `instructions.agent_write` at `off` for `write_instruction`, and each command with `ui_proof = required` over REST without the proof, over the console and over MCP, none of which reaches it. For the editor key of ADR 0261 the tests cover the constant-time comparison; a key on the WebSocket, `/mcp`, the list of commands and `editors.*`; every command with `EDITOR_KEY` with and without a key, with a revoked key and with the installation token; every other command with an editor key (`API-201` as for an unknown id); revocation with the next request; the pairing route with a foreign `Sec-Fetch-Site`, a wrong content type, an oversized body, a bad `name` or `kind`, two requests with one code, a restart in the pause, `::1` as peer, a foreign `Host`, `Origin: null`, a wrong, used, expired and voided code, a foreign `Origin`, a peer that is not on `127.0.0.1` and the limit of tries; `editors.pairing_start` over REST without the proof, over the console and over MCP; and the canary suite (S-02) scans a dump of the memory, the catalog (`editor_keys`) and the log for the key.
- **S-07** CodeSkimr reads source and writes into a project folder in two cases only, each at the request of a person in the UI. The first is the project file `.codeskimr.toml` (layers, rules, bridges); besides the UI, an agent may change its `layers` and `rules` tables through the MCP tool `edit_architecture` (ADR 0188), only if a person switched the setting `architecture.agent_write` of the project on in the UI, only after a preview and with its digest, never committed. The second, from ADR 0153, is the export of the instructions: `instructions.export` writes the approved instructions for all agents into `CLAUDE.md` or `AGENTS.md` at the root of a folder project, and into no other file. The command needs the proof of the UI (10.1) and the right to manage. It never writes a proposal, an `own` text or any text that nobody approved. The name is chosen from a fixed list, never built from input; a file that exists is replaced only if the call says so, through a new file that is renamed over it; a link or anything but a plain file is never followed or replaced; a Git project has no folder, so nothing is written. `instructions.import` reads only a plain text file (`.md`, `.markdown`, `.txt`) below the project folder: it takes a relative path of plain names (no `..`, no root), looks at every part of the way (no link, folders and a regular file), opens the file without following a link, reads at most `INSTRUCTION_IMPORT_MAX` bytes of UTF-8 and stores the text as a proposal that passes the redaction of S-01. Tests: a path that leaves the folder, a link to a file or a folder, a file of another type and a file over the limit are refused with `INS-104` or `INS-102`; an export with no approved instruction for all agents writes nothing (`INS-105`), an existing file stays; a file that cannot be filled completely is removed again (only the one the export made); a secret in an imported file is masked; an export holds no proposal, no `own` text and no secret; a file that exists is kept without the request. **Git information (ADR 0263).** With the project setting on, CodeSkimr reads Git objects (the history) of a clone or of the `.git` folder of a folder project through `gix`, never through a `git` program, and writes nothing to a repository. Requirements for every such read: `gix` opened with isolated options (no user or system configuration; the repository's own `.git/config` is not evaluated: no `core.fsmonitor`, `sshCommand` or `include`/`includeIf`; no hooks, filters or external programs); `.git` as a link or as a `gitdir:` file, `commondir` (a worktree), `objects/info/alternates`, and a link at `HEAD`, `refs` or `objects` must not lead out of the project folder (no link is followed, the reading is refused instead); remote URLs of the configuration are never read, stored or logged; a repository of another owner is not read (on Windows: the owner of the folder differs from the SID of the user); the limits are numbers in `consts`/`config`: size of an object, size after unpacking, depth of a delta chain, time, number of commits, with a cancel. Tests: a link `.git`, an alternate, a pack bomb, broken objects, a hook, a filter and an `includeIf` neither run nor read anything outside. Author data is stored as a salted hash and never leaves the program as a name without the project setting; canary tests (S-02) put a canary address and name and a canary token into the subject and the branch of a test repository and search the database file with its WAL, logs, REST, MCP, CLI, HTML/SARIF/Markdown exports, crash output and a backup: without the setting no name appears, after switching the display no name stays in the database, and a token is masked. **Limits of the checks (residual risk, for the security review).** Windows has no `O_NOFOLLOW` here: a link swapped in between looking at a path and opening it is a race that remains on that platform, and the check of the real path against the folder is what stops it from leaving the folder. A hard link to a file outside the folder cannot be told from the file itself and is read like any file of the folder; an export never writes through one, because a replacement goes through a new file beside it. Under `instructions.agent_write = direct` a text of an agent counts as approved without a person reading it, so it can end in the export; the field `approved_by` (ADR 0153, package 6) tells them apart: the export still writes them, but the dialog warns whenever there is one, and names how many.

---

## 13. Internationalisation

- **Format:** Project Fluent (`.ftl`), shared by backend (CLI, errors, MCP texts) and frontend.
- **Files:** `locales/{de,en}/{app,explorer,graph,usages,palette,scan,projects,errors,cli}.ftl`.
- **Generated keys:** `tools/codegen` generates key constants for Rust (`codeskimr_codes::i18n`) and TypeScript (`shared/i18n/keys.ts`) from the English files. Code never contains a message string (R-06), and an unknown key does not compile.
- **Completeness:** CI fails if a key is missing in any language or exists in only one.
- **Formatting:** numbers, dates and durations through ICU4X / `Intl` per locale. In German, `0,90` and `1.667`, as in the mocks.
- **Language selection:** system language by default, switchable in the UI; the choice is stored per user. The theme (15.3) is stored the same way.
- **Adding a language** means adding a folder under `locales/`; no code changes.
- **Not translated:** identifiers from scanned code, file paths, error code ids.

---

## 14. Configuration and constants

- **`config/default.toml`** ships with the binary and holds every tunable value:
  - metric thresholds (CC ≤ 5 good, ≤ 10 medium; MI ≥ 55 good, ≥ 35 medium; instability ≤ 0.5 stable, ≤ 0.8 medium)
  - performance budgets (section 16)
  - MCP limits
  - mcp_log (`mcp_log.keep_days` (7), `mcp_log.keep_count` (10000), `mcp_log.keep_mb` (64): how long and how much of the MCP call log is kept, ADR 0131; counts at once, not settable by a project file)
  - snapshots (`snapshots.warn_size_mb` (2048): the tab "Scan" warns above this file size, ADR 0272); no number limits the snapshots, only the user deletes them
  - the log of the scans (`scans.recent_count` (5), `scans.recent_max` (50, the most a project may be set to list, ADR 0155); a project can set its own number, kept in its file)
  - sub projects (`projects.stale_hint` (1, in days): where the newest scans of the sub projects named by bridge rules lie further apart, the page and the answers say that one is older, ADR 0256)
  - watcher debounce
  - level 2 (`level2.*`: switch, time, memory (global and per indexer) and output limits, index size, share of mappable uses). Only the user config, the values the UI saved (ADR 0103; today the memory limit per indexer) and CLI flags may set them; the project file cannot
  - excluded folders (`bin`, `obj`, `.git`, `node_modules`, `target`, `dist` …)
  - architecture rules (`rules.*`, ADR 0104 to 0107): `cycles` (`off`), `[[rules.forbid]]` and `[[rules.public_api]]` tables of the project file; they only report, so the project file may set them. Old violations are held in `.codeskimr-baseline.toml` next to it
  - bridge rules (`bridges.*`, ADR 0126): `max_links` (500) and `[[bridges.rule]]` tables of the project file (`name`, `kind`, `contract`, `provider`, `consumer`, optional `reason`; in a main project each side also names its sub project in `project`, or `*`, ADR 0256); they only declare which symbols of two languages share a contract, so the project file may set them. Today the rules are read and checked; the bridge pass follows in later packages
  - annotations (`annotations.*`, ADR 0068): `dismissed_retention_days` (30), `max_text_chars` (4000), `max_title_chars` (500), `max_assignee_chars` (100), `max_name_chars` (500), `max_parameter_chars` (200), `max_parameters` (32), `default_page_size` (100), `max_page_size` (500)
  - comparison of two snapshots (`compare.*`, ADR 0097): `max_symbols` (200, entries per list of symbols), `max_usages` (50, usages per symbol); `max_lines` (2000, lines per side that the comparison of two symbols compares one by one, ADR 0154)
  - explanation of code (`explain.flow.*`, ADR 0158): `max_nodes` (60, nodes of a flow diagram that a screen shows unfolded; a symbol with more is shown with its inner branches folded)
- **Overrides,** applied in this order: user config file → the settings the UI saved in the data folder (ADR 0103; today the memory limit per indexer) → project config (`.codeskimr.toml` in the project folder; for a Git project the local project file in the data folder, never a file of the repository, ADR 0255) → CLI flags. The project config may only lower `scan.max_source_mb`, `scan.parse_timeout_ms`, `scan.max_candidates` and `scan.max_memory_mb`, not raise them above the value of the defaults and the user file, so that a scanned repository cannot lift the protection of the scanning machine (ADR 0040).
- **Typed config:** the config is deserialised into typed structs and validated at start-up. Invalid values produce `CFG-1xx` errors. There is no `config.get("string")` anywhere in the code.
- **`consts.rs` / `consts.ts`:** technical constants that are not tunable. One file per crate or feature, never a global constants file.

---

## 15. User interface

### 15.1 Binding reference: the mocks

> **The goal is to match the mocks as closely as possible.** Layout, proportions, colours, fonts, spacing, labels, icons, keyboard hints and interactions follow the [UI mocks](https://claude.ai/artifact/FRpzF7hdgZVdHCm2mxRuNZ). Their sources are in `docs/mocks/` and contain the exact values. Deviations are only allowed where a mock shows sample data or where a behaviour is technically impossible, and each deviation MUST be listed in the PR with a screenshot. Changing the look intentionally means updating the mocks and this blueprint first.

The screens (details in Appendix B):

| # | Screen | Mock file |
|---|---|---|
| 1 | Projects (replaced by 23, ADR 0096) | `docs/mocks/Main.dc.html` |
| 2 | Explorer | `docs/mocks/Explorer.dc.html` |
| 3 | Dependencies | `docs/mocks/Graph.dc.html` |
| 4 | Quick search (Ctrl+K) | `docs/mocks/Palette.dc.html` |
| 5 | Scan and performance (replaced by 23, ADR 0096) | `docs/mocks/Scan.dc.html` |
| 6 | Usages (symbol level) | `docs/mocks/Usages.dc.html` |
| 7 | Sign-in (team server) | `docs/mocks/Login.dc.html` |
| 8 | Users and project grants | `docs/mocks/Users.dc.html` |
| 9 | Groups and roles | `docs/mocks/Roles.dc.html` |
| 10 | Access tokens | `docs/mocks/Tokens.dc.html` |
| 11 | Audit log | `docs/mocks/Audit.dc.html` |
| 12 | Single sign-on | `docs/mocks/Sso.dc.html` |
| 13 | Settings: themes and language | `docs/mocks/Themes.dc.html` |
| 14 | Annotations: marks, notes, tasks | `docs/mocks/Annotations.dc.html` |
| 15 | Alerts | `docs/mocks/Alerts.dc.html` |
| 16 | Task board | `docs/mocks/Tasks.dc.html` |
| 20 | Statistics: rankings over the symbols of a project (ADR 0081) | `docs/mocks/Statistics.html` |

Screens 7 to 12 belong to the team edition (after 1.0, ADR 0019, milestone T2) and exist as mocks so that the UI can be built to them; screen 13 belongs to 1.0 (ADR 0021); screens 14 to 16 belong to the annotations (ADR 0068); screen 20 belongs to 1.0 (ADR 0081; the numbers 17 to 19 are mocks of parts of other screens, see `docs/mocks/README.md`). Mock 20 is a static page with all three themes. Mocks 14 to 16 are static pages: they show all three themes by the class of `body`. The mocks 7 to 13 take a `theme` property (15.3); mocks 1 to 6 are drawn in the theme Hell (layout binding, colours follow the active theme, see 15.3).

The mock sources are written in a design-canvas format; render them through the link above. Read the files for exact values (inline styles). All numbers and names in them are **sample data**.

### 15.2 Layout frame (all screens)

| Element | Size | Content |
|---|---|---|
| Top bar | height 48 px | logo + product name, project breadcrumb, branch / working-folder chip, search field that lists types, members and commands under it while typing, with the button "Advanced search" that opens the quick search (ADR 0229; shows `Strg K` / `Ctrl K`); in team mode also server name and user menu |
| Navigation rail | width 56 px | Projects, Explorer, Dependencies, Statistics (ADR 0081), Scans & performance at the top; at the bottom Administration (admins in team mode only) and Settings; active item tinted |
| Status bar | height 28 px | live measurements (watch state, counts, last query time, memory), monospace |
| Explorer tree | width 290 px | filter, collapse all, show selection |
| Source pane | width 560 px (shrinks) | file path, member position, code |
| Side panel (graph, usages) | width 300 px at the start, resizable from 280 to 480 px (`docs/design.md`, ADR 0169) | details of the selection |

Below 1,000 px width, columns stack; the page never scrolls horizontally (16 px gutter).

### 15.3 Design tokens

Defined once in `design/tokens.toml`. TypeScript/CSS variables are generated from it (section 5). Values taken from the first mocks (theme **Hell**; the other themes are in "Themes" below):

| Token | Value | Use |
|---|---|---|
| `bg` | `#F6F7F9` | page background |
| `surface` | `#FFFFFF` | panels, cards |
| `line` / `line-soft` | `#E3E6EB` / `#EEF0F3` | borders / row separators |
| `ink` / `ink-2` | `#14171C` / `#3A414C` | text / secondary text |
| `muted` / `faint` | `#5B6370` / `#6B7280` | labels / meta (both ≥ 4.5:1 on white) |
| `accent` / `accent-bg` / `accent-hover` | `#2457D6` / `#EAF0FD` / `#1A43A8` | selection, links, primary action, incoming edges |
| `outgoing` | `#C2410C` | "uses" edges |
| `good` / `good-bg` | `#15803D` / `#EAF7EF` | status OK, metric good |
| `warn` / `warn-bg` | `#B45309` / `#FFF4E5` | metric medium, attention |
| `bad` / `bad-bg` | `#B91C1C` / `#FDF2F2` | metric bad, violations |
| `highlight` / `mark` | `#FFF7D6` / `#FDE68A` | selected member lines / search hit, focus ring |
| `critical` / `critical-bg` | `#A3197A` / `#FBE8F5` | system-critical mark: stripe, label, shield, alert dot (ADR 0068) |
| kind colours | class `#2457D6`, interface `#7C3AED`, record `#0F766E`, struct `#B45309`, enum `#BE185D` | kind badges |
| layer colours | in `meta.layers` order: `#2457D6`, `#0F766E`, `#7C3AED`, `#B45309`, `#BE185D`, `#5B6370`, … | layer dots and bands |
| syntax colours `syn-keyword`, `-string`, `-number`, `-comment`, `-type`, `-function`, `-attribute` | `#6D28D9`, `#15803D`, `#B45309`, `#5B6370`, `#0E7490`, `#1D4ED8`, `#BE185D` | code in the source column (ADR 0064) |
| radius | 4 / 6 / 8 / 10 / 14 px | badge / button / card / panel / dialog |
| spacing | 4, 6, 8, 10, 12, 16, 24, 32 px | — |

**Typography:**

- Inter 13 px for body text, 11.5 px for meta, 22–24 px / 700 for headings.
- JetBrains Mono 12–12.5 px for code and names, 20 px line height, ligatures off (`font-variant-ligatures: none`).
- Fonts are **bundled with the app** (offline, no third-party requests).

#### Themes

The UI offers three themes in the first version (ADR 0021). Every theme defines every token in `design/tokens.toml`; the generated CSS variables are scoped by `data-theme`. Components use variables only.

| Token | Hell | Petrol (default) | Dunkel |
|---|---|---|---|
| `bg` | `#F6F7F9` | `#F4F6F8` | `#12171D` |
| `surface` | `#FFFFFF` | `#FFFFFF` | `#1A212A` |
| `line` / `line-soft` | `#E3E6EB` / `#EEF0F3` | `#DDE3EA` / `#E8EDF2` | `#2C3643` / `#232C37` |
| `ink` / `ink-2` | `#14171C` / `#3A414C` | `#1B2430` / `#3A4656` | `#E6EBF1` / `#C5CED9` |
| `muted` / `faint` | `#5B6370` / `#6B7280` | `#5D6B7C` / `#5F6E80` | `#97A4B4` / `#8996A6` |
| `accent` / `accent-bg` / `accent-hover` | `#2457D6` / `#EAF0FD` / `#1A43A8` | `#0C727B` / `#DFF1F2` / `#095A62` | `#3BB6C1` / `#16363B` / `#66CAD3` |
| `accent-fg` (text on accent) | `#FFFFFF` | `#FFFFFF` | `#06222A` |
| `good` / `good-bg` | `#15803D` / `#EAF7EF` | `#1F7A45` / `#DDF3E5` | `#5FD18B` / `#173826` |
| `warn` / `warn-bg` | `#B45309` / `#FFF4E5` | `#8A5A00` / `#FBECCB` | `#F0BD5A` / `#3A2D10` |
| `bad` / `bad-bg` | `#B91C1C` / `#FDF2F2` | `#A82D2D` / `#F9DCDC` | `#FF8C8C` / `#401B1B` |
| `outgoing` | `#C2410C` | `#C2410C` | `#FB923C` |
| `highlight` / `mark` | `#FFF7D6` / `#FDE68A` | `#FFF7D6` / `#FDE68A` | `#3A3413` / `#6B5A12` |
| `critical` / `critical-bg` | `#A3197A` / `#FBE8F5` | `#A3197A` / `#FBE8F5` | `#F08BD0` / `#3D1634` |

Kind and layer colours of Petrol equal those of Hell. Dunkel uses lighter variants of the same hues:

| Token | Dunkel |
|---|---|
| kind colours | class `#6E9BFF`, interface `#A78BFA`, record `#2DD4BF`, struct `#F59E0B`, enum `#F472B6` |
| layer colours | `#6E9BFF`, `#2DD4BF`, `#A78BFA`, `#F59E0B`, `#F472B6`, `#97A4B4`, … |

In Hell, `good-bg` is `#EAF7EF`; the value `#E7F6EC` of the first mock version reached only 4.49:1 with `good` and was replaced in all mocks.

- **Rules:** a theme is a table in `tokens.toml` plus its name in `locales/`; adding one needs no code change, an ADR decides which themes ship. CI (job `codegen`) fails if a theme misses a token or if a text/background pair (`ink`, `ink-2`, `muted`, `faint` on `bg` and `surface`; `accent` on `surface`, `bg` and `accent-bg`; `good`, `warn`, `bad` on their `-bg` and on `surface`; `accent-fg` on `accent`; `ink-2` on `line-soft`; `ink` on `accent-bg`; `outgoing`, kind, layer and syntax colours on `surface`) is below 4.5:1. `faint` is used on `bg` and `surface` only, never on tinted backgrounds.
- **Choice:** stored per user (see 13); without a team server in the local settings. Until the user chooses, the theme is Petrol, or Dunkel when the operating system is set to dark. The default key is in `config/default.toml`.
- **Settings page (mock 13):** one preview card per theme with the name, a colour strip and a miniature of the real UI (top bar, rail, list, badges, button) drawn by the actual components inside a container with that `data-theme`. Selecting a card applies it at once. Petrol is the default theme and is drawn as selected in mock 13 and used by mocks 7 to 13. Mocks 1 to 6 are drawn in Hell; for them layout, proportions and labels are binding and the colours follow the active theme, so a Petrol build is not a deviation from them.
- **Build:** `tokens.toml` generates one CSS file with the variables of all themes, scoped by `data-theme`; the theme is set on `<html>` before the first paint by a same-origin script that reads a `localStorage` mirror of the choice (ADR 0028).
- **Delivery:** themes and the settings page ship with the UI milestone M3. Every new screen is checked in all three themes by the visual tests (17.1).

### 15.4 Interaction rules (MUST)

- **Keyboard first.** Every action in the command registry has a reachable shortcut or at least a quick-search entry.

| Key | Action |
|---|---|
| `Ctrl K` | focus the search field of the top bar (types, members, commands; prefixes `t:` `m:` `f:` `>` `@`) |
| `Ctrl Shift K` | quick search dialog with the text of the field (also files; ADR 0229) |
| `G` | show selection in the dependency graph |
| `U` | show usages of the selection |
| `E` | open in editor at the line (URL scheme from the setting `editor.url_template`, default `vscode://file/{path}:{line}`, scheme on the allow-list `editor.allowed_schemes`, which can never name `javascript`, `data`, `file` or `vbscript`; the server starts no process for this, ADR 0028, ADR 0041; the one exception is the console window of the level 2 confirmation, ADR 0071) |
| `R` | re-scan project |
| `N` | new project |
| `F` | fit graph to view |
| `F8` | next usage hit |
| `Alt` + click on a symbol in code | open usages |
| `Alt ↑/↓` | previous/next member in source |
| `Ctrl ←` | collapse whole tree |
| `Ctrl .` | reveal selection in tree |
| `Enter` / `Ctrl Enter` / `Alt Enter` | open in explorer / graph / editor (quick search, side panels) |
| `Esc` | close dialog, cancel scan |

- **Tree click rules** (from the original code documentation guideline, proven in practice):
  - The caret only expands/collapses; the selection stays.
  - A click on an unselected type selects it; it does not open it (ADR 0038).
  - A click on the selected type toggles it.
  - Group nodes ("Properties & fields", "Methods") toggle independently.
  - A selection from inside the tree never overrides the open/closed state. Only external navigation (link, chip, graph, search) opens nodes automatically.
- **Initial state:** the tree is collapsed and nothing is selected; the overview is shown.
- **Hover preview** on type names in code: kind, layer, doc summary, counts, hint "Alt+click usages".
- **Explorer → Usages:** "Usages (U)" button, the "Usages" column with counts (click opens), Alt+click in code.
- **Section open/closed states** in the details panel persist across type changes.
- **Column header tooltips** explain each metric and its thresholds.
- **Labels and tabs never wrap.** Tab labels, labels such as "Critical" and counters stay on one line; if space is short, an inactive tab shows only its symbol and counter, except Info, which has no symbol and keeps its name (ADR 0068).
- **Annotations (ADR 0068):** `K` marks the selection as system critical, `N` adds a note, `T` adds a task. The mark is never shown by colour alone (stripe, label and shield). The member table shows stripe and label, no shield.
- **Going back restores the screen (ADR 0157).** What defines the question of a screen (tab, filter, search text, sort, chosen scans) lives in the query of the address; the view (selected row, scroll position) lives in `history.state` of the entry. Both are written while the user works, not when the screen closes. The view is kept only when it was written for the same project and the same newest snapshot (its generation): after a scan it is dropped, the question stays; a scan named in the address that no longer exists falls back to the default. A browser that refuses the write is ignored. Opening a screen from the rail starts with the defaults.
- **Views refresh after a scan, and the marks change no layout (ADR 0275).** A screen that is open reads its data again when a scan of any origin ends (the stream, and for another process the job register), without a wait and without moving what the user looks at; selection and scroll position stay if what they point to stays, and while a dialog is open the screen behind it waits. What the scan changed is marked by paint only (new green, changed yellow, removed red, a bar until the user clicks, the next scan comes or the screen is left); marks never change a size, margin, padding or font, and an end-to-end test compares every box with and without them. With `prefers-reduced-motion` there is no animation. The user can switch the marks off.
- **Accessibility:** real buttons, links and inputs; visible focus; `aria-label` on icon buttons; text contrast ≥ 4.5:1; colours that must be distinguished also differ in lightness (blue/orange, not red/green alone).

### 15.5 Performance rules for the UI

- Trees, tables and hit lists are virtualised.
- Graph layout is computed in Rust and drawn with SVG up to 200 nodes; canvas beyond that is planned after 1.0 (ADR 0080, issue #625).
- No request on hover beyond the first; preview data comes from the read models and is cached per snapshot.
- The status bar shows real measurements, not decoration.

---

## 16. Performance and Green Code

### 16.1 Budgets (MUST, measured in CI)

Reference: the budgets are meant for a mid-range developer laptop (class recorded in `tools/bench/machine.toml`). CI measures the base commit and the change one after the other on the same runner and compares the ratio (ADR 0014); a regression of more than 10 % fails the benchmark run. The run is made every night on `main` (ADR 0165); a failure opens an issue. Absolute budgets are checked on the same runner as a coarse upper bound; exact numbers for acceptance are measured by hand on the laptop.

| Measurement | Budget |
|---|---|
| Cold start until UI usable | < 300 ms |
| Quick search per keystroke | < 10 ms |
| Switch selected type (explorer) | < 16 ms (one frame) |
| Usages query, depth 2 | < 20 ms |
| Comparison of two snapshots with the usages of the changed symbols (benchmark `scan_compare/impact_20k`, 20,000 symbols, 100,000 references; ADR 0144) | < 250 ms |
| Finding the design patterns of a project (benchmark `patterns/find_100k_loc`, 20,000 symbols, 100,000 references; ADR 0152) | < 1 s |
| Convention check of a whole project of 100,000 lines (benchmark `conventions/check_100k_loc`, the real binary on the generated corpus; ADR 0183) | < 3 s |
| Graph layout (≤ 200 nodes) | < 50 ms |
| Full scan, 100k LOC (full tier) | < 1 s |
| Incremental re-scan after saving one file | < 300 ms |
| Loading the Rust and C# packs on a first scan (benchmark `pack_load`; ADR 0063) | < 1.5 s |
| Questions of one statistics overview, from the stored numbers (benchmark `statistics/overview`, 20,000 symbols and 100,000 references; ADR 0121) | < 20 ms |
| Idle CPU (app open, nothing happening) | 0 % (no timers, no polling; the one exception is a read of the job register every 10 s, ADR 0120) |
| Memory for 1M LOC indexed | < 500 MB |
| Binary size (with the UI inside) | growth of at most 5 % over the reference in `tools/ci/binary-size-reference.toml`; no absolute limit (ADR 0222) |

**Level 2 (ADR 0033) is not part of this table.** The budgets above are for level 1: the scan is complete and usable before level 2 starts, and the second pass (section 9.3) runs external indexers, whose time and memory depend on the project and its build tools and cannot be measured by the benchmark of CI. Level 2 is bounded by limits instead, which are configuration keys with defaults in `config/default.toml` (section 14): `level2.timeout_seconds` 900, `level2.max_memory_mb` 4096 (per indexer by `level2.indexer_memory_mb`, ADR 0100), `level2.max_output_bytes` 512 MiB, `level2.max_index_bytes` 256 MiB. Since ADR 0072 level 2 also runs in the background after a scan from the browser; it stays outside the budgets (the scan has returned by then), is bounded by the same limits and by `level2.max_parallel_runs` 1 and `level2.ui_cooldown_seconds` 60. Exceeding one stops the indexer and keeps level 1 (`RES-502`, `RES-504`, `RES-503`, `RES-501`). What the indexers cost on the pinned corpora (one cold run each on the measuring machine, measured by hand, `docs/accuracy.md`) is the reference for choosing those limits:

| Indexer | Corpus | Time | Peak memory | Index |
|---|---|---|---|---|
| `rust-analyzer scip` | CodeSkimr (Rust) | 34 to 41 s | 2.1 GiB | 5 MB |
| scip-typescript 0.6.2 | TypeScript corpus | 3.7 to 5.7 s | 404 MiB | 5.4 MB |
| scip-python 0.6.8 | click | 13 s (22 s with the full site-packages) | 528 to 589 MiB | 4.6 MB |
| scip-java 0.12.3 | gson | 7.3 s | 270 MiB | 2.6 MB |
| scip-dotnet 0.2.16 | GuardClauses | 12.3 s (23 s with the first restore) | 298 MiB | 1.4 MB |

The time and memory of the import itself (decoding, mapping, replacing) are not measured separately yet; no budget is set for them.

### 16.2 Green Code rules

- **Do not recompute:** content hashes, incremental pipeline, read models.
- **Do not poll:** OS file events, WebSocket push.
- **Do not over-fetch:** paginated APIs, virtualised UI, compact MCP responses (green for tokens too).
- **Respect the device:** background work is throttled on battery power and when the window is hidden.
- **Lean dependencies:** `cargo-machete` (unused dependencies) runs in CI and the size budget of the release binary fails the release (no `cargo-bloat`, ADR 0215); every new dependency needs a sentence of justification in the PR.
- **Measure energy:** CPU time per scan is tracked as an energy proxy next to wall time in the benchmark report.

---

## 17. Quality assurance

### 17.1 Test levels

| Level | Scope | Tools |
|---|---|---|
| Unit | functions, domain rules | `cargo test`, `vitest` |
| Golden | language packs: sample files → expected symbols/references JSON | `insta` snapshots |
| Integration | pipeline on corpus projects; storage; REST; MCP protocol | `cargo test` with corpus |
| Property | parser robustness (random edits never crash, spans stay valid) | `proptest` |
| End-to-end | UI behaviour per section 15.4, keyboard paths | Playwright |
| Visual | screens vs. mocks (1440 × 900, light) | Playwright screenshots + review |
| Security | canary-secret suite (S-02), path traversal, token checks | `cargo test` |
| Performance | budgets of 16.1 | `criterion`, `tools/bench` |

Coverage target: ≥ 80 % lines for `domain` and `application`, measured by `cargo-llvm-cov` in the nightly workflow, first as a warning (ADR 0215); adapters are covered by integration tests.

### 17.2 Corpus and accuracy

- `corpus/` holds pinned versions of real repositories per full-tier language, with expected results (counts and a sample of exact symbols and references).
- There are two C# references. The **private reference** is the product owner's own C# application, available only on the product owner's machine and never copied into this repository. Its expected counts are the baseline measured with the counting rule of ADR 0017 (types, methods, properties, fields, events and enum members of `src`), kept by the product owner and compared locally; a later scan MUST reproduce them or document every difference as an improvement. The **public reference** is a pinned public C# project chosen by ADR with its expected counts recorded in `corpus/`; CI uses only this one.
- Corpus projects follow the product owner's own repositories (ADR 0011): TypeScript/JavaScript, Python, Kotlin and Java use public repositories of the product owner; Rust uses CodeSkimr itself at a pinned commit, with part of the expected values checked by hand; Go uses `spf13/cobra` (Apache-2.0, ADR 0207), whose declarations are counted independently with the Go standard library. Only public projects are used in CI.
- Accuracy targets per full-tier language:
  - symbols ≥ 99 %
  - **level 1** (ADR 0033, decisions 6, 7 and 14): level 1 keeps every match and marks it unchecked, so the old target "references marked `certain` ≥ 98 % correct" no longer applies to it. What counts is that recall is not lower than before PR #133 (measured for every language with a reference tool) and that the share of unchecked results is reported per language
  - **level 2**, per language with an indexer, on at least 150 sampled symbols: recall ≥ 99 % and ≥ 99 % correct among the verified references. The reference is independent of level 2 (the language tooling of `tools/accuracy`, not the SCIP index), and the private C# sample of 20 symbols is complete and without wrong usages. The acceptance runs `tools/accuracy`, not CI.
- **State of the measurement** (150 symbols, seed 1; the numbers of the acceptance report `docs/acceptance/level2.md`, measured on 2026-11-15 through the real way, `codeskimr level2 confirm` and `codeskimr scan`, and for TypeScript with the method of 2026-11-20; ADR 0143; corpora and tool versions in `docs/accuracy.md`). The `IndexRunner` (call, limits, environment), the consent and the wiring into the scan are exercised. **The reference and the indexer are the same engine for Rust, TypeScript, Java and C#** (a mistake of the engine itself would not show):

| Language | Indexer | Reference (engine of the index) | Precision | Recall | Reading |
|---|---|---|---|---|---|
| Rust | rust-analyzer 1.97.0 | rust-analyzer over LSP (same) | 100 % (747 of 747) | 99.9 % (747 of 748) | Reaches the threshold on this sample (seed 2, 300 symbols: 99.1 % and 100 %); the corpus is CodeSkimr itself |
| TypeScript | scip-typescript 0.6.2 | TypeScript language service (same compiler) | 99.4 % (613 of 617) | 100 % (613 of 613) | The 4 wrong uses are `RoomNode.id` through a union type, where the index is right; reaches the threshold on this sample |
| Python | scip-python 0.6.8 | Jedi (independent: Pyright against Jedi) | 67.2 % (347 of 516) | 99.1 % (347 of 350) | Precision is a lower bound: Jedi finds no use of instance attributes and annotations (where Jedi answers, precision is 90.1 %); fewer import lines count as uses than before (#250) |
| Java | scip-java 0.12.3 | javac (same compiler) | 100 % (556 of 556) | 100 % (556 of 556) | Reaches the threshold on this sample (seed 2, 300 symbols: 100 % and 99.8 %); `module-info.java` is not compiled |
| C# | scip-dotnet 0.2.16 | Roslyn (same compiler) | 60.2 % (68 of 113) | 34.2 % (68 of 199) | Indexer fault: calls of overloaded extension methods carry the first overload (#258); `new X(...)` has no constructor use (#259); on the other symbols 141 of 142 are exact |

  Kotlin is not measured yet, and the private C# sample of 20 symbols has not been run yet (the product owner measures it locally). The exact rates of the sample are carried partly by symbols without usages and are not an acceptance figure. Level 1 on the same samples, for comparison: TypeScript 27.7 % precision and 62.7 % recall, Python 32.3 % and 81.1 %, Rust 59.2 % and 59.3 %, Java 46.7 % and 84.0 %, C# 28.8 % and 98.0 %. With the current indexers the 99 % target is reached on the samples of Rust, TypeScript and Java only; whether it can be reached for the others depends on the fixes named in the issues above, and the decision on how to treat a language that does not reach it (shown separately, as in milestone M5) is for the product owner.

### 17.3 CI pipeline (every PR, all MUST pass)

1. `cargo fmt --check`, `prettier --check`
2. `cargo clippy` with workspace lints (`pedantic`, `unwrap_used`, `expect_used`, `panic`, `too_many_lines = 40`, `cognitive_complexity = 15`, `missing_docs`) → deny
3. Dylint `no_literals`; ESLint (`no-magic-numbers`, `i18next/no-literal-string`)
4. Duplicate detection `jscpd` (Rust + TS), threshold 0
5. Crate dependency check (table 4.2) and module cycle check
6. Code generation up to date (error codes, i18n keys, tokens): regenerate, then `git diff --exit-code`
7. Error-code registry checks (E-02); i18n completeness
8. Tests: unit, golden, integration, security
9. Benchmarks against baseline (16.1): every night on `main`, not in every PR (ADR 0165)
10. `cargo-audit`, `cargo-deny`, `cargo-machete`; a yanked crate only warns, the daily run reports it (ADR 0165)
11. Builds for Windows, Linux and macOS

### 17.4 Dogfooding

From milestone 1 on, the agents developing CodeSkimr connect to CodeSkimr's own MCP server and use:

- `find_similar_code` and `find_constants` before writing new code
- `check_conventions` before every commit

---

## 18. Development process

### 18.1 Roles

- **Product owner / architect (human):** priorities, approval of ADRs, acceptance of milestones against their criteria.
- **Code agents (Claude):** implementation, tests, docs, ADR drafts, PR descriptions written in plain language so they can be reviewed without Rust knowledge.

### 18.2 Workflow

- One issue per work package; one branch and one PR per issue.
- **Branch names:** `feat/<topic>`, `fix/<topic>`, `chore/<topic>`.
- **Commits:** Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`).
- **Every PR description contains:**
  - what changes and why
  - how to try it
  - screenshots for UI changes, compared with the mock
  - new error codes
  - new dependencies with justification
  - benchmark delta
- **Merge** only when CI is green and the reviewer agent has given an OK (auto-merge, squash). PRs labelled `security-sensitive` or `new-dependency` and changes to the blueprint, ADRs or agent rules are merged by the product owner (ADR 0012).
- **Versioning:** SemVer, with a changelog generated from the commits.

### 18.3 Architecture Decision Records

Every decision that changes this blueprint, adds a dependency layer, a symbol kind, a pattern or a technology gets an ADR in `docs/adr/NNNN-title.md`:

```
# NNNN – Title
Status: proposed | accepted | superseded by NNNN
Context – Options – Decision – Consequences
```

**ADRs to write at the start (from this blueprint):**

- 0001 hexagonal crates
- 0002 Rust + Tree-sitter
- 0003 SQLite + read models
- 0004 command registry as single source
- 0005 error-code registry
- 0006 credential handling and vault design
- 0007 Fluent i18n
- 0008 MCP as a first-class adapter
- 0009 no-literals rule and its exceptions
- 0010 SolidJS frontend

### 18.4 Definition of done

- [ ] The binding rules in section 3 are met; CI is green.
- [ ] Tests on the right level exist and pass.
- [ ] User-visible texts exist in `de` and `en`.
- [ ] New errors are registered with code and messages.
- [ ] Every new command or use case takes a `Principal` and declares or checks its permission (10.1); a test with a restricted principal covers the denial.
- [ ] Budgets in section 16 are kept.
- [ ] UI matches the mock (screenshot in the PR) and the design rules of `docs/design.md`.
- [ ] Docs updated (README, ADR if needed, generated catalogues).

---

## 19. Roadmap and milestones

Each milestone ends with a demo and acceptance by the product owner. All criteria can be checked without reading Rust code.

| # | Milestone | Content | Acceptance criteria |
|---|---|---|---|
| **M0** | Blueprint | this document, mocks | blueprint approved |
| **M1** | Foundation + MCP basics | workspace and crates; full CI (section 17.3) incl. no-literals lint and duplicate check; codegen for error codes and i18n; config; SQLite; C# language pack (full); `codeskimr scan` → JSON; MCP over stdio with `search_symbols`, `get_symbol`, `get_architecture` | CI blocks a PR containing a literal or a duplicate block; scan of the private C# reference reproduces its counts and scan of the public C# reference reproduces the counts in `corpus/` (17.2); 100k LOC scanned in < 1 s; Claude Code can query CodeSkimr through MCP |
| **M2** | References + full MCP | reference index level 1; `find_usages`, `impact_of_change`, `get_dependencies`, `find_similar_code`, `find_constants`, `check_conventions`, `rescan`; watch mode, incremental scans | usages of a method/constant in the private C# reference correct in a sample of 20; incremental re-scan < 300 ms; the agent developing CodeSkimr uses the MCP tools (17.4) |
| **M3** | Server + UI core | caller-identity seam in place (WP-59); axum server, embedded UI, screens 1 (projects), 2 (explorer), 4 (quick search), 13 (settings with themes); status bar with live measurements; de/en switch | screens match the mocks (visual review); keyboard paths of 15.4 work; budgets for search and type switch are met; screen 13 (settings) offers the themes Hell, Petrol and Dunkel with live preview, the choice is stored and applied, and every screen passes the visual test in all three themes and the contrast check of 15.3 |
| **M4** | Visualisation | screens 3 (dependencies), 5 (scan & performance), 6 (usages); jump explorer → usages | screens match the mocks; graph layout < 50 ms; usages depth 2 < 20 ms |
| **M5** | Languages | full tier: TypeScript/JavaScript, Python, Java, Kotlin, Rust; basic tier for all Tree-sitter grammars (including Go); level 2 from SCIP indexes (ADR 0033: importer, runner, consent, `level2` command) | corpus accuracy targets met per language; with level 2 confirmed, the accuracy of the languages that have an indexer is measured and shown separately |
| **M6** | Sources + credentials + export | Git sources (clone, branch, update); credential handling per section 12 (keystore, Git helper, OAuth device flow); canary suite; HTML export | security suite green; private repository scanned without the secret ever appearing outside the loan scope |
| **M7** | Release 1.0 | installers / single executables for Windows, Linux, macOS; user docs; error-code catalogue published | clean install on all three systems; all budgets green |
| later | Team edition and depth | team server in stages T1 to T3 (personal access tokens, then users, login and roles, then PostgreSQL and the vault; ADR 0019), `SecretVault` adapter, Roslyn level 2 for C# (ADR 0033), top-league depth in every supported language, C# first (section 9.5, ADR 0034), WASM plugins; snapshot comparison and the view "Change" (ADR 0097, version 1.1), PR impact analysis | own ADRs and milestones |

---

## 20. Open points and risks

### 20.1 Open points

| ID | Topic | Proposal | Decide by |
|---|---|---|---|
| O-01 | Frontend framework | decided: SolidJS (ADR 0028) | closed |
| O-02 | Dark mode values | decided: three themes Hell, Petrol, Dunkel with values in 15.3 (ADR 0021); mock 13 shows them | closed |
| O-03 | Target platforms for 1.0 | decided: Windows, Linux, macOS; CI builds and tests all three | closed |
| O-04 | Repository hosting and licence | decided: GitHub, public repository, MIT licence (`LICENSE`) | closed |
| O-05 | Editor integration for "Open in editor" | decided: configurable URL scheme, default VS Code; a command-line launcher needs its own ADR (ADR 0028) | closed |
| O-06 | Reference machine for budgets | decided: same-runner A/B comparison, ADR 0014 | closed |

### 20.2 Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Reference accuracy in dynamic languages (Python, JS) | usages incomplete | confidence marking; level 2 from SCIP indexes (ADR 0033, milestone M5) raises the accuracy where the owner confirms it |
| A strict no-literals lint produces noise | slower development | precise exceptions (3.2); lint maintained with test cases |
| Very large repositories (> 5M LOC) | memory, start time | streaming, read models on disk, limits in config, benchmark corpus with a large repo |
| Tree-sitter grammar quality varies | gaps in the basic tier | tiers communicated honestly in the UI (mock 5) |
| OS / library copies of secrets | residual risk | preference order 12.2, short-lived tokens, memory hardening 12.4 |

---

## Appendix A – Initial error code catalogue

This is the catalogue of `errors/error-codes.toml` as of 2026-11-21 (`docs/error-codes.md`, generated from the file, is always the current one). A severity other than error is shown in brackets. Descriptions are the developer texts; user messages live in Fluent.

| Code | Name | Description |
|---|---|---|
| APP-201 | `data_dir_unavailable` | The user data directory cannot be created or opened. |
| APP-202 | `launch_file_unavailable` | The private file for starting the browser could not be created. |
| APP-301 | `instance_already_running` | Another CodeSkimr instance holds the workspace; connecting to it failed. Retired (ADR 0078). |
| APP-901 | `unexpected_internal_error` | An unexpected internal error occurred (bug). |
| APP-601 | `browser_start_failed` | The system did not start a browser for the launch file. |
| APP-602 | `language_packs_unavailable` | The language packs built into the program could not be written to the data directory. |
| APP-603 | `tray_start_failed` | The program could not start itself in the background or show its tray icon. |
| APP-604 | `confirm_window_failed` | The console window for the level 2 confirmation could not be started; the screen shows the command instead. |
| APP-608 | `autostart_failed` | The start with the login of the user could not be switched on, switched off or read. |
| CFG-101 | `config_invalid_value` | A configuration value is outside its allowed range or has the wrong type. |
| CFG-102 | `config_parse_failed` | A configuration file is not valid TOML. |
| CFG-103 | `config_unknown_key` | A configuration file or flag sets a key that does not exist. |
| CFG-104 | `project_file_not_writable` | The project file `.codeskimr.toml` could not be written. |
| CFG-105 | `level2_switch_off` | Level 2 is not enabled in the user configuration; the program does not enable it itself. |
| PRJ-101 | `project_source_invalid` | The given source is neither an existing folder nor a valid Git URL. |
| PRJ-103 | `project_scope_invalid` | The scope of a project names a folder that is not a folder inside the project (empty, absolute, with a drive, or leaving the project through ..), a language with an invalid name, or more entries than scan.max_scope_entries allows. |
| PRJ-105 | `project_recent_scans_invalid` | The number of last scans a project lists is 0 or above the limit (the larger of scans.recent_max and scans.recent_count). |
| PRJ-120 | `project_newest_snapshot_kept` | The newest snapshot of a project cannot be deleted (ADR 0272). |
| PRJ-130 | `release_name_invalid` | The name or the note of a release is empty, too long or not on one line (ADR 0290). |
| PRJ-131 | `release_name_taken` | Another snapshot of the project already has this release name (ADR 0290). |
| PRJ-132 | `release_not_deletable_as_snapshot` | A release cannot be deleted like a snapshot (ADR 0290). |
| PRJ-133 | `release_name_not_confirmed` | The typed name is not the name of the release that is to be deleted (ADR 0290). |
| PRJ-201 | `project_not_found` | No project with this id exists. |
| PRJ-301 | `project_already_registered` | A project with the same source is already registered. |
| PRJ-302 | `snapshot_in_progress` | A scan for this project is already running, in this or in another program. |
| PRJ-303 | `scan_cancelled` | The scan was cancelled by the user; no snapshot was written. (info) |
| PRJ-501 | `too_many_scans` | As many scans run at the same time as the server allows; try again when one has ended. |
| PRJ-502 | `scan_report_not_stored` | The report of the scan (its level and what level 2 did per language) could not be stored; the scan and its snapshot are stored. (warning) |
| PRJ-503 | `scan_memory_limit` | The scan added more memory than scan.max_memory_mb allows, or the program passed 70 % of the installed memory, and the scan was stopped before the machine ran out of memory; no snapshot was written (ADR 0087). |
| PRJ-504 | `level2_no_language` | Level 2 cannot be switched on for this project: none of its languages has a level 2 (ADR 0128). |
| JOB-101 | `job_not_cancellable` | There is no such job, it has ended already or its program cannot be stopped from here (ADR 0120). |
| JOB-102 | `job_cancelled` | A statistics query or an export was cancelled from the list of background jobs; nothing was returned (ADR 0123). (info) |
| SRC-201 | `source_path_not_found` | A source folder, a source file or a language pack folder does not exist or cannot be read. |
| SRC-202 | `git_branch_not_found` | The requested branch does not exist on the remote. |
| SRC-401 | `git_auth_required` | The remote requires authentication and no usable credential is available. |
| SRC-501 | `source_too_large` | The source exceeds the configured size limit. |
| SRC-601 | `git_fetch_failed` | Fetching from the Git remote failed (network or remote error). |
| SRC-602 | `watcher_failed` | The file-system watcher could not be started or stopped unexpectedly. |
| PRS-101 | `file_encoding_unsupported` | A source file is not valid UTF-8/UTF-16 and was skipped. |
| PRS-103 | `file_syntax_errors` | The parser read a source file with syntax errors; symbols and usages after the error may be missing. (warning) |
| PRS-201 | `language_pack_missing` | No language pack is installed for this file type. |
| PRS-301 | `language_pack_invalid` | A language pack's TOML or query files are invalid. |
| PRS-501 | `parse_timeout` | Parsing a single file exceeded the configured time limit. |
| RES-101 | `scip_index_invalid` | A SCIP index cannot be read, is corrupt or names a path outside the project; level 1 references stay. |
| RES-201 | `indexer_unavailable` | The indexer of a language or its toolchain is not installed or is older than the version the language pack requires; level 1 references stay. |
| RES-301 | `ambiguous_reference` | A reference matches several symbols; it was stored as probable. (warning) |
| RES-302 | `scip_mapping_too_low` | Too few occurrences of a SCIP index map onto project symbols; level 1 references stay. |
| RES-303 | `scip_too_many_created_symbols` | A SCIP index wants level 2 to create more symbols than level2.max_created_symbols allows; the whole import is refused and level 1 stays. |
| RES-304 | `name_too_common` | A name reaches more symbols than `scan.max_candidates` and nothing narrows it down; the place was given up (ADR 0084). (warning) |
| RES-305 | `scip_too_little_material` | A SCIP index holds fewer uses of project symbols than `level2.min_project_uses`; level 2 gives no verdict for the language, level 1 stays (ADR 0170). (warning) |
| RES-501 | `scip_index_too_large` | A SCIP index is larger than the configured limit and was refused; level 1 references stay. |
| RES-502 | `indexer_timeout` | An indexer ran longer than level2.timeout_seconds and was stopped with all its child processes; level 1 references stay. |
| RES-503 | `indexer_output_too_large` | An indexer wrote more than level2.max_output_bytes and was stopped; level 1 references stay. |
| RES-504 | `indexer_memory_limit` | An indexer used more memory than level2.max_memory_mb and was stopped; level 1 references stay. |
| RES-601 | `indexer_failed` | An indexer could not be started or ended with an error; level 1 references stay. |
| RES-602 | `indexer_compile_db_refused` | The compilation database of a C or C++ project is missing, too large, unreadable or refused by the check of its flags and paths, so no indexer is started; level 1 references stay. |
| IDX-301 | `read_model_stale` | A read model is older than the current snapshot and is being rebuilt. (info) Retired (ADR 0078). |
| STO-301 | `schema_migration_failed` | Applying a database migration failed. |
| STO-302 | `transaction_conflict` | A concurrent write conflicted; the operation can be retried. |
| STO-501 | `disk_full` | Not enough disk space to persist the snapshot. |
| STO-502 | `not_enough_space_to_compact` | Not enough free disk space to shrink the project file; the file is unchanged. |
| STO-601 | `database_failed` | The database reported an error that is not covered by a more specific code. |
| STO-901 | `stored_data_invalid` | Data read from the database violates the domain model; this is a bug or a damaged database. |
| SEC-201 | `credential_not_found` | The referenced credential does not exist in the keystore. |
| SEC-202 | `credential_damaged` | The keystore entry of the credential cannot be read; delete it and create the credential again. |
| SEC-301 | `indexer_not_confirmed` | Level 2 is not enabled in the user configuration (`[level2] enabled`) or not confirmed for this project, so no indexer is started. |
| SEC-401 | `credential_rejected` | The platform rejected the credential. |
| SEC-402 | `keystore_access_denied` | The OS keystore denied access. |
| SEC-403 | `indexer_not_permitted` | The caller may not confirm or start indexers; only the local owner may (ADR 0033, decision 10). |
| SEC-601 | `keystore_unavailable` | The OS keystore service is not available. |
| SEC-901 | `memory_lock_failed` | Locking secret memory against swapping failed. |
| NET-501 | `request_timeout` | A request to an external platform timed out. Retired (ADR 0078). |
| NET-502 | `rate_limited` | The external platform rate-limited the request. Retired (ADR 0078). |
| NET-601 | `oauth_flow_failed` | The OAuth device flow did not complete. |
| AUTH-401 | `permission_denied` | The caller lacks the permission this action needs. |
| API-101 | `request_invalid` | The REST request failed validation. |
| API-102 | `bind_address_not_local` | The server was asked to listen on an address that is not a loopback address. |
| API-201 | `command_not_found` | The request names a command, tool or route that does not exist. |
| API-301 | `server_bind_failed` | The server could not listen on its address, for example because the port is taken. |
| API-401 | `token_missing_or_invalid` | The request lacks a valid installation token. |
| API-402 | `host_or_origin_rejected` | The Host or Origin header of the request is not one of this server. |
| API-403 | `launch_code_invalid` | The one-time launch code is wrong, already used or expired. |
| API-501 | `request_too_large` | The request body is larger than the server accepts. |
| API-502 | `server_busy` | The server already serves as many event streams as it allows. |
| API-503 | `request_timed_out` | The request took longer than the server waits for it. |
| API-504 | `confirm_window_rate_limited` | A confirmation window was opened a moment ago; try again after the pause. |
| API-601 | `server_not_reachable` | The command needs a running local server and could not reach it. |
| MCP-101 | `tool_arguments_invalid` | MCP tool arguments failed validation. |
| MCP-201 | `project_not_registered` | The requested path is not inside a registered project. |
| MCP-202 | `symbol_not_found` | No symbol with this id or qualified name exists in the newest snapshot. |
| MCP-203 | `project_not_scanned` | The project has no snapshot yet; scan it first. |
| MCP-204 | `mcp_switched_off` | MCP is switched off in the settings; no tool runs until it is switched on again. |
| MCP-501 | `response_limit_exceeded` | The result was truncated to the configured limit: its size, or for usages the requested depth (parameter depth). (info) |
| CLI-101 | `cli_arguments_invalid` | Command-line arguments are invalid. |
| CLI-102 | `watch_needs_folder` | Watch mode needs a local folder; a Git URL cannot be watched. |
| CLI-103 | `secret_input_invalid` | No secret could be read from the terminal or standard input, or it was empty. |
| I18N-201 | `message_key_missing` | A message key is missing for the active language (falls back to English). |
| EXP-201 | `export_bundle_missing` | The built export page of the UI is missing or unusable. |
| EXP-501 | `export_running` | An export of the same project is already running; try again when it has ended (ADR 0090). |
| EXP-502 | `export_too_large` | The project has more references than export.max_references allows, so the export page would be too large for a browser (ADR 0090). |
| EXP-601 | `export_write_failed` | The export file could not be written. |
| ANN-101 | `annotation_target_not_found` | The symbol an annotation is meant for is not in the newest snapshot of the project. |
| ANN-102 | `annotation_text_too_long` | The text or the title of an annotation is longer than the configured limit. |
| ANN-103 | `annotation_invalid` | The fields of an annotation do not fit its kind (for example a due date on a note), or a required text or title is missing or empty. |
| ANN-104 | `annotation_assignee_too_long` | The assignee of a task is longer than the configured limit. |
| ANN-105 | `annotation_target_too_long` | The qualified name or a parameter type of the symbol of an annotation is longer than the configured limit, or the symbol has more parameter types than allowed. |
| ANN-201 | `annotation_not_found` | No annotation with this id exists. |
| ANN-202 | `alert_not_found` | No alert with this id exists. |
| ANN-301 | `critical_already_marked` | The symbol already has a critical mark; a symbol has at most one. |
| INS-101 | `instruction_scope_unknown` | The scope of an instruction is unknown: its kind is not project, folder, module or symbol, or its name does not fit the kind. |
| INS-102 | `instruction_text_too_large` | The title, the text or the reason of an instruction is longer than the limit. |
| INS-103 | `instruction_invalid` | The title or the text of an instruction is empty, or a field does not fit the document. |
| INS-104 | `instruction_path_not_allowed` | A file of an import or an export is not allowed: it is outside the project folder, a link, not a regular text file, not one of the names that may be written, the project has no folder on this machine, or the file could not be read or written. |
| INS-105 | `instruction_export_empty` | The export holds no approved instruction for all agents, so no file is written; an existing file is kept. |
| INS-201 | `instruction_not_found` | No instruction with this id exists, or the caller may not see it. |
| INS-301 | `instruction_conflict` | The revision does not match: the text was changed since it was read, or since the proposal was reviewed. Nothing was saved. |
| INS-401 | `instruction_not_allowed` | Agents may not write instructions: the setting instructions.agent_write is off. |
| INS-501 | `instruction_too_many` | The project holds the most instructions or open proposals that are allowed. |
| INS-502 | `instruction_too_many_writes` | Too many instruction writes in the last minute; try again later. |
| EDT-201 | `editor_pairing_paused` | Too many wrong pairing codes were sent, so pairing is paused for a while; the answer says in Retry-After how long. Start a new pairing in the app after the pause (ADR 0261). |
| EDT-202 | `editor_not_found` | No connected editor has this id, or its key was disconnected already (ADR 0261). |
| EDT-401 | `editor_pairing_code_invalid` | The pairing code is wrong, used, expired or voided; the answer does not say which. Start a new pairing in the app (ADR 0261). |
| EDT-501 | `too_many_editor_keys` | 16 editors are connected already, which is the most. Disconnect one in the settings, then pair again (ADR 0261). |
| RVW-101 | `review_scope_invalid` | A review needs a base snapshot and at least one target snapshot that is newer than the base (ADR 0291). Nothing is changed. |
| RVW-201 | `review_not_found` | No review with this id exists in the project (ADR 0291). |
| RVW-202 | `review_item_not_found` | The review has no item for this symbol or file (ADR 0291). |
| RVW-301 | `review_name_taken` | Another review of the project already has this name. Review names are unique within a project (ADR 0291). Nothing is changed. |
| WRK-201 | `work_not_found` | No piece of work with this id exists in the project (ADR 0315). |
| WRK-301 | `work_fetch_over_limit` | The fetch of the tip of a followed branch ran into a limit (seconds, bytes or number of refs) and was stopped. Nothing of it is kept (ADR 0315). |
| WRK-302 | `work_branch_not_on_remote` | The remote has no branch of this name any more, or the name cannot be fetched (ADR 0315). |
| CMP-101 | `comparison_order_invalid` | The base of a comparison is not an older snapshot than its target; the base is the older snapshot, the target the newer one (ADR 0097). |
| CMP-201 | `snapshot_not_found` | A snapshot of the comparison does not exist or retention has removed it; only the retained snapshots of the project can be compared, and a project with one snapshot has nothing to compare (ADR 0097). |
| CMP-301 | `naming_rules_differ` | The two snapshots were scanned with different naming rules, so their symbols cannot be matched by name; a full scan of the project writes a snapshot with the current rules and the comparison can be repeated (ADR 0097). |
| UI-201 | `api_unreachable` | The UI cannot reach the local server. |
| UI-901 | `unexpected_ui_error` | An uncaught exception was converted at a feature boundary (bug). |
| CHK-101 | `literal_found` | A literal outside the allowed exceptions was found. |
| CHK-102 | `duplicate_block` | A code block duplicates existing code. |
| CHK-103 | `layer_violation` | A dependency points against the allowed direction. |
| CHK-104 | `function_too_long` | A function exceeds the configured length. |
| CHK-105 | `complexity_too_high` | A function exceeds the configured cognitive complexity. |
| CHK-106 | `too_many_parameters` | A function has more parameters than the configured maximum. |

---

## Appendix B – UI mocks

**Link:** [https://claude.ai/artifact/FRpzF7hdgZVdHCm2mxRuNZ](https://claude.ai/artifact/FRpzF7hdgZVdHCm2mxRuNZ) (private; share it from the page's Share menu before handing it to others). **Sources:** `docs/mocks/` – one file per screen plus `canvas.json`.

> Goal: **match the mocks as closely as possible** (section 15.1).

### B.1 Projects (`ProjectPage.html`, mock 23; ADR 0096)

- **List on the left:** filter field and button "New" (`N`; the inline form opens from it, open at once with an empty list). Per project a state dot, the name, one line with main language and last scan, a thin progress bar while a scan runs. Folder drop onto the window and the folder dialog stay.
- **Project page on the right:** name, one state pill, source line (path or Git URL, branch, commit), buttons "Scan again" (`R`) or "Cancel" (`Esc`) while a scan runs, "Open in explorer" (`Enter`), menu "···" with the rare actions.
- **Tabs:** "Overview" (key figures, note on a failed stage 2, language table with accuracy in words, cards last scan, tools and database with path and size), "Scan" (see B.5), "Exact check (stage 2)", "Tools".

### B.2 Explorer (`Explorer.dc.html`)

- **Three columns:** tree | details | source. With a member selected in the tree there are two: tree | header and source (the source takes the place of the facts and the member table, ADR 0066).
- **Tree:** layer → namespace (for ABAP the package, ADR 0119) → type → groups "Properties & fields" / "Methods" → members. Kind badges and counts; the selected member is highlighted.
- **Details:**
  - breadcrumb, name with kind pill and base type
  - buttons "Usages (U)", "Graph (G)", "Open in editor (E)"
  - doc text
  - metric strip with 10 values in a 5-column grid, coloured by thresholds, with tooltips
  - tabs "Members" / "Dependencies" and filter chips
  - member table with columns Name, Type/Signature, Access, CC, **Usages** (clickable count), Lines
- **Source:** file, member position, `Alt ↑↓` hint, highlighted member lines, type links, hover preview card.

### B.3 Dependencies (`Graph.dc.html`)

- **Toolbar:** Namespaces / Type focus, 1 / 2 levels, "all connections faint", "violations only", navigation hints.
- **Layer bands** (outer layers on top), namespace boxes (for ABAP the packages, ADR 0119) with type counts. The selection has a yellow ring. Outgoing edges are orange, incoming edges blue, layering violations red and dashed. A legend shows the totals.
- **Side panel:** counts; "uses" and "used by" with type pairs; violation notice; "Open in explorer (Enter)".

### B.4 Quick search (`Palette.dc.html`)

- **Overlay with input,** hit count and query time.
- **Filter chips** with prefixes `t:` `m:` `f:` `>` `@`.
- **Grouped results** (types, members, files, commands) with the match highlighted.
- **Preview pane** with doc and metrics, plus action keys (`Enter`, `Ctrl Enter`, `Alt Enter`, `Ctrl C`).
- **Footer:** navigation keys and fuzzy-search hint.

### B.5 Scan and performance (tab "Scan" of the project page, mock 23; ADR 0096)

- **Progress:** percentage, files, remaining time, throughput (files/s, lines/s), cores, memory. The page jumps to the tab when a scan of the selected project starts.
- **Steps** with state, detail, bar and duration; stage 2 is the last step of the same list.
- **Language table** with accuracy, files, lines, symbols, parse time; the files left out as a note.
- **Performance targets** with target and measured value: a window opened from the entry "Performance" of the status bar, valid for the whole app.
- The former screen `Scan.dc.html` (mock 5) is replaced; `/scan` redirects to the projects screen.

### B.6 Usages (`Usages.dc.html`)

- **Toolbar:** level Namespaces / Types / Symbol, direction (both / callers / callees), depth, "show tests", Alt+click hint.
- **Graph columns:** callers level 2 | callers level 1 | focus | calls/reads. Counts on cards; probable edges dashed; tests in violet.
- **Hit list:** kind (call / test / probable), location, code line with the symbol marked, line number; `F8` and `Enter`.
- **Side panel:** signature, counts (places, files, layers), "impact of a change", note that constants, properties and interfaces work the same, accuracy (certain vs. probable).

### B.7 Sign-in (`Login.dc.html`, team edition)

- **Card** with product name and server name. Primary button "Sign in with" the configured identity provider, divider "or local account", e-mail and password fields, second button.
- **Note** that local accounts are meant for the first admin and small setups and can be switched off once SSO works.

### B.8 Users and project grants (`Users.dc.html`)

- **Tabs** of the administration: Users, Groups and roles, Access tokens, Audit log, Single sign-on.
- **User table:** avatar, name and e-mail, global role pill, sign-in source (local / SSO), number of projects, status pill (active · invited · blocked), last activity. Search field and "Invite user".
- **Side panel** of the selected user: global role, groups, permission to register projects, open sessions, and the grant table (project, role, source: direct or group). Buttons "Reset password", "End sessions", "Block". Note that a project without a grant is invisible and that role changes end open sessions.

### B.9 Groups and roles (`Roles.dc.html`)

- **Role matrix:** permissions (`read`, `read_source`, `scan`, `annotate`, `manage`, `register_project`, `admin`) against Admin (global), Maintainer, Member, Viewer. `annotate` (ADR 0068) is held by Admin, Maintainer and Member, not by Viewer. Note that Viewer sees no source excerpts and that admin access without a grant is audited.
- **Group cards:** members, SSO claim value, grants per project.

### B.10 Access tokens (`Tokens.dc.html`)

- **Table:** name and prefix (`csk_…`), owner, scope (all projects or one project, read-only pill), expiry, last used, status (active · expired · revoked), "Revoke".
- **Created token:** shown once with copy button, expiry and the server's maximum lifetime.

### B.11 Audit log (`Audit.dc.html`)

- **Table:** time, who, action, details, result pill (success · conspicuous · failure). Search, filter, export.
- **Footer note:** hash chain verified up to entry N, retention from the server settings.

### B.12 Single sign-on (`Sso.dc.html`)

- **Provider panel:** name, issuer, client id, client secret (shows only "in keystore"), redirect URI, status, "Test connection".
- **Group mapping:** claim value to group, note that it is evaluated at every sign-in and never grants admin. Option to switch local password sign-in off.

### B.13 Settings: five tabs (`Themes.dc.html`, `SettingsTabs.html`)

The screen has five tabs on top (ADR 0098) and one search field at the end of the tab bar; the search narrows the effective settings and shows that tab.

- **Appearance:** theme cards (Hell, Petrol, Dunkel) with live miniature preview, name, short description, colour strip and "Select" or "Selected" pill; option "Follow system setting". Language select. Note that theme and language are stored per user.
- **Analysis:** the way to the layer editor; the tools for stage 2 (ADR 0033).
- **Access:** the Git logins; the editor link (read-only).
- **Parameters:** the values with their origin; numbers and switches that are not security relevant can be changed in a dialog with an explanation (mock 22, mock 45, ADR 0118, ADR 0167).
- **Info:** the configuration file that was read and the flags of the start; the way to the error codes. The version stands in the header.

### B.14 Annotations (`Annotations.dc.html`)

- **Mark "system critical" (variant B):** edge stripe and label "KRITISCH" on the row in the member table (no shield there), stripe, small shield and a count chip on groups in the tree, shield and label in the details and on diagram nodes.
- **Tree and table:** counters for notes and tasks (tasks as done/total).
- **Side panel:** tabs Info, Critical, Notes, Tasks (each with its symbol and its name; amended 2026-11-17 after the product owner found the shield alone unclear); notes with author and date, tasks with a check box, due date and assignee; buttons "Add note" and "Remove mark".
- **Second board:** the same table with the text of notes and tasks under the row (switch "Show annotations").

### B.15 Alerts (`Alerts.dc.html`)

- **Bell** in the top bar with the number of open alerts; **drawer** with the tabs Open, Changed, Removed, Done; per alert kind label (changed, removed, orphaned), symbol, what changed (for example "CC 7 → 9"), time and trigger (file watcher, Git check); orphaned alerts (target not found) are listed under "Removed" and offer "Reassign" and "Remove mark"; a cross removes an alert; "Remove all" for the current filter.
- **Second board:** the dependency map with critical nodes (stripe, label "K"), switch "Highlight critical" and "only critical and their neighbours".

### B.16 Task board (`Tasks.dc.html`)

- Page "Annotations": columns Open, In progress, Done with task cards (symbol, text, due date, assignee); filters Mine, Only critical, Due; counters for open tasks and notes.

---

## Appendix C – Glossary

| Term | Meaning |
|---|---|
| Adapter | implementation of a port for a concrete technology |
| Ca / Ce | afferent / efferent coupling: used by / uses |
| CC | cyclomatic complexity |
| Confidence | `certain` or `probable` for a resolved reference |
| Corpus | pinned test repositories with expected results |
| Full / basic tier | depth of language support |
| Instability | Ce / (Ca + Ce) |
| LOC | lines of code without blank and comment-only lines |
| Loan pattern | a resource is lent to a closure and cleaned up afterwards |
| MCP | Model Context Protocol – interface for code agents |
| MI | maintainability index (0–100), Visual Studio form, from Halstead volume, CC and LOC |
| Halstead counts | distinct and total operators and operands of one body |
| Port | trait in the application layer that the core depends on |
| Read model | precomputed query structure (CQRS) |
| SCIP | open format for compiler-precise code-intelligence indexes |
| Scan | one run that reads the changed files of a project; it creates a snapshot when something changed and confirms the newest one when nothing did |
| Snapshot | the stored result of a scan: the analysed project at one point in time; what is kept (retention) and what is compared |
