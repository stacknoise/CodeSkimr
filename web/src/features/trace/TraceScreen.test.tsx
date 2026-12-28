import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, bodyOf, callsOf, serve, useServerSession } from "../../tests/commands";
import { TraceScreen } from "./TraceScreen";
import { forgetTrace } from "./trace";
import type { TraceReport, TraceSymbol } from "./types";

useServerSession();

const ADD: TraceSymbol = {
  id: 11,
  name: "Shop.Cart.Add",
  kind: "method",
  path: "Cart.cs",
  first_line: 3,
  last_line: 6,
};
const ROUND_A: TraceSymbol = { ...ADD, id: 21, name: "Shop.Money.Round(decimal)", first_line: 1 };
const ROUND_B: TraceSymbol = {
  ...ADD,
  id: 22,
  name: "Shop.Money.Round(decimal, int)",
  first_line: 9,
};
const HEAD = "From the entry (top) to the failure (bottom)";
const TEXT = "System.Exception: boom\n   at Shop.Cart.Add() in Cart.cs:line 5";

const frame = (index: number, extra: Record<string, unknown>) => ({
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

const REPORT: TraceReport = {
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

const SOURCE = {
  path: "Cart.cs",
  first_line: 3,
  last_line: 6,
  available: true,
  truncated: false,
  lines: ["void Add()", "{", "    items.First();", "}"],
};

const handlers = (trace: () => Response) => ({
  "symbols.trace": trace,
  "explorer.source": () => answer(SOURCE),
  "snapshots.list": () => answer({ schema: 1, snapshots: [] }),
});

/** Pastes the text and presses the button. */
function paste(text = TEXT) {
  fireEvent.input(screen.getByRole("textbox", { name: "Text of the stack trace" }), {
    target: { value: text },
  });
  fireEvent.click(screen.getByRole("button", { name: "Show the way" }));
}

/** Opens the screen with the report served, pastes the text and waits for the list. */
async function openWithReport() {
  serve(handlers(() => answer(REPORT)));
  render(() => <TraceScreen />);
  paste();
  await screen.findByText(HEAD);
}

beforeEach(() => {
  forgetTrace();
  openProject(3);
  setLanguage("en");
});

describe("the screen Stack trace", () => {
  it("keeps the button off until there is a text", () => {
    serve(handlers(() => answer(REPORT)));
    render(() => <TraceScreen />);
    expect(screen.getByRole("button", { name: "Show the way" })).toBeDisabled();
  });

  it("sends the text and shows the frames from the entry to the failure", async () => {
    serve(handlers(() => answer(REPORT)));
    render(() => <TraceScreen />);
    paste();
    await screen.findByText("From the entry (top) to the failure (bottom)");
    expect(bodyOf("symbols.trace")).toEqual({ project: 3, text: TEXT });
    const names = screen
      .getAllByRole("listitem")
      .map((row) => row.textContent ?? "")
      .filter((text) => text.includes("Shop.") || text.includes("System."));
    expect(names[0]).toContain("Shop.Legacy.Map");
    expect(names[names.length - 1]).toContain("System.Linq.First");
    expect(screen.getByText("not found")).toBeInTheDocument();
    expect(screen.getByText("outside")).toBeInTheDocument();
  });

  it("opens on the code of the origin with the line of the failure marked", async () => {
    serve(handlers(() => answer(REPORT)));
    render(() => <TraceScreen />);
    paste();
    const marked = await screen.findByLabelText("Line of the failure");
    expect(marked.textContent).toContain("items.First();");
    expect(marked.textContent).toContain("5");
    expect(bodyOf("explorer.source")).toEqual({ project: 3, symbol: 11 });
  });

  it("lets the user choose between overloads and shows the chosen code", async () => {
    await openWithReport();
    fireEvent.click(screen.getByRole("button", { name: /Shop\.Money\.Round/ }));
    expect(
      await screen.findByText("Several symbols fit. Choose the one that was meant."),
    ).toBeInTheDocument();
    fireEvent.click(screen.getAllByRole("button", { name: "Show this one" })[1] as HTMLElement);
    await waitFor(() =>
      expect(callsOf("explorer.source").at(-1)).toEqual({ project: 3, symbol: 22 }),
    );
  });

  it("explains a frame that is outside or not found instead of guessing", async () => {
    await openWithReport();
    fireEvent.click(screen.getByRole("button", { name: /Shop\.Legacy\.Map/ }));
    expect(await screen.findByText(/The scan has no symbol of this name/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /System\.Linq\.First/ }));
    expect(await screen.findByText(/not part of the scan/)).toBeInTheDocument();
  });

  it("says why a text could not be read", async () => {
    serve(handlers(() => answer({ code: "TRC-101" }, 400)));
    render(() => <TraceScreen />);
    paste("hello");
    expect(await screen.findByText(/TRC-101/)).toBeInTheDocument();
  });

  it("turns off the help of the browser for the pasted text", () => {
    serve(handlers(() => answer(REPORT)));
    render(() => <TraceScreen />);
    const field = screen.getByRole("textbox", { name: "Text of the stack trace" });
    expect(field).toHaveAttribute("autocomplete", "off");
    expect(field).toHaveAttribute("autocorrect", "off");
    expect(field).toHaveAttribute("autocapitalize", "off");
  });

  it("forgets the text and the answer when another project is opened", async () => {
    await openWithReport();
    openProject(4);
    expect(await screen.findByRole("textbox", { name: "Text of the stack trace" })).toHaveValue("");
    expect(screen.queryByText(HEAD)).not.toBeInTheDocument();
  });

  it("forgets the text when the screen is left", async () => {
    serve(handlers(() => answer(REPORT)));
    const view = render(() => <TraceScreen />);
    paste();
    await screen.findByText("From the entry (top) to the failure (bottom)");
    view.unmount();
    render(() => <TraceScreen />);
    expect(screen.getByRole("textbox", { name: "Text of the stack trace" })).toHaveValue("");
  });
});
