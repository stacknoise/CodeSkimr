# 0127 – The manual as an interactive page inside the program

Status: accepted (card of the product owner on 2026-11-29: "In der App, offline"; mock 49; label `blueprint-change`)

## Context

The manual (`docs/manual/de`, `docs/manual/en`, 17 chapters each) is Markdown in the repository. It is not part of a release, a user without the repository cannot read it comfortably, and it has no search, no theme and only four screens. The product owner asked for an interactive HTML page, with screens.

## Options

1. **Inside the program, offline (chosen).** The page is built in the web build and embedded with the UI. It is shown in a new tab at `/manual/index.html`, from a button in the top bar.
2. A ZIP as a release asset. The program stays as it is; the user has to find and unpack it.
3. Only on the homepage. Needs a network, and nothing is deployed there before the release.

## Decision

**Source stays Markdown.** `docs/manual/*/*.md` remain the one source (reviewable, and read on GitHub too). `docs/manual/README.md` is the index and the order; a chapter that exists in a folder but not in the index fails the build.

**Generator.** `tools/manual/build.mjs` (Node, no new dependency) converts the chapters with its own small converter (`markdown.mjs`) that knows exactly what the chapters use and escapes all text, so a chapter cannot bring markup or script. It refuses what it does not know (a nested list, an unknown link, a missing image) instead of writing it wrongly. The result is `web/dist/manual/`: `index.html` with every chapter in both languages, `manual.js`, `manual.css`, the generated `tokens.css` and `theme-init.js` of the UI, and the screens. `npm run build` runs it after the UI builds, so the manual is embedded by `crates/app/build.rs` like the other files of `web/dist`.

**Page.** Chapter navigation, search over all text (the key `/` focuses it), language (DE/EN) and theme (Hell/Petrol/Dunkel, shared with the UI through the same storage key), a table of contents of the open chapter, previous and next chapter, and figures that follow the theme and open large on a click. No call to a server: it works from a file, too. It obeys the strict CSP of the program (no inline script or style).

**Texts of the page.** The labels of the page's own controls (search, language, theme, "On this page" and so on) are in `locales/de/manual.ftl` and `locales/en/manual.ftl`; the build bakes both languages into the page, and `manual.js` switches them with the chapter language. A test checks that both files have the same keys and that every key the page uses exists. The chapters themselves are the Markdown files.

**Screens.** A chapter names a screen like `![caption](../../screenshots/<name>-petrol.png)`. The files below `docs/screenshots/` are written by the e2e tests (`UPDATE_SCREENSHOTS=1`) with demo data in the three themes, so they follow the UI. The build copies every theme variant that exists. Screens use invented data only (never a real path or a private project).

**Entry.** A `?` button left of the jobs button in the top bar opens `/manual/index.html?lang=<language of the UI>` in a new tab. The page needs no token: it is static.

**Checks.** `npm run test:manual` (converter) and `npm run manual` (the build as a check) run in the CI job of the UI.

## Consequences

- The manual is always the one that matches the program version. The program grows by about 2 MB, mostly screens.
- A change of the manual needs no code, a new chapter needs one row in `docs/manual/README.md`.
- The fonts of the UI are not copied; the page uses the system font until a later change adds them.
- A screen named in a chapter that does not exist fails the build, so a figure cannot be forgotten silently. Open (own issue): the same build for the homepage after the release.
