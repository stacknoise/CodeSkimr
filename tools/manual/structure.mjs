// Structure rule of the manual (decision of Anton 2026-12-09): every function or view of the program is
// described in the same shape, in the whole manual and in both languages. A `##` section that has a
// reading aid ("What you can read") is such a view section and holds, in this order:
//   intro text, "How to open", ["Layout"], "Controls", "What you can read" (always a table of
//   question and answer), "Example", ["Limits"].
// An example anywhere else is a heading "Example", never an italic paragraph. See docs/manual/README.md.

const NAMES = {
  de: { open: "So öffnen", layout: "Aufbau", controls: "Bedienung", read: "Was Sie ablesen können", example: "Beispiel", limits: "Grenzen", head: ["Frage", "Antwort"] },
  en: { open: "How to open", layout: "Layout", controls: "Controls", read: "What you can read", example: "Example", limits: "Limits", head: ["Question", "Answer"] },
};
const ORDER = ["open", "layout", "controls", "read", "example", "limits"];
const OPTIONAL = new Set(["layout", "limits"]);

/** The sections of a chapter: `{ title, line, children: [{ title, line, lines: [...] }], intro: [...] }` per `##`. */
function sections(text) {
  const result = [];
  let fenced = false;
  let current = null;
  let child = null;
  text.split("\n").forEach((line, index) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    const h2 = !fenced && /^## (.*)$/.exec(line);
    const h3 = !fenced && /^### (.*)$/.exec(line);
    if (h2) {
      current = { title: h2[1], line: index + 1, children: [], intro: [] };
      child = null;
      result.push(current);
    } else if (h3 && current) {
      child = { title: h3[1], line: index + 1, lines: [] };
      current.children.push(child);
    } else if (/^# /.test(line) && !fenced) {
      current = null;
      child = null;
    } else if (child) {
      child.lines.push(line);
    } else if (current) {
      current.intro.push(line);
    }
  });
  return result;
}

const isText = (line) => line.trim() !== "" && !/^(!\[|\||[-*] |\d+\. |>|```|#)/.test(line.trim());

/** Findings on single lines: an italic example paragraph and a bold reading aid. */
function lineFindings(text, names) {
  const findings = [];
  let fenced = false;
  text.split("\n").forEach((line, index) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    if (fenced) return;
    if (/^_(Beispiel|Example):_/.test(line)) findings.push({ line: index + 1, rule: "example", text: `use a heading "${names.example}", not an italic paragraph` });
    if (/^\*\*(Was Sie|What you)[^*]*\*\*/.test(line)) findings.push({ line: index + 1, rule: "reading aid", text: `the reading aid is the heading "${names.read}", not bold text` });
  });
  return findings;
}

/** Findings on the reading aid of a view section: it is one table with the fixed columns. */
function readingAidFindings(section, names) {
  const read = section.children.find((c) => c.title === names.read);
  const body = read.lines.filter((line) => line.trim() !== "");
  const head = body[0] ? body[0].split("|").map((cell) => cell.trim()).filter(Boolean) : [];
  if (head.join() === names.head.join() && body.every((line) => line.startsWith("|"))) return [];
  return [{ line: read.line, rule: "reading aid", text: `"${names.read}" is one table with the columns ${names.head.join(" | ")} and nothing else` }];
}

/** Findings on the subheadings and the introduction of a view section. */
function viewFindings(section, names) {
  const add = (line, detail) => ({ line, rule: "view section", text: detail });
  const findings = [];
  const titles = section.children.map((c) => c.title);
  const roles = titles.map((title) => Object.keys(names).find((key) => names[key] === title && ORDER.includes(key)));
  section.children.forEach((c, i) => {
    if (roles[i] === undefined) findings.push(add(c.line, `"${c.title}" is not part of the template of "${section.title}"`));
  });
  const known = roles.filter((role) => role !== undefined);
  const expected = ORDER.filter((role) => known.includes(role) || !OPTIONAL.has(role));
  if (known.join() !== expected.join()) {
    findings.push(add(section.line, `"${section.title}" must have ${ORDER.map((role) => names[role]).join(", ")} in this order (${names.layout} and ${names.limits} are optional)`));
  }
  if (!section.intro.some(isText)) findings.push(add(section.line, `"${section.title}" needs an introduction text before the first subheading`));
  return findings;
}

/** The structure findings of one chapter text: `{ line, rule, text }`. */
export function findStructure(text, lang) {
  const names = NAMES[lang];
  const findings = lineFindings(text, names);
  for (const section of sections(text)) {
    if (!section.children.some((c) => c.title === names.read)) continue;
    findings.push(...viewFindings(section, names), ...readingAidFindings(section, names));
  }
  return findings;
}

/** The number of view sections of a chapter, to compare the two languages. */
export function countViews(text, lang) {
  return sections(text).filter((section) => section.children.some((c) => c.title === NAMES[lang].read)).length;
}
