# 0119 – ABAP packages are the namespaces of the whole product

Status: proposed (decision of the product owner on 2026-11-28, option A of the card "Modulgraph, Schichten und Regeln bei ABAP Paketnamen"; issue #846; follow-up of ADR 0113)

## Context

ADR 0113 lets the explorer show the folder of an ABAP file as its package (`namespace = "folder"` in `language.toml`). Only the explorer does this. The module graph, the layer editor and the rules find the namespace of a symbol by its qualified name (`zcl_box=>run` has none), so for ABAP they show other names than the explorer, and a layer can not own a package: `layers.get` lists packages, but `Layer::owns` compares qualified names.

## Options

1. **Show only** (B on the card): leave graph, layers and rules as they are. Cheap, but the layer rules and the module graph, the main reason to scan an SAP system, would not work for ABAP.
2. **Give every consumer the folder** (a second path next to the qualified name: `OutlineNode::folder` everywhere). Every place that finds a namespace needs a special case; the next folder language repeats it.
3. **Make the package part of the qualified name** (chosen, A on the card). The package is a namespace like `App.Views` in C#, found by the code that exists today: the namespace graph, the module graph, `Layer::owns` and the rules all take the nearest enclosing `namespace` or `module` symbol of a qualified name.

## Decision

For a pack with `namespace = "folder"` the parsing adapter names the symbols of a file after the package of its folder:

- The package is the folder of the file relative to the starting folder of the project, its parts joined with `.` (`zfoo/zbar` is `zfoo.zbar`). A file directly in the starting folder is in the root package, which has no name, so the names start at the type.
- The module symbol of the file gets the package as its qualified name, and the names below it start with the package and `::` (`zfoo.zbar::zcl_box=>run`). All files of a package share the qualified name of their module, as the files of a C# namespace do (two symbols may share a qualified name, the id tells them apart); the namespace graph, the module graph and the layers find the package by the prefix.
- The starting folder comes from the project: the app reads `.abapgit.xml` (`STARTING_FOLDER`, default `src`; a Git project cannot read it and takes the default) and passes it to the scan, which hands it to the adapter. Without a starting folder the package is the whole folder. The starting folder is part of the naming rules that the scan records, so a changed `STARTING_FOLDER` makes the next scan a full one.
- The explorer reads the package from the qualified name like for every other language; `OutlineNode::folder` and the special case `in_package` go away. The tree is the same as today.
- The layers, the rules and the module graph need no new code; their tests and the acceptance report get ABAP cases (the corpus abap2xlsx, which is fetched at test time only).

## Consequences

- The qualified names of ABAP symbols change once. ABAP is new since 1.0 and has no released annotations; the naming rules change, so every ABAP project gets one full scan.
- A folder language is a setting of the pack plus the starting folder from the project; no language name stands in the core any more (the reviewer rule of ADR 0113, issue #846).
- Limits stay: the description of a package (`package.devc.xml`) is shown by the explorer only; a Git project uses the default starting folder; the folder logic `FULL` and `PREFIX` read the package from the path in the same way.
- The change is built in three packages: (1) the parsing adapter and the naming rule with tests on the corpus, (2) the explorer reads the package from the name and drops `folder`, (3) layers, rules, module graph and the acceptance part with ABAP cases and screenshots.
