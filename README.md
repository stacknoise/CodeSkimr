# CodeSkimr

CodeSkimr reads a code repository once and turns it into navigable documentation: which namespaces, types and members exist, who uses them, how big and complex they are and how the parts of the program depend on each other. You browse the result in the browser, ask it from the command line or the REST API, or let a code agent ask it through MCP.

Everything runs on your machine. The server listens on `127.0.0.1` only; your code is not uploaded anywhere, unless you switch on the optional AI explanation (below).

> **Status:** 1.1 release candidates (`1.1.0-rc.*`); 1.0 is the last final release. See [CHANGELOG.md](CHANGELOG.md) and the release notes in `docs/release/`.

## What it does

**Understand**

- **Explorer and quick search** over layers, namespaces, types and members, with source, signature and documentation. Compare two symbols side by side.
- **Explanation of a function:** a flow diagram and a sequence diagram of one function, built locally from the code. Optionally an AI explanation, off by default: you choose Anthropic (with your own key) or a local model behind a loopback address such as Ollama, see exactly what would be sent before anything leaves your machine, and kept answers are reused.
- **Usages:** who uses a member and what breaks if you change it, with a mark for how sure each hit is (verified, unchecked, presumed). Optional language indexers (level 2) make usages exact; they are off until you allow them per project. A container backend (Docker or Podman, chosen per project, with a filtered network) is being prepared; no language runs in a container yet.

**See the architecture**

- **Dependency views:** map of the layers, modules, matrix, bundled edges, picture of the layers, namespaces and type focus. Layers and rules live in the project file `.codeskimr.toml`; cycles and forbidden dependencies are reported.
- **Statistics:** rankings (most used, unused, most complex), **hotspots** (files that change often and are complex, with a trend over the scans) and a **code map** of the whole project.
- **Change:** compare two snapshots and see which usages a difference hits, with a checklist of the places not touched.
- **Design patterns:** 16 classic patterns explained step by step, and where your project uses them.

**Keep the code in shape**

- **Conventions:** `codeskimr check` reports files that break the code rules (length, complexity, duplicates), in the UI and as text, JSON, Markdown or SARIF. A **baseline** remembers known findings, so only new ones are reported.
- **Instructions for agents:** write down what agents must know about your project or a folder, and review proposals of agents.
- **Notes, tasks and critical marks** on symbols, with alerts when a critical symbol changes.

**Work with agents and teams**

- **MCP server** for code agents, over standard input and output (`codeskimr mcp`) or HTTP at `/mcp` of the running app. Agents search symbols, read context, find usages and impact, find similar code and constants, check conventions and rules, and rescan.
- **HTML export** of a project as one self-contained file (`codeskimr export`), and an impact comment for pull requests.
- **Private Git repositories:** logins live in the keystore of your system and are created in the UI or with `codeskimr credential`; no secret is stored anywhere else.
- **In-app manual** (also in [docs/manual](docs/manual/en/index.md)) and a Parameters page in the settings that lists every setting with its default.

## Languages

- **Full tier:** C#, Java, Kotlin, Python, Rust, TypeScript, TSX, JavaScript, C, C++, PHP and Go. Types, members, signatures, documentation comments, visibility, metrics and references.
- **Basic tier:** ABAP (from abapGit folders; abaplint as an optional level 2 indexer), Dart, R, Ruby and Swift. Types, namespaces and functions with position, size, complexity and calls by name.
- **XAML** markup of C# projects counts as a source of usages (no symbols of its own).

Usages are measured against reference tools such as Roslyn, javac, rust-analyzer and clang, and nothing is promised that is not measured. For Python, C# and Kotlin the resolution is an approximation. Figures and method: [Accuracy of usages per language](docs/accuracy.md).

The UI and the messages come in German and English; the UI has three themes (Hell, Petrol, Dunkel).

## Install

Releases carry one single file per system (Windows x86_64, Linux x86_64, macOS Apple Silicon) with a SHA-256 sum and a GitHub provenance attestation; UI and language packs are inside. The files are not signed yet (signing is planned, date open); the manual chapter "Installation" explains the SmartScreen and Gatekeeper warnings. Otherwise build from source:

```
cd web && npm ci && npm run build && cd ..
cargo build --release --locked -p codeskimr
```

Requirements and the full steps: [installation](docs/manual/en/installation.md).

## Use

```
codeskimr                 # start the local server and open the browser
codeskimr scan <folder>   # scan a folder or a Git URL and print a summary
codeskimr check           # check files against the code rules
codeskimr mcp             # MCP over standard input and output
codeskimr --help
```

## Documentation

- User manual: [English](docs/manual/en/index.md), [Deutsch](docs/manual/de/index.md)
- [Error code catalogue](docs/error-codes.md) (generated from `errors/error-codes.toml`), explained in the manual chapter [Error codes](docs/manual/en/errors.md)
- [Accuracy of usages per language](docs/accuracy.md)
- Development: [BLUEPRINT.md](BLUEPRINT.md) is the binding specification, [CLAUDE.md](CLAUDE.md) holds the rules for contributors and agents, decisions are in [docs/adr/](docs/adr/), CI is described in [docs/ci.md](docs/ci.md), releases in [docs/release.md](docs/release.md).
- Security: [SECURITY.md](SECURITY.md)

## License

[MIT](LICENSE)

The fonts of the UI and the manual (Inter and JetBrains Mono) are under the SIL Open Font License 1.1. The program serves the licence texts at `/licenses/` (sources: [web/public/licenses](web/public/licenses)); the manual page carries them in its `fonts/` folder.

All third-party libraries and programs with their versions are listed in [docs/third-party.md](docs/third-party.md) (generated by `tools/third_party/generate.py`).
