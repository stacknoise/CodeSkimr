// The chapter "Parameters" of the manual is generated, so that it cannot drift from the program:
//   keys, defaults and ranges   <- config/default.toml (the complete set of keys)
//   descriptions                <- locales/<lang>/parameters.ftl (the texts of the dialog "Change value")
//   group headings              <- locales/<lang>/settings.ftl (settings-effective-group-<table>)
//   who may change a key where  <- crates/app/src/consts.rs and crates/application/src/config/consts.rs
// `node tools/manual/parameters.mjs --write` renews docs/manual/<lang>/<file>; `check-parameters.mjs` fails when a file is stale.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const FILES = { en: "docs/manual/en/parameters.md", de: "docs/manual/de/parameter.md" };

/** Values that are a fixed choice, by key. */
const CHOICES = {
  "scan.header_language": ["auto", "c", "cpp"],
  "level2.runtime": ["native", "container"],
  "rules.cycles": ["off", "deny"],
  "explain.ai.provider": ["none", "anthropic", "local"],
  "ui.default_theme": ["hell", "petrol", "dunkel"],
};
/** Tables that are security relevant besides those the project file may not touch. */
const SECURITY_TABLES = ["server"];
/** Keys that are security relevant although their table is not. */
const SECURITY_KEYS = ["level2.enabled", "level2.runtime", "level2.compile_commands", "level2.confirm_window_cooldown_seconds", "level2.ui_cooldown_seconds"];

