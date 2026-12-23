import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { currentPath, navigate } from "../../app/router";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { pendingFocus, requestFocus, type TypeFocus } from "../../shared/navigation/navigation";
import { pointer } from "../../tests/pointer";
import { ANSWER, VIEW } from "../../tests/usages";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { startView } from "./GraphView";
import type { Graph } from "./graph";
import { UsagesScreen } from "./UsagesScreen";
import { RailLink } from "../../app/Frame";
import { GRAPH_ROUTE } from "../../app/consts";
import { moveUsages, showUsages } from "../../shared/navigation/navigation";
import { clearUsages, focusSymbol } from "./usages";
import { notifyDataChanged, resetDataVersions } from "../../shared/live/dataVersion";
import { MERGE_MS } from "../../shared/live/consts";
import { hitLayout } from "./columns";
import { HIT_COLUMN_ID } from "./consts";

vi.mock("../../shared/settings/ui-config", () => ({
  uiConfig: () => ({ approximate_languages: ["python"] }),
}));

useServerSession();
afterEach(() => {
  clearUsages();
  requestFocus(null);
  navigate("/");
});

const ORDER_SYMBOL = {
  snapshot: 5,
  id: 11,
  name: "Render",
  kind: "method",
  breadcrumb: [{ id: 3, name: "CartView", kind: "class" }],
};

function shown(body: unknown = ANSWER) {
  openProject(1);
  serve({ "usages.query": () => answer(body), "explorer.symbol": () => answer(ORDER_SYMBOL) });
  showUsages(10);
  return render(() => <UsagesScreen />);
}

/** What the screen sent to `usages.query` the last time. */
function lastRequest(): Record<string, unknown> {
  const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith("usages.query"));
  return JSON.parse(calls[calls.length - 1]![1].body as string) as Record<string, unknown>;
}

const BRIDGE_LINK = {
  rule: "orders",
  kind: "route",
  contract: "GET /api/orders",
  path: "web/api.ts",
  other: { id: 90, qualified_name: "web.api.loadOrders", kind: "function", layer: null },
};

