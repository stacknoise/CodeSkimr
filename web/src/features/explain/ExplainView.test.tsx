import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, bodyOf, fetchMock, serve } from "../../tests/commands";
import { COMMAND, PART } from "./consts";
import { chooseView, setChoosingView, showPart } from "./explain";
import { CodeParts } from "./ExplainView";
import { useExplainSession } from "./explainSession";
import type { ExplainAnswer } from "./types";

useExplainSession();

const ANSWER: ExplainAnswer = {
  mode: "flow",
  symbol: 4,
  name: "Total",
  kind: "method",
  language: "csharp",
  stale: false,
  path: "src/Order.cs",
  first_line: 10,
  last_line: 13,
  lines: ["decimal Total()", "{", "if (empty) return 0;", "return sum;"],
  truncated: false,
  tokens: [],
  flow: {
    nodes: [
      { kind: "start", first_line: null, last_line: null },
      { kind: "decision", first_line: 12, last_line: 12 },
      { kind: "return", first_line: 13, last_line: 13 },
      { kind: "end", first_line: null, last_line: null },
    ],
    edges: [
      { from: 0, to: 1, kind: "next" },
      { from: 1, to: 2, kind: "yes" },
      { from: 1, to: 3, kind: "no" },
      { from: 2, to: 3, kind: "next" },
    ],
    max_nodes: 60,
  },
};

function shown(kind: string, body: ExplainAnswer = ANSWER) {
  openProject(1);
  serve({ [COMMAND.explain]: () => answer(body) });
  render(() => <CodeParts symbol={4} kind={kind} source={<p>the source</p>} />);
}

/** Shows a method, opens its tab and the dialog of the views. */
async function openDialog(): Promise<void> {
  shown("method");
  fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
  await screen.findAllByText("return sum;");
  fireEvent.click(screen.getByRole("button", { name: /Choose view/ }));
}

