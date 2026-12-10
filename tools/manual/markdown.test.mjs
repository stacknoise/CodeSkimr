import assert from "node:assert/strict";
import { test } from "node:test";
import { checkComplete, readIndex } from "./build.mjs";
import { convert, escapeHtml, slugify } from "./markdown.mjs";

const options = {
  heading: (level, text) => `<h${level}>${escapeHtml(text)}</h${level}>`,
  link: (html, target) => `<a href="${target}">${html}</a>`,
  image: (alt, source) => `<img alt="${alt}" src="${source}">`,
};

test("slugify keeps letters and digits", () => {
  assert.equal(slugify("Sources and credentials"), "sources-and-credentials");
  assert.equal(slugify("Änderung: Größe"), "änderung-größe");
});

test("text is escaped, so a chapter cannot bring markup", () => {
  assert.equal(convert("a <script>x</script> & b", options), "<p>a &lt;script&gt;x&lt;/script&gt; &amp; b</p>");
});

test("inline markup", () => {
  const html = convert("**bold** `a<b` *it* [go](x.md) ![alt](p.png)", options);
  assert.equal(
    html,
    '<p><strong>bold</strong> <code>a&lt;b</code> <em>it</em> <a href="x.md">go</a> <img alt="alt" src="p.png"></p>',
  );
});

test("blocks: heading, list, code, table, quote", () => {
  const md = ["# T", "", "- a", "- b", "", "1. one", "", "```sh", "a < b", "```", "", "| H | I |", "|---|---|", "| 1 | 2 |", "", "> note"].join("\n");
  const html = convert(md, options);
  assert.match(html, /<h1>T<\/h1>/);
  assert.match(html, /<ul><li>a<\/li><li>b<\/li><\/ul>/);
  assert.match(html, /<ol><li>one<\/li><\/ol>/);
  assert.match(html, /<pre data-language="sh"><code>a &lt; b<\/code><\/pre>/);
  assert.match(html, /<th>H<\/th><th>I<\/th>.*<td>1<\/td><td>2<\/td>/s);
  assert.match(html, /<blockquote class="note"><p>note<\/p><\/blockquote>/);
});

test("a nested list is refused instead of garbled", () => {
  assert.throws(() => convert("- a\n  - b", options), /nested list/);
});

test("the index comes from the README and an unlisted chapter fails", () => {
  const rows = readIndex("| | English | Deutsch |\n|---|---|---|\n| Overview / Übersicht | [en/index.md](en/index.md) | [de/index.md](de/index.md) |");
  assert.deepEqual(rows, [{ title: { en: "Overview", de: "Übersicht" }, file: { en: "index", de: "index" } }]);
  assert.throws(() => checkComplete(rows, { en: ["index", "extra"], de: ["index"] }), /extra/);
});

test("every text of the page's own controls exists in both languages", async () => {
  const { readFileSync } = await import("node:fs");
  const { readTexts } = await import("./build.mjs");
  const texts = readTexts();
  assert.deepEqual(Object.keys(texts.en).sort(), Object.keys(texts.de).sort());
  const used = [...new Set(["manual.js", "shell.html"].flatMap((file) =>
    [...readFileSync(new URL(`./assets/${file}`, import.meta.url), "utf8").matchAll(/(?:data-(?:text|label|placeholder)="|text\(")([a-z-]+)"/g)].map((m) => m[1]),
  ))];
  assert.ok(used.length >= 8);
  for (const key of used) {
    assert.ok(texts.en[key] && texts.de[key], `missing text ${key}`);
  }
});

test("texts of a file with Windows line ends are read like those of a file with Unix line ends", async () => {
  const { parseTexts } = await import("./build.mjs");
  const unix = "# comment\nmanual-search-placeholder = Search ( / )\nmanual-menu = Menu\n";
  const windows = unix.replaceAll("\n", "\r\n");
  assert.deepEqual(parseTexts(windows), { "search-placeholder": "Search ( / )", menu: "Menu" });
  assert.deepEqual(parseTexts(windows), parseTexts(unix));
});

test("every text the page's controls use has a non-empty text and none says undefined", async () => {
  const { readTexts } = await import("./build.mjs");
  for (const [lang, texts] of Object.entries(readTexts())) {
    for (const [key, value] of Object.entries(texts)) {
      assert.ok(value.length > 0 && !/undefined/i.test(value), `${lang}: ${key}`);
    }
  }
});

test("underscore italic is converted, snake_case is left alone", () => {
  assert.equal(convert("_Beispiel:_ ein Satz", options), "<p><em>Beispiel:</em> ein Satz</p>");
  assert.equal(convert("a (_Wo ist es sicher?_) b", options), "<p>a (<em>Wo ist es sicher?</em>) b</p>");
  assert.equal(convert("scan_log und parse_timeout_ms", options), "<p>scan_log und parse_timeout_ms</p>");
});

test("no chapter shows a raw underscore marker", async () => {
  const { readdirSync, readFileSync } = await import("node:fs");
  const root = new URL("../../docs/manual/", import.meta.url);
  for (const lang of ["de", "en"]) {
    for (const file of readdirSync(new URL(`${lang}/`, root)).filter((name) => name.endsWith(".md"))) {
      const html = convert(readFileSync(new URL(`${lang}/${file}`, root), "utf8"), options);
      const text = html.replace(/<(pre|code)[^>]*>.*?<\/\1>/gs, "");
      assert.doesNotMatch(text, /(^|[\s(>])_[^\s_]/, `${lang}/${file} shows a raw underscore marker`);
    }
  }
});