describe("UsagesScreen", () => {
  it("asks to open a project first, then to choose a symbol", async () => {
    clearUsages();
    const view = render(() => <UsagesScreen />);
    expect(await screen.findByText("No project open")).toBeTruthy();
    view.unmount();
    openProject(1);
    clearUsages();
    render(() => <UsagesScreen />);
    expect(await screen.findByText("No symbol chosen")).toBeTruthy();
  });

  it("forgets a symbol chosen in another project while the screen was closed", async () => {
    const view = shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    view.unmount();
    openProject(2);
    render(() => <UsagesScreen />);
    expect(await screen.findByText("No symbol chosen")).toBeTruthy();
    expect(focusSymbol()).toBeNull();
  });

  it("does not show the answer of another project while the new one is read", async () => {
    const view = shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    view.unmount();
    openProject(2);
    fetchMock.mockImplementation(() => new Promise<Response>(() => undefined));
    showUsages(77);
    render(() => <UsagesScreen />);
    await waitFor(() => expect(screen.queryByRole("heading", { name: "Cart.Total" })).toBeNull());
  });

  it("takes the answer of another symbol away once the new one takes long and stops the old question", async () => {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    fetchMock.mockClear();
    fetchMock.mockImplementation(() => new Promise<Response>(() => undefined));
    moveUsages(77);
    await waitFor(() => expect(fetchMock.mock.calls.length).toBe(1));
    // A quick answer would replace the old one without a flicker, so it stays for a moment.
    expect(screen.queryByRole("heading", { name: "Cart.Total" })).not.toBeNull();
    await waitFor(() => expect(screen.queryByRole("heading", { name: "Cart.Total" })).toBeNull(), {
      timeout: 3000,
    });
    moveUsages(78);
    await waitFor(() => expect(fetchMock.mock.calls.length).toBe(2));
    const first = fetchMock.mock.calls[0]![1] as { signal: AbortSignal };
    expect(first.signal.aborted).toBe(true);
  });

  it("widens the side panel and keeps the width for the next visit", async () => {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    const separators = screen.getAllByRole("separator");
    const panel = separators.find(
      (item) =>
        item.getAttribute("aria-orientation") === "vertical" &&
        !item.getAttribute("aria-label")?.startsWith("Change width of column"),
    )!;
    const before = Number(panel.getAttribute("aria-valuenow"));
    fireEvent.keyDown(panel, { key: "ArrowLeft" });
    const after = Number(panel.getAttribute("aria-valuenow"));
    expect(after).toBeGreaterThan(before);
    expect(localStorage.getItem("codeskimr.layout.usages.panel")).toBe(String(after));
  });

  it("offers no buttons to the other levels of the map", async () => {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    expect(screen.queryByRole("button", { name: "Namespaces" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Types" })).toBeNull();
  });

  it("goes back to the symbol in the explorer with the back button", async () => {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    fireEvent.click(screen.getByRole("button", { name: /Back to the symbol/ }));
    await waitFor(() => expect(currentPath()).toBe("/explorer"));
  });

  it("leads back to the symbol the user came from, not to the one moved to in the graph", async () => {
    shown();
    serve({
      "usages.query": () => answer(ANSWER),
      "explorer.symbol": () =>
        answer({ ...ORDER_SYMBOL, id: 10, kind: "class", qualified_name: "Cart", breadcrumb: [] }),
    });
    await screen.findByRole("heading", { name: "Cart.Total" });
    moveUsages(11);
    await waitFor(() => expect(focusSymbol()).toBe(11));
    fireEvent.click(screen.getByRole("button", { name: /Back to the symbol/ }));
    await waitFor(() => expect(currentPath()).toBe("/explorer"));
    expect(pendingFocus()).toEqual({ type: 10, member: null, kind: null });
  });

  it("explains the count and the layer of a card on hover", async () => {
    shown();
    const graph = await screen.findByRole("region", { name: "Usage graph" });
    expect(
      within(graph).getAllByTitle(/places in the code that use or reach this symbol/).length,
    ).toBeGreaterThan(0);
    expect(within(graph).getAllByTitle(/^Layer: /).length).toBeGreaterThan(0);
  });

  it("says on hover that a card has no layer", async () => {
    const bare = { ...ANSWER, symbol: { ...ANSWER.symbol, layer: null } };
    shown(bare);
    const graph = await screen.findByRole("region", { name: "Usage graph" });
    expect(within(graph).getAllByTitle("No layer assigned to this symbol").length).toBeGreaterThan(
      0,
    );
  });

  it("leads back to the exact place of the explorer the user left, such as the member table", async () => {
    openProject(1);
    serve({ "usages.query": () => answer(ANSWER), "explorer.symbol": () => answer(ORDER_SYMBOL) });
    showUsages(11, { type: 3, member: null, kind: null });
    render(() => <UsagesScreen />);
    await screen.findByRole("heading", { name: "Cart.Total" });
    fireEvent.click(screen.getByRole("button", { name: /Back to the symbol/ }));
    await waitFor(() => expect(currentPath()).toBe("/explorer"));
    expect(pendingFocus()).toEqual({ type: 3, member: null, kind: null });
  });

  it("keeps the graph button of the rail marked on the symbol view", async () => {
    navigate("/usages");
    render(() => <RailLink route={GRAPH_ROUTE} />);
    expect(screen.getByRole("link")).toHaveAttribute("aria-current", "page");
  });

  it("shows the symbol, the counts, the impact and the cards of the graph", async () => {
    shown();
    expect(await screen.findByRole("heading", { name: "Cart.Total" })).toBeTruthy();
    expect(screen.getByText("decimal Total()")).toBeTruthy();
    expect(screen.getByText(/reaches 5 symbols in 2 layers, 2 of them public/)).toBeTruthy();
    const graph = screen.getByRole("region", { name: "Usage graph" });
    expect(within(graph).getByText("Render")).toBeTruthy();
    expect(within(graph).getByText("Callers · level 2")).toBeTruthy();
    expect(within(graph).getByText("Value")).toBeTruthy();
  });

  it("explains the lines and the number on the cards with a legend", async () => {
    shown();
    await screen.findByText("Hits 3");
    expect(screen.getByText("calls")).toBeTruthy();
    expect(screen.getByText("uses")).toBeTruthy();
    expect(screen.getByText("presumed (via interface)")).toBeTruthy();
    expect(screen.getByText("Number = places")).toBeTruthy();
    expect(screen.getByRole("region", { name: "Hits" })).toBeTruthy();
  });

  it("shows the code line of a hit with the used symbol marked, and keeps the list without it", async () => {
    openProject(1);
    serve({
      "usages.query": () => answer(ANSWER),
      "explorer.symbol": () => answer(ORDER_SYMBOL),
      "usages.code": () =>
        answer({
          available: true,
          lines: [{ path: "src/Ui.cs", line: 40, text: "var sum = cart.Total();" }],
        }),
    });
    showUsages(10);
    render(() => <UsagesScreen />);
    const mark = await screen.findByText("Total", { selector: "mark" });
    expect(mark.tagName).toBe("MARK");
    expect(mark.parentElement?.textContent).toBe("var sum = cart.Total();");
    expect(screen.getByText("src/Ui.cs:40")).toBeTruthy();
  });

  it("shows the place of a hit in the explorer", async () => {
    shown();
    const [first] = await screen.findAllByTitle(/in the explorer$/);
    fireEvent.click(first as Element);
    await waitFor(() => expect(pendingFocus()).not.toBeNull());
  });

  it("narrows the hit list with the filter and widens a column with the keys", async () => {
    shown();
    await screen.findByText("Hits 3");
    fireEvent.input(screen.getByRole("searchbox", { name: "Filter hits" }), {
      target: { value: "handler" },
    });
    expect(await screen.findByText("Hits 1")).toBeTruthy();
    const handle = screen.getByRole("separator", {
      name: "Change width of column Kind (drag, or arrow keys)",
    });
    const before = Number(handle.getAttribute("aria-valuenow"));
    fireEvent.keyDown(handle, { key: "ArrowRight" });
    expect(Number(handle.getAttribute("aria-valuenow"))).toBeGreaterThan(before);
  });

  it("has a handle on every column, the place and the certainty column included", async () => {
    shown();
    await screen.findByText("Hits 3");
    for (const name of ["Kind", "Used in", "Code", "Place", "Certainty"]) {
      const handle = screen.getByRole("separator", {
        name: `Change width of column ${name} (drag, or arrow keys)`,
      });
      const before = Number(handle.getAttribute("aria-valuenow"));
      fireEvent.keyDown(handle, { key: "ArrowRight" });
      expect(Number(handle.getAttribute("aria-valuenow"))).toBeGreaterThan(before);
    }
  });

  it("hides and moves the columns of the hit list with the gear and keeps the symbol first", async () => {
    shown();
    await screen.findByText("Hits 3");
    const heads = () =>
      Array.from(document.querySelectorAll("[data-hit-list] button"))
        .map((button) => button.textContent?.trim() ?? "")
        .filter((text) => ["Kind", "Used in", "Code", "Place", "Certainty"].includes(text));
    expect(heads()).toEqual(["Used in", "Kind", "Code", "Place", "Certainty"]);
    fireEvent.click(screen.getByRole("button", { name: "Columns" }));
    expect(screen.getByRole("switch", { name: "Used in" }).getAttribute("aria-disabled")).toBe(
      "true",
    );
    fireEvent.click(screen.getByRole("switch", { name: "Code" }));
    expect(heads()).toEqual(["Used in", "Kind", "Place", "Certainty"]);
    expect(document.querySelectorAll("[data-hit-row]")[0]?.children.length).toBe(4);
    expect(screen.getByText("1 column hidden")).toBeTruthy();
    const grip = screen.getByRole("button", { name: /Move column Kind/ });
    fireEvent.keyDown(grip, { key: "ArrowDown" });
    fireEvent.keyDown(grip, { key: "ArrowDown" });
    expect(heads()).toEqual(["Used in", "Place", "Kind", "Certainty"]);
    fireEvent.click(screen.getAllByRole("button", { name: "Show all" })[0] as HTMLElement);
    expect(heads()).toEqual(["Used in", "Code", "Place", "Kind", "Certainty"]);
    hitLayout.place(HIT_COLUMN_ID.kind, HIT_COLUMN_ID.code);
    hitLayout.place(HIT_COLUMN_ID.place, HIT_COLUMN_ID.state);
    expect(heads()).toEqual(["Used in", "Kind", "Code", "Place", "Certainty"]);
  });

  it("lights the path of a hit in the graph when its row is clicked", async () => {
    shown();
    await screen.findByText("Hits 3");
    const graph = screen.getByRole("region", { name: "Usage graph" });
    const card = (name: string) => within(graph).getByTitle(name);
    expect(card("Shop.Ui.CartView.Render").className).not.toMatch(/dim/);
    fireEvent.click(screen.getByText("src/Handler.cs:7"));
    expect(card("Shop.App.CartHandler.Handle").className).not.toMatch(/dim/);
    expect(card("Shop.Ui.CartView.Render").className).toMatch(/dim/);
    expect(card("Shop.Cart.Total").className).not.toMatch(/dim/);
  });

  it("keeps the hit list when the code cannot be read", async () => {
    shown();
    await screen.findByText("Hits 3");
    expect(screen.getByText("src/Ui.cs:40")).toBeTruthy();
    expect(document.querySelector("mark")).toBeNull();
  });

  it("marks every hit unchecked or presumed and says that the result is preliminary", async () => {
    shown();
    await screen.findByText("Hits 3");
    expect(screen.getAllByText("unchecked (level 1)").length).toBe(2);
    expect(screen.getAllByText("presumed").length).toBeGreaterThan(0);
    expect(screen.getByText(/Level 2 has not checked these hits/)).toBeTruthy();
    expect(screen.getByText(/with a scan through MCP it never runs/)).toBeTruthy();
    expect(screen.getByText("0 places verified, 3 unchecked, 1 of them presumed.")).toBeTruthy();
    expect(
      screen.getByText(
        "Of the listed symbols, reached through verified references: 0, only through unchecked references: 5.",
      ),
    ).toBeTruthy();
  });

  it("shows a verified hit as verified", async () => {
    const verified = structuredClone(ANSWER);
    verified.incoming!.hits[0]!.verified = true;
    verified.summary = { ...verified.summary, verified: 1, unchecked: 2 };
    verified.level2 = "active";
    shown(verified);
    await screen.findByText("Hits 3");
    expect(screen.getByText("verified (level 2)")).toBeTruthy();
    // Partly checked: the sentence that says nothing was checked must not appear.
    expect(screen.queryByText(/Level 2 has not checked these hits/)).toBeNull();
    expect(screen.getByText(/Level 2 has not checked some of these hits/)).toBeTruthy();
  });

  it("narrows the list to the verified or to the presumed hits without reading again (ADR 0171)", async () => {
    const mixed = structuredClone(ANSWER);
    mixed.incoming!.hits[0]!.verified = true;
    mixed.level2 = "active";
    shown(mixed);
    await screen.findByText("Hits 3");
    expect(screen.getByText("Preliminary: 2 of 3 places are not verified")).toBeTruthy();
    const reads = () =>
      fetchMock.mock.calls.filter(([path]) => String(path).endsWith("usages.query")).length;
    const before = reads();
    fireEvent.click(screen.getByRole("button", { name: "Verified only 1" }));
    expect(await screen.findByText("Hits 1")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Presumed only 2" }));
    expect(await screen.findByText("Hits 2")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "All 3" }));
    expect(await screen.findByText("Hits 3")).toBeTruthy();
    expect(reads()).toBe(before);
    fireEvent.click(screen.getByRole("button", { name: "Verified only 1" }));
    moveUsages(VIEW.id);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: /^All/ }).getAttribute("aria-pressed")).toBe(
        "true",
      ),
    );
  });

  it("says that no hit is verified, not that nothing uses the symbol, when the filter hides all", async () => {
    shown();
    await screen.findByText("Hits 3");
    fireEvent.click(screen.getByRole("button", { name: "Verified only 0" }));
    expect(await screen.findByText(/No place is verified by level 2\./)).toBeTruthy();
    expect(screen.queryByText(/No usages found/)).toBeNull();
  });

  it("reads again with the direction, the depth and the tests of the toolbar", async () => {
    shown();
    await screen.findByText("Hits 3");
    expect(lastRequest()).toMatchObject({ project: 1, symbol: 10, way: "both", depth: 1 });
    fireEvent.click(screen.getByRole("button", { name: "who calls" }));
    await waitFor(() => expect(lastRequest().way).toBe("incoming"));
    fireEvent.change(screen.getByLabelText("Depth"), { target: { value: "0" } });
    await waitFor(() => expect(lastRequest().depth).toBe(0));
    fireEvent.click(screen.getByRole("switch", { name: "Show tests" }));
    await waitFor(() => expect(lastRequest().include_tests).toBe(false));
  });

  it("names the callee of an outgoing hit and opens it, not the symbol in focus", async () => {
    shown({ ...ANSWER, incoming: null });
    await screen.findByText("Hits 1");
    const list = screen.getByText("Hits 1").closest("div")!.parentElement!;
    expect(within(list).getByText("Value")).toBeTruthy();
    expect(within(list).getByText("Shop.Domain.Price")).toBeTruthy();
    fireEvent.keyDown(document.body, { key: "F8" });
    fireEvent.keyDown(document.body, { key: "Enter" });
    await waitFor(() => expect(currentPath()).toBe("/explorer"));
    expect((pendingFocus() as TypeFocus | null)?.member).toBe(14);
  });

  it("warns about missing indexers also on an empty list", async () => {
    shown({ ...ANSWER, incoming: { total: 0, hits: [] }, outgoing: null });
    expect(await screen.findByText(/does not rule out usages that were missed/)).toBeTruthy();
  });

  it("shows a clicked card in the side panel and makes a double-clicked card the focus", async () => {
    shown();
    const first = fetchMock.getMockImplementation()!;
    fetchMock.mockImplementation((path: string, init: RequestInit) =>
      String(path).endsWith("usages.query") && String(init?.body).includes('"symbol":11')
        ? Promise.resolve(answer({ ...ANSWER, symbol: VIEW, signature: "void Render()" }))
        : first(path, init),
    );
    const graph = await screen.findByRole("region", { name: "Usage graph" });
    fireEvent.click(within(graph).getByText("Render"));
    expect(await screen.findByText("void Render()")).toBeTruthy();
    expect(focusSymbol()).not.toBe(11);
    fireEvent.dblClick(within(graph).getByText("Render"));
    await waitFor(() => expect(focusSymbol()).toBe(11));
  });

  it("shows the description before the impact", async () => {
    shown();
    const title = await screen.findByRole("heading", { name: "Description" });
    expect(screen.getByText("The total of the cart, tax included.")).toBeTruthy();
    const impact = screen.getByRole("heading", { name: "Impact of a change" });
    expect(title.compareDocumentPosition(impact) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("leaves the description out when the code has none", async () => {
    shown({ ...ANSWER, doc: null });
    await screen.findByRole("heading", { name: "Impact of a change" });
    expect(screen.queryByRole("heading", { name: "Description" })).toBeNull();
  });

  it("steps through the hits with F8 and opens the selected one in the explorer", async () => {
    shown();
    await screen.findByText("Hits 3");
    fireEvent.keyDown(document.body, { key: "F8" });
    fireEvent.keyDown(document.body, { key: "Enter" });
    await waitFor(() => expect(currentPath()).toBe("/explorer"));
    expect(pendingFocus()).toEqual({ type: 3, member: 11, kind: "method" });
  });

  it("says that nothing uses the symbol", async () => {
    shown({
      ...ANSWER,
      incoming: { total: 0, hits: [] },
      outgoing: null,
      impact: { total: 0, public_interfaces: 0, verified: 0, unchecked: 0, layers: [] },
    });
    expect(await screen.findByText(/No usages found/)).toBeTruthy();
    expect(screen.getByText("A change reaches no other symbol.")).toBeTruthy();
  });

  it("shows the message of a failed read", async () => {
    openProject(1);
    serve({ "usages.query": () => answer({ code: "MCP-202" }, 404) });
    showUsages(10);
    render(() => <UsagesScreen />);
    expect((await screen.findByRole("alert")).textContent).toBeTruthy();
    expect(screen.getByRole("button", { name: /Back to the symbol/ })).toBeTruthy();
  });

  it("speaks German", async () => {
    setLanguage("de");
    shown();
    expect(await screen.findByText("Fundstellen 3")).toBeTruthy();
    expect(screen.getAllByText("ungeprüft (Stufe 1)").length).toBe(2);
  });
});

describe("the graph of the usages", () => {
  const planeOf = () =>
    screen.getByRole("region", { name: "Usage graph" }).firstElementChild as HTMLElement;

  it("zooms with the wheel and the buttons and goes back to the whole picture", async () => {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    const graph = screen.getByRole("region", { name: "Usage graph" });
    expect(planeOf().style.transform).toContain("scale(1)");
    fireEvent.wheel(graph, { deltaY: -100 });
    expect(planeOf().style.transform).not.toContain("scale(1)");
    fireEvent.click(screen.getByRole("button", { name: "Show everything" }));
    expect(planeOf().style.transform).toContain("scale(1)");
    fireEvent.click(screen.getByRole("button", { name: "Zoom out" }));
    expect(planeOf().style.transform).not.toContain("scale(1)");
  });

  /** Shows the graph and returns it with a way to drag on `target` with `button` and tell whether
   * the picture moved. */
  async function dragging() {
    shown();
    await screen.findByRole("heading", { name: "Cart.Total" });
    const graph = screen.getByRole("region", { name: "Usage graph" });
    graph.setPointerCapture = () => undefined;
    const before = planeOf().style.transform;
    return {
      graph,
      drag: (target: Element, button: number) => {
        pointer(target, "pointerdown", { button });
        pointer(graph, "pointermove", { movementX: 30, movementY: 20 });
        pointer(graph, "pointerup");
        return planeOf().style.transform !== before;
      },
    };
  }

  it("moves the picture when the empty ground or the middle button is dragged, not a card", async () => {
    const { graph, drag } = await dragging();
    expect(drag(within(graph).getByText("Render"), 0)).toBe(false);
    expect(drag(graph, 0)).toBe(true);
  });

  it("moves the picture when the middle button is dragged", async () => {
    const { graph, drag } = await dragging();
    expect(drag(graph, 1)).toBe(true);
  });

  it("opens a small graph in the middle of the area, at its own size", () => {
    const graph = { width: 400, height: 200, cards: [] } as unknown as Graph;
    expect(startView(graph, { width: 1000, height: 600 })).toEqual({ scale: 1, x: 300, y: 200 });
  });

  it("opens a graph that is a little too large smaller, and a huge one on the focus", () => {
    const big = { width: 1500, height: 600, cards: [] } as unknown as Graph;
    const view = startView(big, { width: 1000, height: 600 });
    expect(view.scale).toBeCloseTo(0.624, 3);
    const tall = {
      width: 500,
      height: 4000,
      cards: [{ focus: true, x: 100, y: 2000, height: 40 }],
    } as unknown as Graph;
    const centred = startView(tall, { width: 1000, height: 600 });
    expect(centred.scale).toBe(0.6);
    expect(centred.x).toBe(350);
    expect(centred.y).toBeCloseTo(300 - 2020 * 0.6, 5);
  });

  it("marks the usages of an approximate language", async () => {
    shown({ ...ANSWER, language: "python" });
    expect(await screen.findByText("Approximation")).toBeTruthy();
    expect(screen.getByText(/Python is an approximation/)).toBeTruthy();
  });

  it("marks the usages of no other language", async () => {
    shown({ ...ANSWER, language: "rust" });
    await screen.findByRole("heading", { name: "Cart.Total" });
    expect(screen.queryByText("Approximation")).toBeNull();
    expect(screen.queryByText(/is an approximation/)).toBeNull();
  });

  it("lists the places over a bridge rule apart from the hits and counts them apart", async () => {
    shown({
      ...ANSWER,
      bridge_incoming: { total: 1, hits: [BRIDGE_LINK] },
      summary: { ...ANSWER.summary, bridged: 1 },
    });
    await screen.findByText("Hits 3");
    expect(screen.getByText("Via bridge 1")).toBeTruthy();
    expect(screen.getByText("loadOrders")).toBeTruthy();
    expect(screen.getByText("orders · GET /api/orders")).toBeTruthy();
    expect(screen.getByText("declared")).toBeTruthy();
    expect(screen.getByText(/1 places use the symbol over a bridge rule/)).toBeTruthy();
  });

  it("marks the links into another sub project and lets the user switch them off", async () => {
    const cross = { ...BRIDGE_LINK, project: { id: 7, name: "web" } };
    shown({
      ...ANSWER,
      bridge_incoming: { total: 2, hits: [BRIDGE_LINK, cross] },
      summary: { ...ANSWER.summary, bridged: 2 },
    });
    expect(await screen.findByText("Sub project web")).toBeTruthy();
    expect(screen.getAllByText("loadOrders")).toHaveLength(2);
    fireEvent.click(screen.getByRole("switch", { name: "Bridges from other sub projects" }));
    expect(screen.queryByText("Sub project web")).toBeNull();
    expect(screen.getAllByText("loadOrders")).toHaveLength(1);
  });

  it("shows no bridge section for an answer without bridge links", async () => {
    shown();
    await screen.findByText("Hits 3");
    expect(screen.queryByText(/Via bridge/)).toBeNull();
    expect(screen.queryByText("declared")).toBeNull();
  });

  it("follows the symbol by name to its new id when a scan ends while it is open", async () => {
    resetDataVersions();
    openProject(1);
    serve({
      "usages.query": () => answer(ANSWER),
      "explorer.symbol": () => answer(ORDER_SYMBOL),
      "explorer.locate": () => answer({ symbol: { id: 77, kind: "method" }, line: 1 }),
    });
    showUsages(10);
    render(() => <UsagesScreen />);
    await screen.findByRole("heading", { name: "Cart.Total" });
    notifyDataChanged(1);
    await waitFor(() => expect(focusSymbol()).toBe(77), { timeout: MERGE_MS * 5 });
    await waitFor(() => expect(lastRequest()).toMatchObject({ symbol: 77 }));
    expect(screen.getByRole("heading", { name: "Cart.Total" })).toBeInTheDocument();
  });

  it("keeps the answer when the quiet read after a scan fails", async () => {
    resetDataVersions();
    openProject(1);
    serve({
      "usages.query": () => answer(ANSWER),
      "explorer.symbol": () => answer(ORDER_SYMBOL),
    });
    showUsages(10);
    render(() => <UsagesScreen />);
    await screen.findByRole("heading", { name: "Cart.Total" });
    serve({ "explorer.locate": () => answer({ symbol: { id: 10, kind: "method" }, line: 1 }) });
    notifyDataChanged(1);
    await new Promise((done) => setTimeout(done, MERGE_MS * 2));
    expect(screen.getByRole("heading", { name: "Cart.Total" })).toBeInTheDocument();
  });
});
