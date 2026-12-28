import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { forgetTrace } from "./trace";
import {
  ADD,
  frame,
  handlers,
  HEAD,
  paste,
  REPORT,
  ROUND_A,
  ROUND_B,
  TEXT,
} from "../../tests/trace";
import { columnsOf } from "./Diagram";
import { TraceScreen } from "./TraceScreen";
import type { TraceReport } from "./types";

useServerSession();

const SIX_DAYS = 6 * 24 * 60 * 60;
const CALLER = { id: 5, qualified_name: "Shop.Api.Pay", kind: "method", layer: "Api" };

/** The answers of the commands that tell about a symbol. */
const facts = () => ({
  "usages.query": () =>
    answer({
      symbol: { id: 11, qualified_name: ADD.name, kind: "method", layer: "Domain" },
      incoming: { total: 4, hits: [{ from: CALLER }] },
    }),
  "tests.for_symbol": () => answer({ total: 2, reach: {}, tests: [] }),
  "git_history.symbols": () =>
    answer({
      enabled: true,
      symbols: [{ id: 11, last: Math.round(Date.now() / 1000) - SIX_DAYS }],
    }),
  "git_history.blame": () =>
    answer({ state: "ready", symbols: [{ id: 11, author: "Mia Muster", share: 80 }] }),
});

beforeEach(() => {
  forgetTrace();
  openProject(3);
  setLanguage("en");
});

describe("the facts about the shown symbol", () => {
  it("names layer, callers, tests and the last change with its author", async () => {
    serve({ ...handlers(() => answer(REPORT)), ...facts() });
    render(() => <TraceScreen />);
    paste();
    expect(await screen.findByText("Domain")).toBeInTheDocument();
    expect(screen.getByText("Shop.Api.Pay")).toBeInTheDocument();
    expect(screen.getByText(/and 3 more places/)).toBeInTheDocument();
    expect(screen.getByText("reached by 2 tests")).toBeInTheDocument();
    expect(screen.getByText(/6 days ago/)).toBeInTheDocument();
    expect(await screen.findByText(/by Mia Muster/)).toBeInTheDocument();
    expect(callsOf("usages.query")[0]).toMatchObject({ project: 3, symbol: 11, way: "incoming" });
  });

  it("leaves out the row of a command that fails and keeps the others", async () => {
    const { "tests.for_symbol": _omitted, ...others } = facts();
    serve({ ...handlers(() => answer(REPORT)), ...others });
    render(() => <TraceScreen />);
    paste();
    expect(await screen.findByText("Domain")).toBeInTheDocument();
    expect(screen.queryByText("Tests")).not.toBeInTheDocument();
    expect(screen.getByText("Called by")).toBeInTheDocument();
  });
});

const CHOICE_REPORT: TraceReport = {
  ...REPORT,
  frames: [
    frame(0, {
      name: "Shop.Money.Round",
      status: "choice",
      basis: "name",
      candidates: [ROUND_A, ROUND_B],
    }),
    frame(1, { name: "Shop.Cart.Add", symbol: ADD, line: 5, line_in_symbol: true }),
  ],
};

/** Opens the choice with the callers `by_symbol` names for each candidate. */
async function openChoice(by_symbol: Record<number, number[]>) {
  serve({
    ...handlers(() => answer(CHOICE_REPORT)),
    ...facts(),
    "usages.query": () => {
      const symbol = Number(callsOf("usages.query").at(-1)?.symbol);
      const hits = (by_symbol[symbol] ?? []).map((id) => ({ from: { ...CALLER, id } }));
      return answer({
        symbol: { id: symbol, qualified_name: "x", kind: "method", layer: null },
        incoming: { total: hits.length, hits },
      });
    },
  });
  render(() => <TraceScreen />);
  paste();
  fireEvent.click(await screen.findByText("Shop.Money.Round"));
}

describe("the choice between overloads", () => {
  it("takes the overload that the caller uses and says why", async () => {
    await openChoice({ 21: [ADD.id], 22: [] });
    expect(
      await screen.findByText(/used by Shop.Cart.Add, so probably this one/),
    ).toBeInTheDocument();
    await waitFor(() => expect(callsOf("explorer.source").at(-1)).toMatchObject({ symbol: 21 }));
  });

  it("takes none where the caller uses more than one", async () => {
    await openChoice({ 21: [ADD.id], 22: [ADD.id] });
    await screen.findByText("Several symbols fit. Choose the one that was meant.");
    await waitFor(() => expect(callsOf("usages.query").length).toBeGreaterThanOrEqual(2));
    expect(screen.queryByText(/so probably this one/)).not.toBeInTheDocument();
    expect(callsOf("explorer.source").map((call) => call.symbol)).toEqual([ADD.id]);
  });
});

describe("a line that does not lie in the symbol", () => {
  it("offers another version and keeps the text for it", async () => {
    const moved: TraceReport = {
      ...REPORT,
      frames: [frame(0, { name: ADD.name, symbol: ADD, line: 99, line_in_symbol: false })],
    };
    serve(handlers(() => answer(moved)));
    render(() => <TraceScreen />);
    paste();
    fireEvent.click(await screen.findByRole("button", { name: "Choose another version" }));
    expect(await screen.findByRole("textbox", { name: "Text of the stack trace" })).toHaveValue(
      TEXT,
    );
  });
});

/** Opens the result with the layer "Domain" for every symbol, in the diagram view. */
async function openDiagram(layer: string | null = "Domain") {
  serve({ ...handlers(() => answer(REPORT)), "explorer.symbol": () => answer({ layer }) });
  render(() => <TraceScreen />);
  paste();
  await screen.findByText(HEAD);
  fireEvent.click(screen.getByRole("button", { name: "Diagram" }));
}

describe("the diagram of the way by layer", () => {
  it("sorts the steps into the layers and the groups without one", async () => {
    await openDiagram();
    await waitFor(() =>
      expect(
        screen.getAllByRole("heading", { level: 3 }).map((heading) => heading.textContent),
      ).toEqual(["Not in the scan", "No layer", "Domain", "Framework"]),
    );
    expect(screen.getByText("Layers: Domain")).toBeInTheDocument();
    expect(callsOf("explorer.symbol")[0]).toEqual({ project: 3, symbol: 11 });
  });

  it("shows the frame of a step that is clicked, with its code", async () => {
    await openDiagram();
    fireEvent.click(await screen.findByRole("button", { name: /Shop.Legacy.Map/ }));
    expect(await screen.findByText(/no symbol of this name/)).toBeInTheDocument();
  });

  it("goes back to the list and is forgotten with the answer", async () => {
    await openDiagram(null);
    fireEvent.click(screen.getByRole("button", { name: "Another stack trace" }));
    paste();
    expect(await screen.findByText(HEAD)).toBeInTheDocument();
  });

  it("orders the columns as the way meets them, from the entry to the failure", () => {
    const layers = new Map<number, string | null>([
      [1, "Domain"],
      [2, "Api"],
    ]);
    expect(columnsOf(REPORT.frames, layers)).toEqual(["missing", "Api", "Domain", "outside"]);
  });
});
