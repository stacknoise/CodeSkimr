import { fireEvent, render, screen } from "@solidjs/testing-library";
import { answer, serve } from "./commands";
import { TraceScreen } from "../features/trace/TraceScreen";
import type { TraceReport, TraceSymbol } from "../features/trace/types";

export const ADD: TraceSymbol = {
  id: 11,
  name: "Shop.Cart.Add",
  kind: "method",
  path: "Cart.cs",
  first_line: 3,
  last_line: 6,
};
export const ROUND_A: TraceSymbol = {
  ...ADD,
  id: 21,
  name: "Shop.Money.Round(decimal)",
  first_line: 1,
};
export const ROUND_B: TraceSymbol = {
  ...ADD,
  id: 22,
  name: "Shop.Money.Round(decimal, int)",
  first_line: 9,
};
export const HEAD = "From the entry (top) to the failure (bottom)";
export const TEXT = "System.Exception: boom\n   at Shop.Cart.Add() in Cart.cs:line 5";

export const frame = (index: number, extra: Record<string, unknown>) => ({
  index,
  name: `Shop.Frame${index}`,
  status: "sure",
  basis: "line",
  line: null,
  line_in_symbol: false,
  symbol: null,
  candidates: [],
  ...extra,
});

export const REPORT: TraceReport = {
  snapshot: 4,
  language: "csharp",
  cut: false,
  frames: [
    frame(0, { name: "System.Linq.First", status: "outside", basis: null }),
    frame(1, { name: "Shop.Cart.Add", symbol: ADD, line: 5, line_in_symbol: true }),
    frame(2, {
      name: "Shop.Money.Round",
      status: "choice",
      basis: "name",
      candidates: [ROUND_A, ROUND_B],
    }),
    frame(3, { name: "Shop.Legacy.Map", status: "not_found", basis: null }),
  ],
};

export const SOURCE = {
  path: "Cart.cs",
  first_line: 3,
  last_line: 6,
  available: true,
  truncated: false,
  lines: ["void Add()", "{", "    items.First();", "}"],
};

export const handlers = (trace: () => Response) => ({
  "symbols.trace": trace,
  "explorer.source": () => answer(SOURCE),
  "snapshots.list": () => answer({ schema: 1, snapshots: [] }),
});

/** Pastes the text and presses the button. */
export function paste(text = TEXT) {
  fireEvent.input(screen.getByRole("textbox", { name: "Text of the stack trace" }), {
    target: { value: text },
  });
  fireEvent.click(screen.getByRole("button", { name: "Show the way" }));
}

/** Opens the screen with the report served, pastes the text and waits for the list. */
export async function openWithReport() {
  serve(handlers(() => answer(REPORT)));
  render(() => <TraceScreen />);
  paste();
  await screen.findByText(HEAD);
}
