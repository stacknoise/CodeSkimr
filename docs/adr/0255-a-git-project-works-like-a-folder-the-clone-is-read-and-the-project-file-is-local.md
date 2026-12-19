# 0255 – A Git project works like a folder: the clone is read and the project file is local

Status: accepted (by the product owner, 2026-12-18, in the thread "Code bei Git-Projekten im Explorer anzeigen").

## Context

A Git project keeps a clone in the data folder (`git/<hash of address and branch>`) from the first scan until the project is removed. The scan reads it, but the explorer did not: the source column, the code lines of the usages, the AI explanation and the flow, the comparison of two symbols and the convention check all answered "not available" for a Git project, because they only knew a project folder. The product owner expected that a Git project behaves as if the user had added a folder.

## Decision

1. **The clone is the folder.** One function (`ProjectRoots` in `crates/app`) names the folder in which the files of a project can be read: the project folder, or the clone of the last fetch. Every function that reads source text asks it. A Git project without a clone (not fetched yet, or deleted by hand) answers as before ("no source").
2. **Nothing is copied.** The source is not stored in the project database; the clone that already exists is used. It takes about twice the size of the source text on disk (a shallow clone: the files and one packed copy) and goes away with "Remove project".
3. **Everything that CodeSkimr needs lies locally.** Layers, rules, bridges, the exception list of the unused symbols, the settings of the project and both baselines (rules and conventions) of a Git project are written into a project file in the data folder, `project-files/<project number>/.codeskimr.toml` and `.codeskimr-baseline.toml`, never into the clone, because the clone is replaced by the next fetch. The folder is made when it is first written. The user (the screens Layers, Rules, Conventions, Bridges and the statistics) or an agent (`edit_architecture`) writes it; it is found by the project number, so it survives a fetch. "Remove project" deletes that one folder together with the clone (a folder project's own folder is never touched).
4. **A `.codeskimr.toml` in the repository is ignored** for a Git project: the scan, the screens and the MCP tools read only the local file. There is no merge: the local file wins as a whole, and without one the project has the defaults. `projects.list` names the file in the answer (`ignored_repo_file`) and the project page says that it is ignored. This reverses the reading of the file from the clone (PR 1878).

## Consequences

- Step 1 and 2 are the first change: explorer source, usages code, explain and flow, symbol comparison and the convention check of the UI read the clone. The tools of the MCP server that read source (`check_conventions`, `find_constants`) follow in a separate change, because they need the same lookup behind a port.
- Step 3 and 4 are the second change: the local project file, the notice in the UI and the end of reading the file from the clone. Projects that relied on the file of the repository (since PR 1878, for the second scan on) now run with the defaults until the user creates the local file; the release notes say so.
- Blueprint S-07 (CodeSkimr writes only a project file in the project folder) also holds for the local project file in the data folder: it is the project file of a project that has no folder. The statement of the rule does not change.
- The notice about an ignored repository file offers a button that takes the file over once into the local project file (`projects.adopt_repo_file`, `PRJ-112`), only while there is no local file; the user's own choice, never automatic.
- The functions that write into a project folder for other purposes (the export of the instructions, `.abapgit.xml`) stay for folder projects.
- The data folder of CodeSkimr grows by the clones; the user sees nothing new in the UI for that, the clone existed before.
