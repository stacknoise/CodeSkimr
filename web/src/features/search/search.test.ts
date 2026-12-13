import { describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { UI_COMMANDS } from "./commands";
import { FILTER } from "./consts";
import { buildEntries, listRows } from "./entries";
import { moveChoice, nextChip, onSearchKey } from "./keys";
import { parseQuery, snippetParts, splitMatch } from "./parse";
import { closeSearch, openSearchToPick, searchHits, searchText, typeSearch } from "./search";
import type { AnswerHit, Hit } from "./types";

const BASE_HIT = { path: "Shop.cs", parent: null, project: 1, project_name: "shop" };
const hit = (id: number, name: string, kind: string): Hit => ({
  ...BASE_HIT,
  id,
  name,
  kind,
  qualified_name: `Shop.${name}`,
});
const HITS = [hit(1, "Cart", "class"), hit(2, "Add", "method"), hit(3, "ICart", "interface")];

describe("parseQuery", () => {
  it("takes the filter from a prefix and trims the text", () => {
    expect(parseQuery("t: cart", FILTER.all)).toEqual({ filter: FILTER.types, text: "cart" });
    expect(parseQuery("m:add", FILTER.all)).toEqual({ filter: FILTER.members, text: "add" });
    expect(parseQuery(">  scan", FILTER.all)).toEqual({ filter: FILTER.commands, text: "scan" });
    expect(parseQuery("f: Cart.cs", FILTER.all)).toEqual({ filter: FILTER.files, text: "Cart.cs" });
    expect(parseQuery("@cart", FILTER.all)).toEqual({ filter: FILTER.projects, text: "cart" });
    expect(parseQuery("k: route", FILTER.all)).toEqual({ filter: FILTER.constants, text: "route" });
  });

  it("shows only the constants that the server returned for the filter k:", () => {
    const constant = hit(4, "ORDERS_ROUTE", "constant");
    const only = buildEntries([constant], [], UI_COMMANDS, {
      filter: FILTER.constants,
      text: "route",
    });
    expect(only.map((entry) => entry.label)).toEqual(["ORDERS_ROUTE"]);
  });

  it("takes the chip when there is no prefix", () => {
    expect(parseQuery(" cart ", FILTER.members)).toEqual({ filter: FILTER.members, text: "cart" });
  });
});

describe("splitMatch", () => {
  it("marks the first occurrence in any case", () => {
    expect(splitMatch("BoardBar", "bar")).toEqual({ pre: "Board", hit: "Bar", post: "" });
  });

  it("marks nothing when the text does not occur", () => {
    expect(splitMatch("Cart", "zz")).toEqual({ pre: "Cart", hit: "", post: "" });
    expect(splitMatch("Cart", "")).toEqual({ pre: "Cart", hit: "", post: "" });
  });
});

describe("buildEntries, files and all projects", () => {
  const FILE = { path: "src/Cart.cs", loc: 232, first_type: 1, project: 1, project_name: "shop" };

  it("shows the files after the members, and alone for the filter f:", () => {
    const all = buildEntries(HITS, [FILE], UI_COMMANDS, { filter: FILTER.all, text: "cart" });
    expect(all.map((entry) => entry.group)).toEqual(["types", "types", "members", "files"]);
    const only = buildEntries(HITS, [FILE], UI_COMMANDS, { filter: FILTER.files, text: "cart" });
    expect(only.map((entry) => entry.label)).toEqual(["src/Cart.cs"]);
    expect(only[0]?.file).toEqual(FILE);
  });

  it("keeps symbols and files, but no commands, for all projects", () => {
    const wide = buildEntries(HITS, [FILE], UI_COMMANDS, { filter: FILTER.projects, text: "scan" });
    expect(wide.map((entry) => entry.group)).toEqual(["types", "types", "members", "files"]);
  });
});

describe("buildEntries", () => {
  it("sorts the hits into types and members, types first", () => {
    const entries = buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.all, text: "a" });
    expect(entries.map((entry) => entry.group).slice(0, 3)).toEqual(["types", "types", "members"]);
  });

  it("keeps only one group for a filter", () => {
    const members = buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.members, text: "a" });
    expect(members.map((entry) => entry.label)).toEqual(["Add"]);
  });

  it("offers every command for a bare > and the matching ones for a text", () => {
    setLanguage("en");
    // The export is only offered with a scanned project, and none is open here.
    const always = UI_COMMANDS.filter((command) => command.available === undefined);
    expect(buildEntries([], [], UI_COMMANDS, { filter: FILTER.commands, text: "" })).toHaveLength(
      always.length,
    );
    const found = buildEntries([], [], UI_COMMANDS, { filter: FILTER.commands, text: "explorer" });
    expect(found.map((entry) => entry.command?.label)).toEqual([I18N_KEYS.NAV_EXPLORER]);
  });

  it("shows no command for an empty text under All", () => {
    expect(buildEntries([], [], UI_COMMANDS, { filter: FILTER.all, text: "" })).toEqual([]);
  });
});

describe("listRows", () => {
  it("puts a title before each group", () => {
    const rows = listRows(
      buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.all, text: "cart" }),
    );
    expect(rows.filter((row) => row.entry === null).map((row) => row.group)).toEqual([
      "types",
      "members",
    ]);
    expect(rows[0]?.entry).toBeNull();
    expect(rows[1]?.index).toBe(0);
  });
});