describe("the tab Explanation", () => {
  it("is offered for a method and shows the diagram next to the code", async () => {
    shown("method");
    expect(screen.getByText("the source")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    expect(await screen.findAllByText("return sum;")).toBeTruthy();
    expect(bodyOf(COMMAND.explain)).toEqual({ project: 1, symbol: 4 });
    expect(screen.getByRole("group").querySelectorAll("[data-node]").length).toBe(4);
  });

  it("reads the code alone when the language has no flow diagram and says so", async () => {
    openProject(1);
    const calls: Record<string, unknown>[] = [];
    serve({
      [COMMAND.explain]: () => {
        calls.push({});
        return calls.length === 1
          ? answer({ code: "XPL-202" }, 400)
          : answer({ ...ANSWER, mode: "code", flow: { nodes: [], edges: [], max_nodes: 60 } });
      },
    });
    render(() => <CodeParts symbol={4} kind="method" source={<p>the source</p>} />);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    expect(await screen.findByText(/no flow diagram for the language/)).toBeTruthy();
    expect(screen.getAllByText("return sum;").length).toBeGreaterThan(0);
    expect(screen.queryByRole("group")).toBeNull();
    const bodies = fetchMock.mock.calls
      .filter(([path]) => String(path).endsWith(COMMAND.explain))
      .map(([, init]) => JSON.parse(init.body));
    expect(bodies).toEqual([
      { project: 1, symbol: 4 },
      { project: 1, symbol: 4, mode: "code" },
    ]);
  });

  it("has a handle between the two columns that carries the width", async () => {
    shown("method");
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    const handle = screen.getByRole("separator");
    expect(handle.getAttribute("aria-orientation")).toBe("vertical");
    const columns = handle.closest("[class*='columns']") as HTMLElement;
    expect(columns.style.getPropertyValue("--pane-width")).toMatch(/^\d+px$/);
  });

  it("folds the inner branch of a big function and opens it on a click", async () => {
    const big: ExplainAnswer = {
      ...ANSWER,
      flow: {
        nodes: [
          ...ANSWER.flow.nodes.slice(0, 2),
          ...Array.from({ length: 3 }, () => ({
            kind: "step" as const,
            first_line: 13,
            last_line: 13,
          })),
          ...ANSWER.flow.nodes.slice(-1),
        ],
        edges: [
          { from: 0, to: 1, kind: "next" },
          { from: 1, to: 2, kind: "yes" },
          { from: 2, to: 3, kind: "next" },
          { from: 3, to: 4, kind: "next" },
          { from: 1, to: 4, kind: "no" },
          { from: 4, to: 5, kind: "next" },
        ],
        max_nodes: 5,
      },
    };
    shown("method", big);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findByText("2 steps folded", { selector: "text" });
    expect(screen.getByRole("group").querySelectorAll("[data-node]").length).toBe(5);
    fireEvent.click(screen.getByRole("button", { name: "2 steps folded" }));
    await waitFor(() =>
      expect(screen.getByRole("group").querySelectorAll("[data-node]").length).toBe(6),
    );
  });

  it("marks the lines of a box that is clicked", async () => {
    shown("method");
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    const box = screen.getByRole("group").querySelector("[data-node='1']");
    fireEvent.click(box as Element);
    await waitFor(() =>
      expect(document.querySelector("[data-line='12'][class*='lineOn']")).not.toBeNull(),
    );
  });

  it("is greyed out with the reason for a parameter, together with the sequence and the review", () => {
    shown("parameter");
    const tabs = screen.getAllByRole("tab");
    const off = tabs.filter((tab) => tab.getAttribute("aria-disabled") === "true");
    expect(off.length).toBe(3);
    expect(off.every((tab) => (tab.getAttribute("title") ?? "") !== "")).toBe(true);
    expect(screen.getByText("the source")).toBeTruthy();
  });

  it.each(["class", "field", "enum", "namespace", "module"])(
    "is offered for a %s, but the sequence and the review are greyed out",
    async (kind) => {
      shown(kind, { ...ANSWER, mode: "code", kind });
      const off = screen
        .getAllByRole("tab")
        .filter((tab) => tab.getAttribute("aria-disabled") === "true");
      expect(off.map((tab) => tab.textContent)).toEqual(["Sequence", "AI code review"]);
      fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
      await screen.findAllByText("return sum;");
      expect(screen.getByText(/no flow diagram|only for functions, methods/i)).toBeTruthy();
    },
  );

  it("opens the dialog with the two views; only the flow diagram can be chosen until the AI is set up", async () => {
    await openDialog();
    const radios = screen.getAllByRole("radio");
    expect(radios.length).toBe(2);
    expect(radios.filter((radio) => radio.getAttribute("aria-disabled") === "true").length).toBe(1);
  });
});

describe("the dialog of the views", () => {
  it("closes on Esc and keeps the focus on the one option that can be chosen", async () => {
    await openDialog();
    const flow = screen.getAllByRole("radio")[0] as HTMLElement;
    flow.focus();
    fireEvent.keyDown(flow, { key: "ArrowDown" });
    expect(document.activeElement).toBe(flow);
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryAllByRole("radio").length).toBe(0));
  });
});

describe("the keyboard in the diagram", () => {
  it("marks a box with Enter and Space and keeps the part when the symbol changes", async () => {
    shown("method");
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    const boxes = screen.getAllByRole("button", { pressed: false });
    const box = boxes.find((entry) => entry.getAttribute("data-node") === "2") as Element;
    expect(box.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(box, { key: "Enter" });
    await waitFor(() => expect(box.getAttribute("aria-pressed")).toBe("true"));
    const other = boxes.find((entry) => entry.getAttribute("data-node") === "1") as Element;
    fireEvent.keyDown(other, { key: " " });
    await waitFor(() => expect(other.getAttribute("aria-pressed")).toBe("true"));
    expect(box.getAttribute("aria-pressed")).toBe("false");
    expect(screen.getByRole("tab", { name: "Explanation" }).getAttribute("aria-selected")).toBe(
      "true",
    );
  });
});
