# 0264 – The licence texts of the libraries inside the program

Status: accepted (Anton, 2026-12-20, card "Ja, Seite plus Lizenztexte"; the place, a tab of the settings, 2026-12-20; variant B of mock 130, 2026-12-21). Label `blueprint-change`.

## Context

CodeSkimr is MIT-licensed and builds on 531 Rust crates, a few web libraries, two fonts and one vendored grammar (the list with versions is `docs/third-party.md`, made by `tools/third_party/generate.py`). MIT, BSD, ISC and Apache-2.0 allow use in a binary only if the copyright notice and the licence text travel with it. Until now only the two fonts had that (`/licenses/`). Measured on main (2026-12-20): 287 different licence files in the crates; 49 of the 531 crates carry no licence file in their package (for example the `objc2` family, `tree-sitter-xml`, `fluent-langneg`); all 49 are offered under MIT. The program is about 92.6 MB; the UI is embedded in it.

The programs that users install themselves for level 2 (`scip-*`, `rust-analyzer`, Node.js, the .NET SDK and so on) are not delivered by us, so no text of theirs has to travel with CodeSkimr. The image `indexer-clang` is delivered by us (ghcr.io); its texts are in the image (Ubuntu packages and `scip-clang` under `/usr/share/doc` and the release of Sourcegraph).

## Decision

1. **One file, built from the lock files.** `tools/third_party/licenses.py` writes `web/public/third-party/licenses.json` from the same sources as `docs/third-party.md`: the shipped Rust crates (all platforms, no test-only crates), the shipped web packages and what they pull in, and the vendored ABAP grammar. The file is a checked-in generated file; `--check` of the script says whether it is stale. It is part of the UI folder, so it is embedded in the program like every other UI file (`/third-party/licenses.json`).
2. **One text per package.** The text is taken from the licence files in the package. The licence expression is read as SPDX: for `OR` the option is used that the package has a file for, in the order MIT, MIT-0, ISC, BSD, Zlib, Unicode, Unlicense, CC0, 0BSD, Apache-2.0, so that a package is covered by one text and the file stays small; for `AND` every part is needed and every text is given (`(MIT OR Apache-2.0) AND Unicode-3.0` gives the MIT and the Unicode text). Where no option can be matched with a file, all files of the package are given. The file is about 445 KB (39 KB packed). A `NOTICE` file is added to an Apache text. A package without a licence file gets the standard text of its licence: for MIT the template with the line "Copyright (c) <authors of the package>", or "the authors of <name>" if it names none, never the holder of another package; for another licence (a web package whose licence lies in the repository above it) the most common text of that licence among the packages, which holds no holder. Such a group is marked "composed" and the page says so. A package without a file and without such a standard text stops the script, so nothing is left out silently.
3. **Groups by text.** Packages with the same text are one group (variant B of mock 130): 242 groups for 539 packages.
4. **The tab "Third-party" in the settings** (between "Info" and "Diagnosis") shows the groups: licence, the line with the holder, the number of libraries, the names with versions, the text folded until asked for, a search over libraries, licences and holders, and the button "Save as file" (`THIRD-PARTY-NOTICES.txt`, every text once). It reads the file with a plain `GET`; no command, no right, no new dependency. If the file is missing the tab says so.
5. **The manual** gets the chapter "Third-party software" (de: Drittanbieter-Software). The existing chapter on fonts and the route `/licenses/` stay.
6. **Upkeep.** After a change of `Cargo.lock` or `web/package-lock.json` both scripts are run (`docs/release.md`: before every RC). The scripts are not a CI check: a Dependabot pull request changes a lock file and cannot run them. The refresh before an RC regenerates both files and fails on a package that has no text.

## Consequences

- The program grows by about 0.5 % of its size, inside the 5 % of ADR 0222; the reference size is not changed.
- A new dependency whose licence has no file and no standard text stops `licenses.py`; the person who adds it adds the text to the script or picks another library.
- The notices are as exact as the packages: a crate that ships a wrong or empty licence file is shown as it ships.
- Not covered: the Ubuntu packages and `scip-clang` inside the image `indexer-clang` (their texts are in the image), and tools that users install.
