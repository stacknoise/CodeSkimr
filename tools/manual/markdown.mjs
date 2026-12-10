// Small Markdown converter for the manual (ADR 0127). It knows exactly what the chapters use:
// headings, paragraphs, flat lists, tables, fenced code, block quotes, `code`, **bold**, *italic* and _italic_,
// links and images. Everything else is written out as plain text, and every text is escaped, so a
// chapter can never put markup or script into the page.

const ESCAPES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };

/** The text with the characters of HTML replaced. */
export function escapeHtml(text) {
  return text.replace(/[&<>"]/g, (c) => ESCAPES[c]);
}

/** The id of a heading: lower case, letters and digits, other runs become one dash. */
export function slugify(text) {
  return text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, "-")
    .replace(/^-|-$/g, "");
}

const INLINE = [
  [/`([^`]+)`/, (m) => `<code>${escapeHtml(m[1])}</code>`],
  [/!\[([^\]]*)\]\(([^)\s]+)\)/, (m, o) => o.image(m[1], m[2])],
  [/\[([^\]]+)\]\(([^)\s]+)\)/, (m, o) => o.link(inline(m[1], o), m[2])],
  [/\*\*([^*]+)\*\*/, (m, o) => `<strong>${inline(m[1], o)}</strong>`],
  [/(^|[^*\w])\*([^*\s][^*]*)\*(?!\w)/, (m, o) => `${escapeHtml(m[1])}<em>${inline(m[2], o)}</em>`],
  [/(^|[^_\w])_([^_\s][^_]*)_(?!\w)/, (m, o) => `${escapeHtml(m[1])}<em>${inline(m[2], o)}</em>`],
];

/** The inline markup of one line as HTML; `options.link` and `options.image` build the elements. */
export function inline(text, options) {
  let best = null;
  for (const [pattern, build] of INLINE) {
    const match = pattern.exec(text);
    if (match && (best === null || match.index < best.match.index)) {
      best = { match, build };
    }
  }
  if (best === null) {
    return escapeHtml(text);
  }
  const { match, build } = best;
  const before = escapeHtml(text.slice(0, match.index));
  const after = inline(text.slice(match.index + match[0].length), options);
  return before + build(match, options) + after;
}

const FENCE = /^```(\S*)\s*$/;
const HEADING = /^(#{1,3}) +(.*)$/;
const BULLET = /^[-*] +(.*)$/;
const NUMBERED = /^\d+\. +(.*)$/;
const TABLE_ROW = /^\|.*\|\s*$/;
const TABLE_RULE = /^\|[\s|:-]+\|\s*$/;
const QUOTE = /^> ?(.*)$/;

function splitRow(line) {
  return line
    .trim()
    .replace(/^\||\|$/g, "")
    .split(/(?<!\\)\|/)
    .map((cell) => cell.replace(/\\\|/g, "|").trim());
}

/** Reads blocks line by line; `state.i` is the line that is read next. */
function readBlock(lines, state, options) {
  const line = lines[state.i];
  let match;
  if ((match = FENCE.exec(line))) {
    return readCode(lines, state, match[1]);
  }
  if ((match = HEADING.exec(line))) {
    state.i += 1;
    return options.heading(match[1].length, match[2]);
  }
  if (BULLET.test(line) || NUMBERED.test(line)) {
    return readList(lines, state, options);
  }
  if (TABLE_ROW.test(line)) {
    return readTable(lines, state, options);
  }
  if (QUOTE.test(line)) {
    return readQuote(lines, state, options);
  }
  return readParagraph(lines, state, options);
}

function readCode(lines, state, language) {
  const body = [];
  state.i += 1;
  while (state.i < lines.length && !FENCE.test(lines[state.i])) {
    body.push(lines[state.i]);
    state.i += 1;
  }
  state.i += 1;
  const tag = language ? ` data-language="${escapeHtml(language)}"` : "";
  return `<pre${tag}><code>${escapeHtml(body.join("\n"))}</code></pre>`;
}

function readList(lines, state, options) {
  const ordered = NUMBERED.test(lines[state.i]);
  const pattern = ordered ? NUMBERED : BULLET;
  const items = [];
  while (state.i < lines.length && pattern.test(lines[state.i])) {
    items.push(`<li>${inline(pattern.exec(lines[state.i])[1], options)}</li>`);
    state.i += 1;
  }
  if (/^\s+([-*]|\d+\.) /.test(lines[state.i] ?? "")) {
    throw new Error(`nested list at line ${state.i + 1}: the converter reads flat lists only`);
  }
  const tag = ordered ? "ol" : "ul";
  return `<${tag}>${items.join("")}</${tag}>`;
}

function readTable(lines, state, options) {
  const rows = [];
  while (state.i < lines.length && TABLE_ROW.test(lines[state.i])) {
    if (!TABLE_RULE.test(lines[state.i])) {
      rows.push(splitRow(lines[state.i]));
    }
    state.i += 1;
  }
  const [head, ...body] = rows;
  const cell = (tag) => (text) => `<${tag}>${inline(text, options)}</${tag}>`;
  const row = (tag) => (cells) => `<tr>${cells.map(cell(tag)).join("")}</tr>`;
  const header = head.some((text) => text !== "") ? `<thead>${row("th")(head)}</thead>` : "";
  return `<div class="table"><table>${header}<tbody>${body.map(row("td")).join("")}</tbody></table></div>`;
}

function readQuote(lines, state, options) {
  const text = [];
  while (state.i < lines.length && QUOTE.test(lines[state.i])) {
    text.push(QUOTE.exec(lines[state.i])[1]);
    state.i += 1;
  }
  return `<blockquote class="note"><p>${inline(text.join(" "), options)}</p></blockquote>`;
}

function readParagraph(lines, state, options) {
  const text = [];
  const stops = [FENCE, HEADING, BULLET, NUMBERED, TABLE_ROW, QUOTE];
  while (state.i < lines.length && lines[state.i].trim() !== "") {
    if (text.length > 0 && stops.some((stop) => stop.test(lines[state.i]))) {
      break;
    }
    text.push(lines[state.i].trim());
    state.i += 1;
  }
  return `<p>${inline(text.join(" "), options)}</p>`;
}

/** Converts a chapter to HTML. `options.heading(level, text)` builds a heading (and may note it
 * for a table of contents), `options.link(html, target)` and `options.image(alt, source)` build
 * links and figures. */
export function convert(markdown, options) {
  const lines = markdown.replace(/\r\n/g, "\n").split("\n");
  const state = { i: 0 };
  const blocks = [];
  while (state.i < lines.length) {
    if (lines[state.i].trim() === "") {
      state.i += 1;
    } else {
      blocks.push(readBlock(lines, state, options));
    }
  }
  return blocks.join("\n");
}

/** The lines of a chapter text outside fenced code: `{ line, number }` with the number counted from 1. */
export function proseLines(text) {
  let fenced = false;
  const found = [];
  text.split("\n").forEach((line, index) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    if (!fenced) found.push({ line, number: index + 1 });
  });
  return found;
}