const T = {
  en: {
    title: "Parameters",
    intro: "The parameters are the settings of CodeSkimr: limits of a scan, thresholds of the convention checks, ports, timeouts and more. This chapter lists every one of them with its meaning, its possible values and its default. The list always matches the version you run.",
    section: "The list", open: "How to open", controls: "Controls", read: "What you can read", example: "Example", limits: "Limits",
    openText: "Open **Settings** in the left bar and choose the tab **Parameters**. It shows the same list for the running program, with the value in effect and where it comes from.",
    controlsList: [
      "**Search:** type words in the field below the tab bar. Every word must match the key, the value, the group or the explanation.",
      "**Only changed values:** a switch narrows the list to the values that differ from the default.",
      "**Change:** the button in a row opens a dialog with the explanation, the default and the buttons Cancel, Back to default and Save. A value saved there is stored in `ui-settings.json` in the data folder of the program.",
      "**Default:** the button in a row that has a saved value goes back to the default.",
      "**Locked:** a grey button means that the app does not change this value, with the reason as tooltip. Security relevant values can only be changed in the configuration file.",
    ],
    readHead: ["Question", "Answer"],
    readRows: [
      ["Which file wins?", "Later wins: the defaults, the user file `config.toml`, the project file `.codeskimr.toml` in the scanned folder, the values saved in the app, then `--set key=value` on the command line."],
      ["What does the column \"Set in\" say?", "A dash means the usual case: the value can be set in the user file `config.toml`, in the project file `.codeskimr.toml`, on the command line with `--set key=value` and in the app (dialog \"Change value\"), and the app value counts from the next start. Only a difference from this is written out."],
      ["Why is a value \"Locked\"?", "It is security relevant (it runs project code, sends source text out, opens the local server or allows dangerous address schemes in the editor link) or it deletes kept data. It stays in the configuration file."],
      ["Why does a project file not change a value?", "A scanned repository must not switch on running its own build scripts or lift a protective limit. The project file cannot change the groups {groups} and the AI explanation, and it can only lower the {count} scan limits marked \"lower only\"."],
    ],
    exampleText: "A large TypeScript project runs out of memory in the scan. In the tab Parameters you search for \"memory\", open `scan.max_memory_mb` and raise it. The value counts from the next scan. A coworker cannot raise it by committing a `.codeskimr.toml` to the repository, because the project file may only lower this limit.",
    limitsList: [
      "A key with a name that contains `token`, `secret`, `password`, `credential`, `private` or `key` is shown without its value.",
      "Lists and tables (for example layers, rules and bridges) are edited on their own screens or in the project file; the dialog changes only numbers, switches, the language of `.h` files and the three lists of the convention checks.",
    ],
    columns: ["Key", "Meaning", "Possible values", "Default", "Set in (differences only)"],
    sources: { noProject: "not in the project file", lower: "project file: lower only", app: "app: from the next scan", now: "app: counts at once", locked: "locked in the app: security relevant", lockedData: "locked in the app: deletes kept data", fileOnly: "not in the app: configuration file" },
    usual: "–",
    types: { int: "whole number", float: "number", bool: "on or off", list: "list of texts", text: "text", table: "table of entries" },
    analysis: "app: tab Analysis, from the next scan", on: "on", off: "off", empty: "empty", atMost: "at most", atLeast: "at least", between: (a, b) => `between ${a} and ${b}`, choice: "one of",
  },
  de: {
    title: "Parameter",
    intro: "Die Parameter sind die Einstellungen von CodeSkimr: Grenzen eines Scans, Schwellen der Konventionsprüfung, Ports, Zeitgrenzen und mehr. Dieses Kapitel listet jeden einzelnen mit Bedeutung, möglichen Werten und Standardwert. Die Liste passt immer zur Version, die Sie benutzen.",
    section: "Die Liste", open: "So öffnen", controls: "Bedienung", read: "Was Sie ablesen können", example: "Beispiel", limits: "Grenzen",
    openText: "Öffnen Sie in der linken Leiste **Einstellungen** und wählen Sie den Reiter **Parameter**. Er zeigt dieselbe Liste für das laufende Programm, mit dem geltenden Wert und seiner Herkunft.",
    controlsList: [
      "**Suche:** Tippen Sie Wörter in das Feld unter der Reiterleiste. Jedes Wort muss zum Schlüssel, zum Wert, zur Gruppe oder zur Erklärung passen.",
      "**Nur geänderte Werte:** Ein Schalter beschränkt die Liste auf Werte, die vom Standard abweichen.",
      "**Ändern:** Der Knopf in einer Zeile öffnet einen Dialog mit der Erklärung, dem Standardwert und den Knöpfen Abbrechen, Zurück auf Standard und Speichern. Ein dort gespeicherter Wert liegt in `ui-settings.json` im Datenordner des Programms.",
      "**Standard:** Der Knopf in einer Zeile mit gespeichertem Wert setzt auf den Standard zurück.",
      "**Gesperrt:** Ein grauer Knopf heißt, dass die App diesen Wert nicht ändert; der Grund steht im Tooltip. Sicherheitsrelevante Werte lassen sich nur in der Konfigurationsdatei ändern.",
    ],
    readHead: ["Frage", "Antwort"],
    readRows: [
      ["Welche Datei gewinnt?", "Später gewinnt: die Standardwerte, die Benutzerdatei `config.toml`, die Projektdatei `.codeskimr.toml` im gescannten Ordner, die in der App gespeicherten Werte, dann `--set Schlüssel=Wert` auf der Kommandozeile."],
      ["Was sagt die Spalte „Gesetzt in“?", "Ein Strich heißt der Normalfall: Der Wert lässt sich in der Benutzerdatei `config.toml`, in der Projektdatei `.codeskimr.toml`, auf der Kommandozeile mit `--set Schlüssel=Wert` und in der App (Dialog „Wert ändern“) setzen, und der Wert aus der App gilt ab dem nächsten Start. Nur eine Abweichung davon steht ausgeschrieben da."],
      ["Warum ist ein Wert „gesperrt“?", "Er ist sicherheitsrelevant (er führt Projektcode aus, schickt Quelltext hinaus, öffnet den lokalen Server oder erlaubt gefährliche Adress-Schemata im Editor-Link) oder er löscht aufbewahrte Daten. Er bleibt in der Konfigurationsdatei."],
      ["Warum ändert die Projektdatei einen Wert nicht?", "Ein gescanntes Repository darf nicht einschalten, dass eigene Build-Skripte laufen, und keine Schutzgrenze anheben. Die Projektdatei kann die Gruppen {groups} und die KI-Erklärung nicht ändern, und die {count} Scan-Grenzen mit „nur senken“ kann sie nur senken."],
    ],
    exampleText: "Ein großes TypeScript-Projekt geht im Scan der Speicher aus. Im Reiter Parameter suchen Sie nach „Speicher“, öffnen `scan.max_memory_mb` und erhöhen den Wert. Er gilt ab dem nächsten Scan. Ein Kollege kann ihn nicht erhöhen, indem er eine `.codeskimr.toml` ins Repository legt, denn die Projektdatei darf diese Grenze nur senken.",
    limitsList: [
      "Ein Schlüssel, dessen Name `token`, `secret`, `password`, `credential`, `private` oder `key` enthält, wird ohne Wert gezeigt.",
      "Listen und Tabellen (zum Beispiel Schichten, Regeln und Brücken) werden auf ihren eigenen Bildschirmen oder in der Projektdatei bearbeitet; der Dialog ändert nur Zahlen, Schalter, die Sprache von `.h`-Dateien und die drei Listen der Konventionsprüfung.",
    ],
    columns: ["Schlüssel", "Bedeutung", "Mögliche Werte", "Standard", "Gesetzt in (nur Abweichungen)"],
    sources: { noProject: "nicht in der Projektdatei", lower: "Projektdatei: nur senken", app: "App: ab nächstem Scan", now: "App: gilt sofort", locked: "in der App gesperrt: sicherheitsrelevant", lockedData: "in der App gesperrt: löscht Daten", fileOnly: "nicht in der App: Konfigurationsdatei" },
    usual: "–",
    types: { int: "ganze Zahl", float: "Zahl", bool: "an oder aus", list: "Liste von Texten", text: "Text", table: "Tabelle von Einträgen" },
    analysis: "App: Reiter Analyse, ab nächstem Scan", on: "an", off: "aus", empty: "leer", atMost: "höchstens", atLeast: "mindestens", between: (a, b) => `zwischen ${a} und ${b}`, choice: "eines von",
  },
};

