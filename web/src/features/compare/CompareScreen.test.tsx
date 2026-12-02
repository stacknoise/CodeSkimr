import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { currentPath, navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { QuickSearch } from "../search/QuickSearch";
import { closeSearch } from "../search/search";
import { pickSecond, showComparison } from "./compare";
import { COMMAND } from "./consts";
import { CompareScreen } from "./CompareScreen";
import type { CompareAnswer } from "./types";

useServerSession();
afterEach(() => {
  closeSearch();
  navigate("/");
});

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

  it("asks again when the sides are swapped or white space is ignored", async () => {
    shown();
    await screen.findByText("91 %");
    fireEvent.click(screen.getByRole("button", { name: "Swap sides" }));
    await waitFor(() => expect(bodyOf(COMMAND.compare).left).toEqual({ symbol: 7 }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Ignore white space" }));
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
