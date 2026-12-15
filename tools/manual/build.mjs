// Builds the interactive manual (ADR 0127) from docs/manual into web/dist/manual/:
// one page with every chapter in both languages, plus a script, a style sheet and the screens.
// Usage: node tools/manual/build.mjs [outDir]
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { structureFindings } from "./check-structure.mjs";
import { parameterFindings } from "./check-parameters.mjs";
import { convert, escapeHtml, slugify } from "./markdown.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const MANUAL = join(ROOT, "docs/manual");
const SHOTS = join(ROOT, "docs/screenshots");
const REPO_BLOB = "https://github.com/stacknoise/CodeSkimr/blob/main/docs/";
const LANGS = ["en", "de"];
const THEMES = ["hell", "petrol", "dunkel"];
const SHOT_THEME = "petrol";

/** The chapters in the order of docs/manual/README.md: `{title: {en, de}, file: {en, de}}`. */
export function readIndex(readme) {
  const rows = [];
  for (const line of readme.split("\n")) {
    const cells = line.split("|").map((cell) => cell.trim());
    const files = cells.slice(2, 4).map((cell) => /\]\((?:en|de)\/([^)]+)\.md\)/.exec(cell)?.[1]);
    if (cells.length >= 5 && files.every(Boolean)) {
      const [en, de] = cells[1].split(" / ");
      rows.push({ title: { en, de: de ?? en }, file: { en: files[0], de: files[1] } });
    }
  }
  return rows;
}

/** Fails if a chapter exists in the folders but not in the index (it would be missing in the app). */
export function checkComplete(rows, folderFiles) {
  for (const lang of LANGS) {
    const listed = new Set(rows.map((row) => row.file[lang]));
    for (const file of folderFiles[lang]) {
      if (!listed.has(file)) {
        throw new Error(`docs/manual/${lang}/${file}.md is not in docs/manual/README.md`);
      }
    }
  }
}

function shotFiles(source) {
  const match = /^(?:\.\.\/)+screenshots\/(.+)-petrol\.png$/.exec(source);
  if (!match) {
    throw new Error(`image ${source}: only screenshots below docs/screenshots named *-${SHOT_THEME}.png are known`);
  }
  const flat = match[1].replace(/\//g, "-");
  const files = THEMES.map((theme) => [theme, join(SHOTS, `${match[1]}-${theme}.png`)]);
  if (!existsSync(files.find(([theme]) => theme === SHOT_THEME)[1])) {
    throw new Error(`image ${source} does not exist`);
  }
  return { flat, files: files.filter(([, path]) => existsSync(path)) };
}

function makeHeading(lang, chapter) {
  return (level, text) => {
    let id = slugify(text);
    if (level === 2) {
      chapter.section = id;
    }
    // A heading that repeats in a chapter (Controls, Example, ...) gets the id of its section in front.
    if (chapter.ids.has(id) && level > 2) {
      id = `${chapter.section}-${id}`;
    }
    chapter.ids.add(id);
    if (level === 1) {
      chapter.title = text;
    } else if (level === 2) {
      chapter.headings.push({ id, text });
    }
    return `<h${level} id="${lang}/${chapter.slug}/${id}">${escapeHtml(text)}</h${level}>`;
  };
}

function chapterHref(lang, chapter, slugs, target) {
  const chapterLink = /^([a-z-]+)\.md(?:#(.+))?$/.exec(target);
  if (!chapterLink) return null;
  if (!slugs[lang].has(chapterLink[1])) {
    throw new Error(`${lang}/${chapter.slug}: link to unknown chapter ${target}`);
  }
  const anchor = chapterLink[2] ? `/${escapeHtml(chapterLink[2])}` : "";
  return `<a href="#${lang}/${chapterLink[1]}${anchor}">`;
}

function externalHref(lang, chapter, target) {
  const external = /^https:\/\//.test(target) ? target : /^(?:\.\.\/)+([a-z-]+\.md)$/.exec(target)?.[1];
  if (!external) {
    throw new Error(`${lang}/${chapter.slug}: link ${target} is not known`);
  }
  const href = external.startsWith("https://") ? external : REPO_BLOB + external;
  return `<a href="${escapeHtml(href)}" target="_blank" rel="noopener noreferrer">`;
}

function makeLink(lang, chapter, slugs) {
  return (html, target) => {
    if (target.startsWith("#")) {
      return `<a href="#${lang}/${chapter.slug}/${escapeHtml(target.slice(1))}">${html}</a>`;
    }
    const open = chapterHref(lang, chapter, slugs, target) ?? externalHref(lang, chapter, target);
    return `${open}${html}</a>`;
  };
}

function makeImage(shots) {
  return (alt, source) => {
    const shot = shotFiles(source);
    shots.set(shot.flat, shot.files);
    const caption = escapeHtml(alt);
    return `<span class="figure"><img data-shot="img/${shot.flat}" src="img/${shot.flat}-${SHOT_THEME}.png" alt="${caption}" loading="lazy"><span class="caption">${caption}</span></span>`;
  };
}

function makeOptions(lang, chapter, slugs, shots) {
  return { heading: makeHeading(lang, chapter), link: makeLink(lang, chapter, slugs), image: makeImage(shots) };
}

function readChapters(rows, lang, shots) {
  const slugs = { [lang]: new Set(rows.map((row) => row.file[lang])) };
  return rows.map((row) => {
    const chapter = { slug: row.file[lang], title: row.title[lang], headings: [], ids: new Set(), section: "" };
    const markdown = readFileSync(join(MANUAL, lang, `${chapter.slug}.md`), "utf8");
    const html = convert(markdown, makeOptions(lang, chapter, slugs, shots));
    return { ...chapter, html, label: row.title[lang] };
  });
}

function pageOf(lang, chapters) {
  const articles = chapters
    .map((c) => `<article id="${lang}/${c.slug}" data-lang="${lang}" data-title="${escapeHtml(c.label)}" hidden>${c.html}</article>`)
    .join("\n");
  return articles;
}

/** The messages of one Fluent file, `{key: text}`, from `manual-<key> = text` lines; comments start
 * with `#`. Lines may end with a carriage return (a Windows checkout), which is not part of the text. */
export function parseTexts(source) {
  const texts = {};
  for (const line of source.split(/\r?\n/)) {
    const match = /^manual-([a-z-]+) = (.+)$/.exec(line);
    if (match) {
      texts[match[1]] = match[2].trim();
    }
  }
  return texts;
}

/** The texts of the page's own controls, `{en: {key: text}, de: {...}}`, from `locales/<lang>/manual.ftl`. */
export function readTexts() {
  return Object.fromEntries(
    LANGS.map((lang) => [lang, parseTexts(readFileSync(join(ROOT, "locales", lang, "manual.ftl"), "utf8"))]),
  );
}

const SHELL = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "assets/shell.html"), "utf8");

