import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { currentPath, navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { openProject } from "../../shared/project/active";
import { projectRow } from "../../tests/projectRow";
import { refreshProjects } from "../projects/projects";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { QuickSearch } from "../search/QuickSearch";
import { closeSearch } from "../search/search";
import {
  applyAddress,
  comparedSides,
  pickSecond,
  setIgnoreWhiteSpace,
  showComparison,
} from "./compare";
import { notifyDataChanged, resetDataVersions } from "../../shared/live/dataVersion";
import { MERGE_MS } from "../../shared/live/consts";
import { COMMAND } from "./consts";
import { CompareScreen } from "./CompareScreen";
import type { CompareAnswer } from "./types";

useServerSession();
afterEach(() => {
  closeSearch();
  navigate("/");
});

/** The scan of a project row with the snapshot `snapshot`. */
function scanInfo(snapshot: number) {
  return { snapshot, created: 0, mode: "full", files: 1, symbols: 1, references: 0 } as const;
}

const ANSWER: CompareAnswer = {
  left: {
    symbol: 4,
    name: "Shop.Order.Total",
    kind: "method",
    path: "src/Order.cs",
    language: "csharp",
    first_line: 24,
    last_line: 26,
    lines: ["decimal Total()", "{", "return sum;"],
    tokens: [{ line: 0, start: 0, end: 7, class: "type" }],
    metrics: [{ kind: "loc", value: 13, rating: null }],
  },
  right: {
    symbol: 7,
    name: "Shop.Invoice.Total",
    kind: "method",
    path: "src/Invoice.cs",
    language: "csharp",
    first_line: 31,
    last_line: 32,
    lines: ["decimal Total()", "return Round(sum);"],
    tokens: [],
    metrics: [{ kind: "loc", value: 10, rating: null }],
  },
  similarity_percent: 91,
  rows: [
    { kind: "equal", left: 0, right: 0 },
    { kind: "removed", left: 1, right: null },
    { kind: "changed", left: 2, right: 1 },
  ],
  rows_skipped: false,
  removed: 1,
  added: 0,
  changed: 1,
};

/** The JSON body of the last call of the command. */
function bodyOf(command: string): Record<string, unknown> {
  const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith(command));
  return JSON.parse(calls[calls.length - 1]?.[1].body);
}

function shown(body: CompareAnswer = ANSWER) {
  openProject(1);
  serve({ [COMMAND.compare]: () => answer(body) });
  render(() => <CompareScreen />);
  showComparison({ symbol: 4 }, { symbol: 7 });
}

describe("the comparison of two symbols", () => {
  it("asks the command with both sides and shows figures, similarity and code", async () => {
    shown();
    expect(await screen.findByText("Shop.Order.Total ⇄ Shop.Invoice.Total")).toBeTruthy();
    expect(bodyOf(COMMAND.compare)).toEqual({
      project: 1,
      left: { symbol: 4 },
      right: { symbol: 7 },
      ignore_whitespace: false,
    });
    expect(screen.getByText("91 %")).toBeTruthy();
    expect(screen.getByText("−3")).toBeTruthy();
    expect(screen.getByText("1 only left")).toBeTruthy();
    expect(screen.getByText("1 changed")).toBeTruthy();
    expect(screen.getAllByText("decimal Total()").length).toBeGreaterThan(0);
    expect(currentPath()).toBe("/compare");
  });

  it("says when the file of a side changed since the scan (ADR 0214)", async () => {
    shown({ ...ANSWER, right: { ...ANSWER.right, stale: true } });
    expect(await screen.findByText(/The file changed since the last scan/)).toBeTruthy();
  });

  it("asks again when the sides are swapped or white space is ignored", async () => {
    shown();
    await screen.findByText("91 %");
    fireEvent.click(screen.getByRole("button", { name: "Swap sides" }));
    await waitFor(() => expect(bodyOf(COMMAND.compare).left).toEqual({ symbol: 7 }));
    fireEvent.click(screen.getByRole("switch", { name: "Ignore white space" }));
    await waitFor(() => expect(bodyOf(COMMAND.compare).ignore_whitespace).toBe(true));
  });

  it("turns the marks of the differences on and off", async () => {
    shown();
    await screen.findByText("91 %");
    const marked = () => document.querySelectorAll("[class*='cell'][class*='removed']").length;
    expect(marked()).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Side by side" }));
    expect(marked()).toBe(0);
    fireEvent.click(screen.getByRole("button", { name: "Mark differences" }));
    expect(marked()).toBeGreaterThan(0);
  });

  it("says a failure with its text", async () => {
    openProject(1);
    serve({ [COMMAND.compare]: () => answer({ code: "CMP-401" }, 409) });
    render(() => <CompareScreen />);
    showComparison({ symbol: 4 }, { symbol: 4 });
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(fetchMock).toHaveBeenCalled();
  });

  it("closes to the explorer", async () => {
    shown();
    await screen.findByText("91 %");
    fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(currentPath()).toBe(EXPLORER_ROUTE.path);
  });
});

