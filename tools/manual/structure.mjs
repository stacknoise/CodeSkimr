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

/** The structure findings of one chapter text: `{ line, rule, text }`. */
export function findStructure(text, lang) {
  const names = NAMES[lang];
  const findings = [];
  const add = (line, rule, detail) => findings.push({ line, rule, text: detail });
  let fenced = false;
  text.split("\n").forEach((line, index) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    if (fenced) return;
    if (/^_(Beispiel|Example):_/.test(line)) add(index + 1, "example", `use a heading "${names.example}", not an italic paragraph`);
    if (/^\*\*(Was Sie|What you)[^*]*\*\*/.test(line)) add(index + 1, "reading aid", `the reading aid is the heading "${names.read}", not bold text`);
  });
  for (const section of sections(text)) {
    const titles = section.children.map((c) => c.title);
    if (!titles.includes(names.read)) continue;
    const roles = titles.map((title) => Object.keys(names).find((key) => names[key] === title && ORDER.includes(key)));
    section.children.forEach((c, i) => {
      if (roles[i] === undefined) add(c.line, "view section", `"${c.title}" is not part of the template of "${section.title}"`);
    });
    const known = roles.filter((role) => role !== undefined);
    const expected = ORDER.filter((role) => known.includes(role) || !OPTIONAL.has(role));
    if (known.join() !== expected.join()) {
      add(section.line, "view section", `"${section.title}" must have ${ORDER.map((role) => names[role]).join(", ")} in this order (${names.layout} and ${names.limits} are optional)`);
    }
    if (!section.intro.some(isText)) add(section.line, "view section", `"${section.title}" needs an introduction text before the first subheading`);
    const read = section.children.find((c) => c.title === names.read);
    const body = read.lines.filter((line) => line.trim() !== "");
    const head = body[0] ? body[0].split("|").map((cell) => cell.trim()).filter(Boolean) : [];
    if (head.join() !== names.head.join() || body.some((line) => !line.startsWith("|"))) {
      add(read.line, "reading aid", `"${names.read}" is one table with the columns ${names.head.join(" | ")} and nothing else`);
    }
  }
  return findings;
}

/** The number of view sections of a chapter, to compare the two languages. */
export function countViews(text, lang) {
  return sections(text).filter((section) => section.children.some((c) => c.title === NAMES[lang].read)).length;
}