/** The font files of the page, with the package of the UI that holds each (same files as `web/src/app/fonts.css`). */
const FONT_FILES = [
  ["inter-latin-ext-wght-normal.woff2", "inter"],
  ["inter-latin-wght-normal.woff2", "inter"],
  ["jetbrains-mono-latin-ext-wght-normal.woff2", "jetbrains-mono"],
  ["jetbrains-mono-latin-wght-normal.woff2", "jetbrains-mono"],
];

/** Copies the fonts of the UI below `out/fonts`, so the page looks like the UI and stays offline. */
function copyFonts(out) {
  mkdirSync(join(out, "fonts"), { recursive: true });
  for (const [file, name] of FONT_FILES) {
    const from = join(ROOT, "web/node_modules/@fontsource-variable", name, "files", file);
    if (!existsSync(from)) {
      throw new Error(`the font ${file} is missing: run "npm ci" in web/ first`);
    }
    copyFileSync(from, join(out, "fonts", file));
  }
}

/** The licence texts of the fonts (SIL Open Font License) travel with the font files. */
function copyFontLicenses(out) {
  const folder = join(ROOT, "web/public/licenses");
  for (const file of readdirSync(folder)) {
    copyFileSync(join(folder, file), join(out, "fonts", file));
  }
}

/** Builds everything below `out`. */
export function build(out) {
  const rows = readIndex(readFileSync(join(MANUAL, "README.md"), "utf8"));
  const folderFiles = Object.fromEntries(
    LANGS.map((lang) => [lang, readdirSync(join(MANUAL, lang)).filter((f) => f.endsWith(".md")).map((f) => basename(f, ".md"))]),
  );
  checkComplete(rows, folderFiles);
  const structure = structureFindings();
  if (structure.length > 0) {
    throw new Error(`the chapters break the structure rule (docs/manual/README.md):\n${structure.join("\n")}`);
  }
  const stale = parameterFindings();
  if (stale.length > 0) {
    throw new Error(`the chapter "Parameters" is not generated from the program (node tools/manual/parameters.mjs --write):\n${stale.join("\n")}`);
  }
  rmSync(out, { recursive: true, force: true });
  mkdirSync(join(out, "img"), { recursive: true });
  const shots = new Map();
  const articles = LANGS.map((lang) => pageOf(lang, readChapters(rows, lang, shots))).join("\n");
  for (const [flat, files] of shots) {
    for (const [theme, path] of files) {
      copyFileSync(path, join(out, "img", `${flat}-${theme}.png`));
    }
  }
  const nav = JSON.stringify(rows.map((row) => ({ en: row.file.en, de: row.file.de, title: row.title })));
  writeFileSync(join(out, "index.html"), SHELL.replace("<!--ARTICLES-->", articles).replace("<!--NAV-->", escapeHtml(nav))
      .replace("<!--TEXTS-->", escapeHtml(JSON.stringify(readTexts()))));
  for (const name of ["manual.css", "manual.js", "fonts.css"]) {
    copyFileSync(join(dirname(fileURLToPath(import.meta.url)), "assets", name), join(out, name));
  }
  copyFonts(out);
  copyFontLicenses(out);
  copyFileSync(join(ROOT, "web/src/shared/theme/tokens.css"), join(out, "tokens.css"));
  copyFileSync(join(ROOT, "web/public/theme-init.js"), join(out, "theme-init.js"));
  return { chapters: rows.length, screens: shots.size };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = resolve(process.argv[2] ?? join(ROOT, "web/dist/manual"));
  const result = build(out);
  console.log(`manual: ${result.chapters} chapters x ${LANGS.length} languages, ${result.screens} screens -> ${out}`);
}