describe("picking the second symbol", () => {
  it("opens the search for the symbols of the project and compares the one that is chosen", async () => {
    openProject(1);
    serve({
      "search.query": () =>
        answer({
          files: [],
          snapshot: 1,
          hits: [
            {
              id: 7,
              name: "Total",
              kind: "method",
              qualified_name: "Shop.Invoice.Total",
              path: "src/Invoice.cs",
              parent: 3,
              project: 1,
              project_name: "shop",
            },
            {
              id: 8,
              name: "Total",
              kind: "method",
              qualified_name: "Elsewhere.Total",
              path: "src/Other.cs",
              parent: 3,
              project: 2,
              project_name: "other",
            },
          ],
        }),
      [COMMAND.compare]: () => answer(ANSWER),
    });
    render(() => <QuickSearch />);
    pickSecond({ id: 4, name: "Shop.Order.Total" });
    const dialog = await screen.findByRole("dialog", { name: "Compare Shop.Order.Total with …" });
    fireEvent.input(within(dialog).getByRole("combobox"), { target: { value: "total" } });
    const options = await screen.findAllByRole("option");
    expect(options).toHaveLength(1);
    fireEvent.click(options[0]!);
    await waitFor(() => expect(bodyOf(COMMAND.compare).right).toEqual({ symbol: 7 }));
    expect(bodyOf(COMMAND.compare).left).toEqual({ symbol: 4 });
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("the state in the address (ADR 0157)", () => {
  it("writes the sides, white space and the plain view into the address", async () => {
    openProject(1);
    serve({ [COMMAND.compare]: () => answer(ANSWER) });
    setIgnoreWhiteSpace(false);
    showComparison({ symbol: 4 }, { symbol: 7 });
    render(() => <CompareScreen />);
    await screen.findByText("91 %");
    expect(window.location.search).toBe("?a=4&b=7");
    fireEvent.click(screen.getByRole("switch", { name: "Ignore white space" }));
    fireEvent.click(screen.getByRole("button", { name: "Side by side" }));
    await waitFor(() => expect(window.location.search).toBe("?a=4&b=7&ws=1&plain=1"));
  });

  it("takes the comparison of places from the address when the screen opens", async () => {
    openProject(1);
    serve({ [COMMAND.compare]: () => answer(ANSWER) });
    window.history.replaceState(null, "", "/compare?a=src/A.cs:1-5&b=src/B.cs:3-7&ws=1");
    render(() => <CompareScreen />);
    await screen.findByText("91 %");
    expect(bodyOf(COMMAND.compare)).toEqual({
      project: 1,
      left: { path: "src/A.cs", first_line: 1, last_line: 5 },
      right: { path: "src/B.cs", first_line: 3, last_line: 7 },
      ignore_whitespace: true,
    });
  });
});

describe("symbols in the address", () => {
  const symbols = {
    left: { symbol: 4 },
    right: { symbol: 7 },
    snapshot: 9,
    ignoreWhiteSpace: false,
    marks: true,
  };

  it("waits until the newest snapshot is known", () => {
    expect(applyAddress(symbols, null)).toBe(false);
  });

  it("names the snapshot of the choice, not the one that is newest later", async () => {
    openProject(1);
    serve({
      "projects.list": () => answer([projectRow({ id: 1, scan: scanInfo(5) })]),
      [COMMAND.compare]: () => answer(ANSWER),
    });
    await refreshProjects();
    showComparison({ symbol: 4 }, { symbol: 7 });
    render(() => <CompareScreen />);
    await screen.findByText("91 %");
    expect(window.location.search).toContain("scan=5");
    serve({
      "projects.list": () => answer([projectRow({ id: 1, scan: scanInfo(6) })]),
      [COMMAND.compare]: () => answer(ANSWER),
    });
    await refreshProjects();
    fireEvent.click(screen.getByRole("button", { name: "Swap sides" }));
    await waitFor(() => expect(bodyOf(COMMAND.compare).left).toEqual({ symbol: 7 }));
    expect(window.location.search).toContain("scan=5");
  });

  it("drops symbols that were read from an older snapshot", () => {
    openProject(1);
    const before = comparedSides();
    expect(applyAddress(symbols, 10)).toBe(true);
    expect(comparedSides()).toBe(before);
  });
});

describe("a scan that ends while the comparison is open", () => {
  it("follows the symbol by name to its new id, marks what changed and keeps the answer meanwhile", async () => {
    resetDataVersions();
    const edited: CompareAnswer = {
      ...ANSWER,
      left: { ...ANSWER.left, symbol: 40, lines: ["decimal Total()", "{", "return sum + tax;"] },
    };
    let reads = 0;
    openProject(1);
    serve({
      [COMMAND.compare]: () => answer(reads++ === 0 ? ANSWER : edited),
      [COMMAND.locate]: () => answer({ symbol: { id: 40, kind: "method" }, line: 24 }),
    });
    render(() => <CompareScreen />);
    showComparison({ symbol: 4 }, { symbol: 7 });
    await screen.findByText("return sum;");
    notifyDataChanged(1);
    await new Promise((resolve) => setTimeout(resolve, MERGE_MS * 2));
    await screen.findByText("return sum + tax;");
    expect(bodyOf(COMMAND.compare).left).toEqual({ symbol: 40 });
    expect(document.querySelectorAll("[data-mark=changed]").length).toBeGreaterThan(0);
    expect(comparedSides()?.left).toEqual({ symbol: 40 });
  });
});