const read = (path) => readFileSync(join(ROOT, path), "utf8").replace(/\r\n/g, "\n");

/** The keys of `config/default.toml`: `{key, raw, comment}` in file order. Needs one line per value. */
export function parseDefaults(text) {
  let table = "";
  let comment = [];
  const keys = [];
  for (const line of text.split("\n")) {
    const header = /^\[([^\]]+)\]/.exec(line);
    const entry = /^([A-Za-z0-9_-]+) = (.*)$/.exec(line);
    if (header) { table = header[1]; comment = []; } else if (entry) {
      keys.push({ key: table ? `${table}.${entry[1]}` : entry[1], raw: entry[2].trim(), comment: comment.join(" ") });
      comment = [];
    } else if (line.startsWith("#")) comment.push(line.replace(/^#\s?/, "")); else comment = [];
  }
  return keys;
}

/** A Fluent file as `{id: text}` (one line per message; `{"x"}` text placeables are resolved). */
export function parseFtl(text) {
  const texts = {};
  for (const line of text.split("\n")) {
    const m = /^([a-z0-9_-]+) = (.*)$/.exec(line);
    if (m) texts[m[1]] = m[2].replace(/\{"([^"]*)"\}/g, "$1").trim();
  }
  return texts;
}

/** A constant array of strings from a Rust file: `pub const NAME: [..; N] = [ "a", "b" ];`. */
function rustList(path, name) {
  const m = new RegExp(`const ${name}:[^=]*=\\s*&?\\[([\\s\\S]*?)\\];`).exec(read(path));
  if (!m) throw new Error(`parameters: ${name} not found in ${path}`);
  return [...m[1].replace(/\/\/[^\n]*/g, "").matchAll(/"([^"]*)"/g)].map((x) => x[1]);
}

const pairs = (list) => list.reduce((out, item, i) => (i % 2 ? out : [...out, [item, list[i + 1]]]), []);

const APP = "crates/app/src/consts.rs";
const CFG = "crates/application/src/config/consts.rs";

/** What the program says about who may change which key. */
function rules() {
  return {
    scanTables: rustList(APP, "UI_EDIT_SCAN_TABLES"),
    nowTables: rustList(APP, "UI_EDIT_NOW_TABLES"),
    startTables: rustList(APP, "UI_EDIT_START_TABLES"),
    level2: rustList(APP, "UI_EDIT_LEVEL2_KEYS"),
    level2Start: rustList(APP, "UI_EDIT_LEVEL2_START_KEYS"),
    lists: rustList(APP, "UI_EDIT_LIST_KEYS"),
    choices: rustList(APP, "UI_EDIT_CHOICE_KEYS"),
    locked: rustList(APP, "UI_EDIT_LOCKED_KEYS"),
    untrusted: rustList(CFG, "UNTRUSTED_PROJECT_TABLES"),
    untrustedSub: pairs(rustList(CFG, "UNTRUSTED_PROJECT_SUBTABLES")),
    lowerOnly: rustList(CFG, "LOWER_ONLY_SCAN_KEYS"),
  };
}

function kindOf(raw) {
  if (raw === "true" || raw === "false") return "bool";
  if (/^-?\d+$/.test(raw)) return "int";
  if (/^-?\d+\.\d+$/.test(raw)) return "float";
  if (raw.startsWith("[")) return "list";
  return "text";
}

function isUntrusted(entry, r, table) {
  return r.untrusted.includes(table) || r.untrustedSub.some(([outer, inner]) => entry.key === `${outer}.${inner}` || entry.key.startsWith(`${outer}.${inner}.`));
}

function isSettable(entry, r) {
  const kind = kindOf(entry.raw);
  if (kind === "text") return r.choices.includes(entry.key);
  return kind !== "list" || r.lists.includes(entry.key);
}

/** The words for a key the app can change: when the value counts ("" for the usual start), or null if it cannot. */
function appWord(entry, r, s) {
  const table = entry.key.split(".")[0];
  if (r.nowTables.includes(table)) return s.now;
  if (r.scanTables.includes(table) || r.level2.includes(entry.key)) return s.app;
  return r.startTables.includes(table) || r.level2Start.includes(entry.key) ? "" : null;
}

/** What the app does with a key, only when it is not the usual "changeable, from the next start"; "" otherwise. */
function appPart(entry, r, t, untrusted) {
  const table = entry.key.split(".")[0];
  const s = t.sources;
  if (r.locked.includes(entry.key)) return entry.key.startsWith("explain.ai.") ? s.locked : s.lockedData;
  if (entry.key === "level2.indexer_memory_mb") return t.analysis;
  const word = appWord(entry, r, s);
  if (word !== null && isSettable(entry, r)) return word;
  const secure = untrusted || SECURITY_TABLES.includes(table) || SECURITY_KEYS.includes(entry.key);
  return secure ? s.locked : s.fileOnly;
}

/**
 * Where a value can be set, only as far as it differs from the usual case: the user file, the project file,
 * the command line and the app (from the next start). Returns the dash for the usual case.
 */
function setIn(entry, r, t) {
  const table = entry.key.split(".")[0];
  const untrusted = isUntrusted(entry, r, table);
  const lower = !untrusted && r.lowerOnly.includes(entry.key.split(".")[1]) && table === "scan";
  const parts = [untrusted && t.sources.noProject, lower && t.sources.lower, appPart(entry, r, t, untrusted)].filter(Boolean);
  return parts.length ? parts.join("; ") : t.usual;
}

function valueOf(entry, t) {
  const choice = CHOICES[entry.key];
  const kind = kindOf(entry.raw);
  let text = choice ? `${t.choice}: ${choice.map((c) => `\`${c}\``).join(", ")}` : t.types[kind];
  const range = /At most ([\d.]+)|At least ([\d.]+)|Between ([\d.]+) and ([\d.]+)/.exec(entry.comment);
  if (range) {
    text += range[1] ? `, ${t.atMost} ${range[1]}` : range[2] ? `, ${t.atLeast} ${range[2]}` : `, ${t.between(range[3], range[4])}`;
  }
  return text;
}

function defaultOf(entry, t) {
  const { raw } = entry;
  if (raw === "true") return t.on;
  if (raw === "false") return t.off;
  if (raw === "[]") return t.empty;
  return `\`${raw.replace(/^"(.*)"$/, "$1")}\``;
}

