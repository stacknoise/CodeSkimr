# CodeSkimr

**Understand any code project in minutes, without reading all of it.**

CodeSkimr reads a code project once and turns it into a map you can browse: what is in it, what belongs together, who uses what, and what a change would affect. You see the result in your browser. Code agents such as Claude Code can ask the same map before they write code.

Everything stays on your computer. Your code is not uploaded anywhere, unless you switch on the optional AI explanation yourself.

<p align="center">
  <img src="docs/screenshots/explorer-hell.png" alt="The Explorer: browse the parts of a project and read the code" width="860">
</p>

## What you get

- **Find your way around.** Browse a project by its parts, search for anything, and see its source, its documentation and its size at a glance.
- **See what a change touches.** Pick a function and see who uses it, and how sure CodeSkimr is about each place. Compare two states of the project and see which uses a difference reaches.
- **See the structure.** Maps and diagrams show how the parts of a program depend on each other. You can write down rules ("the UI must not talk to the database") and get a warning when someone breaks them.
- **Spot trouble early.** Rankings show the biggest, the most complex and the unused parts. Hotspots show code that is both complicated and changed often.
- **Understand a function.** A diagram shows how one function runs. If you want, an AI explains it in plain words; this is off until you turn it on, and you see what would be sent before anything leaves your computer.
- **Help your code agents.** Agents ask CodeSkimr instead of guessing, and you tell them what they must know about your project.

<p align="center">
  <img src="docs/screenshots/code-map/code-map-hell.png" alt="The code map shows the whole project at a glance" width="420">
  <img src="docs/screenshots/hotspots/hotspots-hell.png" alt="Hotspots: complicated code that changes often" width="420">
</p>

## Which languages

C#, Java, Kotlin, Python, Rust, TypeScript, JavaScript, C, C++, PHP and Go are supported in full. ABAP, Dart, R, Ruby and Swift are supported with fewer details. How exact the "who uses this" answers are differs per language; the figures are in [Accuracy of usages](docs/accuracy.md).

CodeSkimr speaks English and German and has three looks: light, petrol and dark.

## Get started

1. **Download** the file for your system from the [releases page](https://github.com/stacknoise/CodeSkimr/releases): Windows or Linux. There is no installer; the file is the program. (A macOS version is not offered at the moment.)
2. **Start it.** On Windows, double-click the file. Windows may warn that the program is unknown, because it is not signed yet: choose "More info", then "Run anyway". On Linux, make the file executable (`chmod +x <file>`) and run it.
3. **Add your project.** Your browser opens. Press `N`, paste the folder of your project (or the address of a Git repository) and start the scan. When it is done, open the Explorer and search for something.

The manual has a [five-minute tour](docs/manual/en/index.md#getting-started-in-five-minutes). To check the download or to build CodeSkimr yourself, see [Installation](docs/manual/en/installation.md).

## Learn more

- **User manual:** [English](docs/manual/en/index.md) · [Deutsch](docs/manual/de/index.md). The manual is also built into the program.
- **Use it from a code agent:** [Set up MCP](docs/manual/en/mcp.md)
- **Use it from a terminal or in a build:** run `codeskimr --help`, see [the command line](docs/cli.md)
- **Something went wrong?** [What the error codes mean](docs/manual/en/errors.md)
- **Privacy and security:** [SECURITY.md](SECURITY.md)
- **What is new:** [CHANGELOG.md](CHANGELOG.md). New versions appear first as release candidates.

## For developers

CodeSkimr is written in Rust, with a SolidJS interface. The binding specification is [BLUEPRINT.md](BLUEPRINT.md), the rules for contributors and agents are in [CLAUDE.md](CLAUDE.md), and decisions are recorded in [docs/adr/](docs/adr/). Building from source is described in [Installation](docs/manual/en/installation.md#build); CI is described in [docs/ci.md](docs/ci.md) and releases in [docs/release.md](docs/release.md). The error code catalogue is in [docs/error-codes.md](docs/error-codes.md).

## License

[MIT](LICENSE). The libraries, programs and fonts that CodeSkimr uses, with their licences, are listed in [docs/third-party.md](docs/third-party.md).