describe("the keys", () => {
  it("moves the choice and stops at the ends", () => {
    expect(moveChoice("ArrowDown", 0, 3)).toBe(1);
    expect(moveChoice("ArrowDown", 2, 3)).toBe(2);
    expect(moveChoice("ArrowUp", 0, 3)).toBe(0);
    expect(moveChoice("x", 0, 3)).toBe(-1);
    expect(moveChoice("ArrowDown", 0, 0)).toBe(-1);
  });

  it("changes the chip with Tab and wraps around", () => {
    expect(nextChip(FILTER.all, 1)).toBe(FILTER.types);
    expect(nextChip(FILTER.all, -1)).toBe(FILTER.explanations);
    expect(nextChip(FILTER.explanations, 1)).toBe(FILTER.all);
  });

  it("opens in the editor with Alt+Enter, in the map with Ctrl+Enter and only opens with a plain Enter", () => {
    const entries = buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.all, text: "a" });
    const press = (init: KeyboardEventInit) => {
      const actions = {
        close: vi.fn(),
        choose: vi.fn(),
        activate: vi.fn(),
        chip: vi.fn(),
        copy: vi.fn(),
        editor: vi.fn(),
        graph: vi.fn(),
      };
      const event = new KeyboardEvent("keydown", { key: "Enter", cancelable: true, ...init });
      onSearchKey(event, entries, 0, actions, false);
      return { actions, event };
    };
    const alt = press({ altKey: true });
    expect(alt.actions.editor).toHaveBeenCalledWith(entries[0]);
    expect(alt.actions.activate).not.toHaveBeenCalled();
    expect(alt.event.defaultPrevented).toBe(true);
    const plain = press({});
    expect(plain.actions.activate).toHaveBeenCalledWith(entries[0]);
    expect(plain.actions.editor).not.toHaveBeenCalled();
    const ctrl = press({ ctrlKey: true });
    expect(ctrl.actions.graph).toHaveBeenCalledWith(entries[0]);
    expect(ctrl.actions.activate).not.toHaveBeenCalled();
    const both = press({ altKey: true, ctrlKey: true });
    expect(both.actions.editor).not.toHaveBeenCalled();
    expect(both.actions.graph).not.toHaveBeenCalled();
    expect(both.actions.activate).not.toHaveBeenCalled();
  });
});

describe("a command that is not available", () => {
  it("is not offered", () => {
    const command = { label: I18N_KEYS.NAV_PROJECTS, run: () => undefined, available: () => false };
    expect(buildEntries([], [], [command], { filter: FILTER.commands, text: "" })).toEqual([]);
  });
});

describe("explanations", () => {
  const ANSWER: AnswerHit = {
    project: 1,
    project_name: "shop",
    qualified_name: "Shop.Cart.Total",
    path: "Shop.cs",
    output: "pseudocode",
    language: "de",
    snippet: "a \u0001b\u0002 c",
    outdated: false,
    target: null,
  };

  it("takes the prefix e:", () => {
    expect(parseQuery("e: Summe", FILTER.all)).toEqual({
      filter: FILTER.explanations,
      text: "Summe",
    });
  });

  it("lists the answers only for their own filter", () => {
    const own = buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.explanations, text: "x" }, [
      ANSWER,
      ANSWER,
    ]);
    expect(own.map((entry) => entry.group)).toEqual(["explanations", "explanations"]);
    expect(new Set(own.map((entry) => entry.key)).size).toBe(2);
    expect(
      buildEntries(HITS, [], UI_COMMANDS, { filter: FILTER.all, text: "x" }, [ANSWER]).some(
        (e) => e.answer,
      ),
    ).toBe(false);
  });

  it("cuts a snippet at the marks and never reads markup", () => {
    expect(snippetParts("a \u0001b\u0002 <i>c</i>")).toEqual([
      { text: "a ", found: false },
      { text: "b", found: true },
      { text: " <i>c</i>", found: false },
    ]);
    expect(snippetParts("lonely \u0002 mark")).toEqual([
      { text: "lonely ", found: false },
      { text: " mark", found: false },
    ]);
    expect(snippetParts("")).toEqual([]);
  });

  it("skips a chip that is greyed out", () => {
    const usable = (filter: string) => filter !== FILTER.explanations;
    expect(nextChip(FILTER.projects, 1, usable)).toBe(FILTER.all);
    expect(nextChip(FILTER.all, -1, usable)).toBe(FILTER.projects);
    expect(nextChip(FILTER.projects, 1)).toBe(FILTER.explanations);
  });
});

describe("a search that picks from a list", () => {
  it("narrows the given symbols by the text on the client, without asking the server", () => {
    const fetcher = vi.fn();
    vi.stubGlobal("fetch", fetcher);
    openSearchToPick({ title: "Pick", onPick: vi.fn(), candidates: HITS });
    expect(searchHits().map((one) => one.id)).toEqual([1, 2, 3]);
    typeSearch("cart");
    expect(searchText()).toBe("cart");
    expect(searchHits().map((one) => one.id)).toEqual([1, 3]);
    expect(fetcher.mock.calls.filter(([path]) => String(path).endsWith("search.query"))).toEqual(
      [],
    );
    closeSearch();
    vi.unstubAllGlobals();
  });
});
