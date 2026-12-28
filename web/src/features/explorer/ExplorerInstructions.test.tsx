import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { currentPath, navigate } from "../../app/router";
import { openProject } from "../../shared/project/active";
import { annotationAnswers } from "../../tests/annotations";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { openOrder, ORDER, OUTLINE } from "../../tests/explorer";
import { selectTab } from "../annotations/panelState";
import { forgetAnnotations } from "../annotations/store";
import { InstructionsScreen } from "../instructions/InstructionsScreen";
import { resetScreen } from "../instructions/testSetup";
import type { Instruction } from "../instructions/types";
import { forgetExplorer } from "./explorer";
import { ExplorerScreen } from "./ExplorerScreen";

useServerSession();
afterEach(() => {
  forgetExplorer();
  forgetAnnotations();
  resetScreen();
  selectTab("info");
  navigate("/");
});

function doc(over: Partial<Instruction>): Instruction {
  return {
    id: 1,
    title: "Order: reserve first",
    text: "Reserve before paying.",
    text_bytes: 22,
    scope: { kind: "symbol", name: "Shop.Domain.Order" },
    visibility: "project",
    status: "approved",
    origin: "person",
    trust: "approved",
    author_name: "Anton",
    approved_by: "local",
    approval: "person",
    proposals: 0,
    revision: 1,
    created: 1_700_000_000,
    updated: 1_700_100_000,
    ...over,
  };
}

const HERE = [
  doc({ id: 1 }),
  doc({
    id: 2,
    title: "Database: only through repositories",
    scope: { kind: "project", name: "" },
  }),
];

/** Renders the explorer of a project; `here` is what the server says applies to the type. */
function renderExplorer(
  here: Instruction[],
  proposals: number,
  listed: Instruction[] = HERE,
  inherited: object = { schema: 1, main: false },
) {
  openProject(1);
  serve({
    "explorer.outline": () => answer(OUTLINE),
    "explorer.symbol": () => answer(ORDER),
    ...annotationAnswers(),
    "instructions.list": () => answer({ schema: 1, instructions: listed }),
    "instructions.for_place": () => answer({ schema: 1, instructions: here, proposals }),
    "instructions.inherited": () => answer(inherited),
  });
  return render(() => <ExplorerScreen />);
}

describe("the tab Instructions of the side panel", () => {
  it("counts what applies here, shows it from the inside out and asks for the place of the symbol", async () => {
    renderExplorer(HERE, 0);
    await openOrder();
    const tab = await screen.findByRole("tab", { name: /Instructions\s*2/ });
    fireEvent.click(tab);
    const titles = (await screen.findAllByRole("heading", { level: 3 })).map((h) => h.textContent);
    expect(titles).toEqual(["Order: reserve first", "Database: only through repositories"]);
    expect(screen.getByText("2 apply here")).toBeTruthy();
    expect(bodyOf("instructions.for_place")).toEqual({
      project: 1,
      symbol: "Shop.Domain.Order",
      path: "src/Order.cs",
      module: "Shop.Domain",
    });
  });

  it("shows what the main project hands down as read-only cards with the chip that names it (mock 162)", async () => {
    const text = {
      id: 9,
      title: "Never swallow errors",
      text: "Pass every error on.",
      approved_by: "local",
      updated: 1_700_000_000,
    };
    renderExplorer(HERE, 0, HERE, {
      schema: 1,
      main: false,
      inherited: { project: 7, name: "shop-backend", texts: [text] },
    });
    await openOrder();
    fireEvent.click(await screen.findByRole("tab", { name: /Instructions\s*3/ }));
    expect(await screen.findByText("Never swallow errors")).toBeTruthy();
    expect(screen.getByText("inherited from shop-backend")).toBeTruthy();
    expect(screen.getByText("3 apply here")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Edit" })).toHaveLength(2);
  });

  it("carries its own icon, like the tabs Notes and Tasks (#1180)", async () => {
    renderExplorer([], 0, []);
    await openOrder();
    const tab = await screen.findByRole("tab", { name: "Instructions" });
    expect(tab.querySelector("svg")).toBeTruthy();
  });

  it("shows waiting proposals only as a hint that leads to the page of proposals", async () => {
    renderExplorer(HERE, 2);
    await openOrder();
    fireEvent.click(await screen.findByRole("tab", { name: /Instructions/ }));
    expect(await screen.findByText(/2 proposals wait for a decision/)).toBeTruthy();
    expect(screen.getAllByRole("heading", { level: 3 })).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "Review proposals" }));
    expect(currentPath()).toBe(INSTRUCTIONS_ROUTE.path);
  });

  it("says that nothing is written down for a place without instructions", async () => {
    renderExplorer([], 0, []);
    await openOrder();
    fireEvent.click(await screen.findByRole("tab", { name: "Instructions" }));
    expect(await screen.findByText(/Nothing is written down for this place yet/)).toBeTruthy();
  });

  it("opens the editor on the page with the symbol as the scope of a new section", async () => {
    renderExplorer([], 0, []);
    await openOrder();
    fireEvent.click(await screen.findByRole("tab", { name: "Instructions" }));
    fireEvent.click(await screen.findByRole("button", { name: "New here" }));
    expect(currentPath()).toBe(INSTRUCTIONS_ROUTE.path);
    render(() => <InstructionsScreen />);
    expect(await screen.findByDisplayValue("Shop.Domain.Order")).toBeTruthy();
  });

  it("leads to the chosen section for Open", async () => {
    renderExplorer(HERE, 0);
    await openOrder();
    fireEvent.click(await screen.findByRole("tab", { name: /Instructions/ }));
    fireEvent.click((await screen.findAllByRole("button", { name: "Open" }))[0]!);
    expect(currentPath()).toBe(INSTRUCTIONS_ROUTE.path);
  });
});

/** The tree row of Order once the tree is open and the instructions are loaded. */
async function orderRow(docs: ReturnType<typeof doc>[]) {
  renderExplorer([], 0, docs);
  await openOrder();
  return (await screen.findAllByRole("treeitem", { name: /Order/ }))[0]!;
}

describe("the dot in the tree", () => {
  it("marks a symbol that an approved instruction is written for, and no other row", async () => {
    const row = await orderRow([
      doc({ id: 1 }),
      doc({ id: 2, status: "proposed", scope: { kind: "symbol", name: "Shop.Sales" } }),
    ]);
    await waitFor(() =>
      expect(
        within(row).getByRole("img", { name: "Instructions are written down for this place" }),
      ),
    );
    const others = screen.getAllByRole("treeitem").filter((one) => one !== row);
    others.forEach((one) =>
      expect(within(one).queryByRole("img", { name: /Instructions/ })).toBeNull(),
    );
  });

  it("shows a paler dot for a row below a module that has an approved instruction (#1179)", async () => {
    const row = await orderRow([
      doc({ id: 3, scope: { kind: "module", name: "Shop.Domain" } }),
      doc({ id: 4, status: "proposed", scope: { kind: "module", name: "Shop.Sales" } }),
    ]);
    await waitFor(() =>
      expect(
        within(row).getByRole("img", {
          name: "An instruction for a module above applies to this place",
        }),
      ),
    );
    expect(
      within(row).queryByRole("img", { name: "Instructions are written down for this place" }),
    ).toBeNull();
  });
});