/** The rows of the chapter: one per key; the memory limits per indexer are one row. */
function rowsOf(entries) {
  const seen = new Set();
  const rows = [];
  for (const entry of entries) {
    const key = entry.key.replace(/^(level2\.indexer_memory_mb)\..+$/, "$1");
    if (seen.has(key)) continue;
    seen.add(key);
    rows.push({ ...entry, key, shown: key === "level2.indexer_memory_mb" ? "level2.indexer_memory_mb.<indexer>" : key });
  }
  return rows;
}

const cell = (text) => text.replace(/[\\|]/g, "\\$&");
const table = (head, rows) => [`| ${head.join(" | ")} |`, `| ${head.map(() => "---").join(" | ")} |`, ...rows.map((r) => `| ${r.map(cell).join(" | ")} |`)];

/** The text of the chapter in one language. Throws when a key has no description or a table no heading. */
export function render(lang, defaults = read("config/default.toml")) {
  const t = T[lang];
  const texts = parseFtl(read(`locales/${lang}/parameters.ftl`));
  const groups = parseFtl(read(`locales/${lang}/settings.ftl`));
  const r = rules();
  const named = r.untrusted.map((table) => groups[`settings-effective-group-${table}`]).sort((a, b) => a.localeCompare(b, lang));
  const words = { groups: named.join(", "), count: String(r.lowerOnly.length) };
  const readRows = t.readRows.map((row) => row.map((c) => c.replace(/\{(groups|count)\}/g, (_, k) => words[k])));
  const byGroup = new Map();
  for (const entry of rowsOf(parseDefaults(defaults))) {
    const id = entry.key.replace(/[._]/g, "-");
    const meaning = texts[`parameter-${id}`];
    if (!meaning) throw new Error(`parameters: no text parameter-${id} in locales/${lang}/parameters.ftl for ${entry.key}`);
    const group = entry.key.split(".")[0];
    const heading = groups[`settings-effective-group-${group}`];
    if (!heading) throw new Error(`parameters: no heading settings-effective-group-${group} in locales/${lang}/settings.ftl`);
    if (!byGroup.has(heading)) byGroup.set(heading, []);
    byGroup.get(heading).push([`\`${entry.shown}\``, meaning, valueOf(entry, t), defaultOf(entry, t), setIn(entry, r, t)]);
  }
  const out = [`# ${t.title}`, "", `## ${t.section}`, "", t.intro, "", `### ${t.open}`, "", t.openText, "", `### ${t.controls}`, "", ...t.controlsList.map((l) => `- ${l}`), "",
    `### ${t.read}`, "", ...table(t.readHead, readRows), "", `### ${t.example}`, "", t.exampleText, "", `### ${t.limits}`, "", ...t.limitsList.map((l) => `- ${l}`), ""];
  const sorted = [...byGroup.keys()].sort((a, b) => a.localeCompare(b, lang));
  for (const heading of sorted) {
    out.push(`## ${heading}`, "", ...table(t.columns, byGroup.get(heading).sort((a, b) => a[0].localeCompare(b[0]))), "");
  }
  return out.join("\n");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (!process.argv.includes("--write")) throw new Error("usage: node tools/manual/parameters.mjs --write");
  for (const lang of Object.keys(FILES)) writeFileSync(join(ROOT, FILES[lang]), render(lang));
  console.log("parameters: chapters written");
}
