// The interactive manual (ADR 0127): chapters switch by the address (#lang/chapter/anchor), a
// search over all text, language and theme, a table of contents of the open chapter and figures
// that follow the theme. No call to a server, no inline script: it also runs from a file.
(function () {
  "use strict";
  var KEY_LANG = "codeskimr.manual.lang";
  var KEY_THEME = "codeskimr.theme";
  var THEMES = ["hell", "petrol", "dunkel"];
  var NAV = JSON.parse(document.getElementById("nav").getAttribute("data-chapters"));
  var $ = function (id) { return document.getElementById(id); };
  var TEXTS = JSON.parse(document.body.getAttribute("data-texts"));
  var lang = "en";
  function text(key) { return TEXTS[lang][key] || TEXTS.en[key] || key; }

  // The labels of the page's own controls come from locales/<lang>/manual.ftl (baked in by the build).
  function applyTexts() {
    document.querySelectorAll("[data-text]").forEach(function (el) { el.textContent = text(el.getAttribute("data-text")); });
    document.querySelectorAll("[data-label]").forEach(function (el) { el.setAttribute("aria-label", text(el.getAttribute("data-label"))); });
    document.querySelectorAll("[data-placeholder]").forEach(function (el) { el.setAttribute("placeholder", text(el.getAttribute("data-placeholder"))); });
  }
  var slug = NAV[0].en;

  // An address inside the page: every part is percent-encoded, so nothing that came from the DOM can
  // change what the address means.
  function hashOf(id) { return "#" + id.split("/").map(encodeURIComponent).join("/"); }
  function partsOfHash() { return location.hash.slice(1).split("/").map(function (p) { try { return decodeURIComponent(p); } catch (e) { return ""; } }); }

  function store(key, value) { try { localStorage.setItem(key, value); } catch (e) { /* private mode */ } }
  function load(key) { try { return localStorage.getItem(key); } catch (e) { return null; } }

  function pickLanguage() {
    var asked = new URLSearchParams(location.search).get("lang") || partsOfHash()[0] || load(KEY_LANG) || navigator.language || "";
    return asked.slice(0, 2) === "de" ? "de" : "en";
  }

  function route() {
    var parts = partsOfHash();
    if (parts[0] === "de" || parts[0] === "en") { lang = parts[0]; }
    var known = NAV.some(function (c) { return c[lang] === parts[1]; });
    slug = known ? parts[1] : NAV[0][lang];
    return parts.length > 2 ? parts.slice(2).join("/") : "";
  }

  function renderNav() {
    var nav = $("nav");
    nav.textContent = "";
    NAV.forEach(function (c) {
      var a = document.createElement("a");
      a.href = hashOf(lang + "/" + c[lang]);
      a.textContent = c.title[lang];
      if (c[lang] === slug) { a.setAttribute("aria-current", "page"); }
      nav.appendChild(a);
    });
  }

  function renderToc(article) {
    var toc = $("toc");
    toc.textContent = "";
    var heads = article.querySelectorAll("h2");
    if (heads.length === 0) { return; }
    var title = document.createElement("b");
    title.textContent = text("toc");
    toc.appendChild(title);
    heads.forEach(function (h) {
      var a = document.createElement("a");
      a.href = hashOf(h.id);
      a.textContent = h.textContent;
      toc.appendChild(a);
    });
  }

  function renderPrevNext(article) {
    var old = article.querySelector(".pn");
    if (old) { old.remove(); }
    var i = NAV.findIndex(function (c) { return c[lang] === slug; });
    var bar = document.createElement("div");
    bar.className = "pn";
    [[i - 1, "← "], [i + 1, " →"]].forEach(function (pair, k) {
      var c = NAV[pair[0]];
      var a = document.createElement(c ? "a" : "span");
      if (c) { a.href = hashOf(lang + "/" + c[lang]); a.textContent = k === 0 ? pair[1] + c.title[lang] : c.title[lang] + pair[1]; }
      bar.appendChild(a);
    });
    article.appendChild(bar);
  }

  function theme() { return document.documentElement.getAttribute("data-theme"); }

  // The screens: img/<name>-<theme>.png. The name is checked and encoded, so the text of the page
  // cannot change which file is asked for.
  var SHOT_NAME = /^img\/([a-z0-9-]+)$/;
  function shotUrl(name, themeName) { return "img/" + encodeURIComponent(name) + "-" + encodeURIComponent(themeName) + ".png"; }

  function renderShots() {
    document.querySelectorAll("img[data-shot]").forEach(function (img) {
      var found = SHOT_NAME.exec(img.getAttribute("data-shot"));
      if (!found || THEMES.indexOf(theme()) < 0) { return; }
      var fallback = shotUrl(found[1], "petrol");
      img.onerror = function () { img.onerror = null; img.src = fallback; };
      img.src = shotUrl(found[1], theme());
    });
  }

  function show() {
    var anchor = route();
    document.documentElement.lang = lang;
    applyTexts();
    document.querySelectorAll("article").forEach(function (a) { a.hidden = a.id !== lang + "/" + slug; });
    var article = document.getElementById(lang + "/" + slug);
    document.title = article.getAttribute("data-title") + " – CodeSkimr";
    renderNav(); renderToc(article); renderPrevNext(article); renderShots();
    document.querySelectorAll("#langs button").forEach(function (b) { b.setAttribute("aria-pressed", String(b.getAttribute("data-lang") === lang)); });
    document.querySelectorAll("#themes button").forEach(function (b) { b.setAttribute("aria-pressed", String(b.getAttribute("data-set") === theme())); });
    var target = anchor ? document.getElementById(lang + "/" + slug + "/" + anchor) : null;
    if (target) { target.scrollIntoView(); } else { window.scrollTo(0, 0); }
    $("nav").classList.remove("open");
  }

  // Search: every h2 section and the intro of each chapter is one entry.
  var index = null;
  function buildIndex() {
    index = [];
    document.querySelectorAll("article").forEach(function (article) {
      var title = article.getAttribute("data-title");
      var current = { id: article.id, title: title, where: "", text: "" };
      Array.prototype.forEach.call(article.children, function (el) {
        if (el.tagName === "H2") {
          index.push(current);
          current = { id: el.id, title: title, where: el.textContent, text: el.textContent + " " };
        } else if (!el.classList.contains("pn")) {
          current.text += el.textContent + " ";
        }
      });
      index.push(current);
    });
  }

  function search(query) {
    var words = query.toLowerCase().split(/\s+/).filter(Boolean);
    if (index === null) { buildIndex(); }
    return index.filter(function (e) { return e.id.slice(0, 2) === lang; }).map(function (e) {
      var low = (e.title + " " + e.text).toLowerCase();
      if (!words.every(function (w) { return low.indexOf(w) >= 0; })) { return null; }
      var at = low.indexOf(words[0]) - e.title.length - 1;
      var rank = e.title.toLowerCase().indexOf(words[0]) >= 0 ? 0 : 1;
      return { entry: e, rank: rank, at: Math.max(0, at) };
    }).filter(Boolean).sort(function (a, b) { return a.rank - b.rank; }).slice(0, 12);
  }

  function snippet(hit, word) {
    var text = hit.entry.text, from = Math.max(0, hit.at - 30);
    var part = text.slice(from, from + 110), box = document.createElement("small");
    var at = part.toLowerCase().indexOf(word);
    if (at < 0) { box.textContent = part; return box; }
    box.append(part.slice(0, at));
    var mark = document.createElement("mark");
    mark.textContent = part.slice(at, at + word.length);
    box.append(mark, part.slice(at + word.length));
    return box;
  }

  function renderHits() {
    var hits = $("hits"), query = $("search").value.trim();
    hits.textContent = "";
    if (query === "") { hits.hidden = true; return; }
    var found = search(query);
    found.forEach(function (hit, i) {
      var a = document.createElement("a");
      a.href = hashOf(hit.entry.id);
      a.setAttribute("role", "option");
      a.setAttribute("aria-selected", String(i === 0));
      a.textContent = hit.entry.where ? hit.entry.title + " › " + hit.entry.where : hit.entry.title;
      a.appendChild(snippet(hit, query.toLowerCase().split(/\s+/)[0]));
      hits.appendChild(a);
    });
    if (found.length === 0) { var none = document.createElement("small"); none.textContent = text("nothing-found"); hits.appendChild(none); }
    hits.hidden = false;
  }

  function closeSearch() { $("hits").hidden = true; $("search").value = ""; }

  function moveHit(step) {
    var items = Array.prototype.slice.call($("hits").querySelectorAll("a"));
    var at = items.findIndex(function (a) { return a.getAttribute("aria-selected") === "true"; });
    if (items.length === 0) { return; }
    items.forEach(function (a) { a.setAttribute("aria-selected", "false"); });
    items[(at + step + items.length) % items.length].setAttribute("aria-selected", "true");
  }

  function wire() {
    $("search").addEventListener("input", renderHits);
    $("search").addEventListener("keydown", function (e) {
      if (e.key === "ArrowDown") { e.preventDefault(); moveHit(1); }
      else if (e.key === "ArrowUp") { e.preventDefault(); moveHit(-1); }
      else if (e.key === "Enter") { var s = $("hits").querySelector("[aria-selected=true]"); if (s) { s.click(); } }
      else if (e.key === "Escape") { closeSearch(); }
    });
    $("hits").addEventListener("click", closeSearch);
    document.addEventListener("keydown", function (e) {
      var typing = /INPUT|TEXTAREA/.test(document.activeElement.tagName);
      if (e.key === "/" && !typing) { e.preventDefault(); $("search").focus(); }
    });
    $("langs").addEventListener("click", function (e) {
      var to = e.target.getAttribute && e.target.getAttribute("data-lang");
      if (!to || to === lang) { return; }
      var i = NAV.findIndex(function (c) { return c[lang] === slug; });
      store(KEY_LANG, to);
      location.hash = hashOf(to + "/" + NAV[i][to]);
    });
    $("themes").addEventListener("click", function (e) {
      var to = e.target.getAttribute && e.target.getAttribute("data-set");
      if (THEMES.indexOf(to) < 0) { return; }
      document.documentElement.setAttribute("data-theme", to);
      store(KEY_THEME, to);
      show();
    });
    $("menu").addEventListener("click", function () { $("nav").classList.toggle("open"); });
    $("page").addEventListener("click", function (e) {
      if (e.target.tagName === "IMG") { var z = $("zoom"); z.firstElementChild.src = e.target.src; z.firstElementChild.alt = e.target.alt; z.showModal(); }
    });
    $("zoom").addEventListener("click", function () { $("zoom").close(); });
    window.addEventListener("hashchange", show);
  }

  lang = pickLanguage();
  if (!location.hash) { location.replace(hashOf(lang + "/" + NAV[0][lang])); }
  wire();
  show();
})();
