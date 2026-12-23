import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { resetBridges } from "./bridges";
import { BridgesScreen } from "./BridgesScreen";
import { closeDialog } from "./dialog";
import type { BridgesOut, SuggestOut } from "./types";

/** Opens the links tab, clicks the symbol "Get" and expects the explorer to be told to focus it. */
async function jumpFromFirstLink(): Promise<void> {
  render(() => <BridgesScreen />);
  fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
  fireEvent.click(await screen.findByRole("button", { name: "Get" }));
  await Promise.resolve();
  expect(pendingFocus()).toEqual({ type: 9, member: null, kind: null });
}

const fakes = vi.hoisted(() => ({ rows: vi.fn(), rescan: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows, rescanProject: fakes.rescan }));

useServerSession();

beforeEach(() => {
  resetBridges();
  closeDialog();
  openProject(1);
  fakes.rows.mockReturnValue([{ id: 1, running: false }]);
});

const ORDERS = {
  name: "orders",
  kind: "route",
  contract: "GET /api/orders/{id}",
  provider: { language: "csharp", symbols: ["Orders.Get*"] },
  consumer: { language: "typescript", paths: ["web/**"] },
  links: 12,
  code: null,
  sample: [
    {
      from: { id: 5, qualified_name: "web.orders.getOrder", kind: "function", path: "web/o.ts" },
      to: { id: 9, qualified_name: "Orders.Controller.Get", kind: "class", path: "Orders/C.cs" },
    },
  ],
};

const SHOWN: BridgesOut = {
  scanned: true,
  file_version: "3",
  max_links: 500,
  rules: [
    ORDERS,
    {
      ...ORDERS,
      name: "everything",
      kind: "key",
      contract: "alles",
      links: 900,
      code: "CFG-107",
      sample: [],
    },
  ],
};

const SUGGESTED: SuggestOut = {
  files: [{ path: "api/shop.yaml", operations: 1, skipped: 0 }],
  suggestions: [
    {
      source: "api/shop.yaml",
      name: "api-listOrders",
      kind: "route",
      contract: "GET /orders",
      provider: { symbols: ["*.listOrders"] },
      consumer: { symbols: ["*.listOrders"] },
    },
  ],
  already: 0,
  truncated: false,
  search_cut: false,
  left_out: 0,
};

function serveAll() {
  serve({
    "bridges.show": () => answer(SHOWN),
    "bridges.suggest": () => answer(SUGGESTED),
    "bridges.preview": () => answer(SHOWN),
    "bridges.set": () => answer({ rules: 3 }),
  });
}

describe("BridgesScreen", () => {
  it("shows the rules with their links and the rule that was too wide", async () => {
    serveAll();
    render(() => <BridgesScreen />);
    expect(await screen.findByText("GET /api/orders/{id}")).toBeInTheDocument();
    expect(screen.getByText("12 links")).toBeInTheDocument();
    expect(screen.getByText("CFG-107 · too wide, links nothing")).toBeInTheDocument();
    expect(await screen.findByText("api-listOrders")).toBeInTheDocument();
  });

  it("says how many files were not read, also when no draft was found", async () => {
    serve({
      "bridges.show": () => answer(SHOWN),
      "bridges.suggest": () => answer({ ...SUGGESTED, files: [], suggestions: [], left_out: 2 }),
      "bridges.preview": () => answer(SHOWN),
    });
    render(() => <BridgesScreen />);
    expect(
      await screen.findByText("2 files were not read because they are too big or nested too deep."),
    ).toBeInTheDocument();
  });

  it("lists the links in a table and jumps to the explorer by the symbol name", async () => {
    serveAll();
    await jumpFromFirstLink();
  });

  it("opens a suggestion as a rule that cannot be saved before both sides name a language", async () => {
    serveAll();
    render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Accept" }));
    expect(await screen.findByRole("dialog")).toBeInTheDocument();
    expect(screen.getByDisplayValue("api-listOrders")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    const [provider, consumer] = screen.getAllByRole("combobox", { name: "Language" });
    fireEvent.change(provider as HTMLElement, { target: { value: "csharp" } });
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.change(consumer as HTMLElement, { target: { value: "typescript" } });
    expect(screen.getByRole("button", { name: "Save" })).toBeEnabled();
    fireEvent.input(screen.getByDisplayValue("api-listOrders"), { target: { value: "orders" } });
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
  });

  it("writes the changed rules with the version of the file that was read", async () => {
    serveAll();
    render(() => <BridgesScreen />);
    fireEvent.click((await screen.findAllByRole("button", { name: "Delete" }))[1] as HTMLElement);
    const dialog = await screen.findByRole("dialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "Delete" }));
    await new Promise((resolve) => setTimeout(resolve, 0));
    const sent = bodyOf("bridges.set") as { rules: { name: string }[]; file_version: string };
    expect(sent.file_version).toBe("3");
    expect(sent.rules.map((rule) => rule.name)).toEqual(["orders"]);
    expect(fetchMock).toHaveBeenCalled();
  });

  it("shows the short name as the button and the path in a column of its own", async () => {
    serveAll();
    render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
    expect(await screen.findByRole("button", { name: "Get" })).toHaveAttribute(
      "title",
      expect.stringContaining("Orders.Controller.Get"),
    );
    expect(screen.getByText("Orders/C.cs")).toBeInTheDocument();
    expect(screen.getByRole("columnheader", { name: /Provider file/ })).toBeInTheDocument();
  });

  it("finds the tab again after going away and back (ADR 0157)", async () => {
    serveAll();
    const first = render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
    expect(window.location.search).not.toBe("");
    first.unmount();
    render(() => <BridgesScreen />);
    expect(await screen.findByRole("tab", { name: /Links/, selected: true })).toBeInTheDocument();
  });

  it("sorts the links when a head is pressed", async () => {
    const second = { ...ORDERS, name: "alpha", sample: ORDERS.sample };
    serve({
      "bridges.show": () => answer({ ...SHOWN, rules: [ORDERS, second] }),
      "bridges.suggest": () => answer(SUGGESTED),
    });
    render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
    const names = () =>
      screen
        .getAllByRole("row")
        .slice(1)
        .map((row) => row.textContent?.slice(0, 5));
    expect(names()).toEqual(["order", "alpha"]);
    fireEvent.click(screen.getByRole("button", { name: /^Rule/ }));
    expect(names()).toEqual(["alpha", "order"]);
  });

  it("switches off the jump and Accept while a scan runs, and says why", async () => {
    fakes.rows.mockReturnValue([{ id: 1, running: true }]);
    serveAll();
    render(() => <BridgesScreen />);
    const accept = await screen.findByRole("button", { name: "Accept" });
    expect(accept).toBeDisabled();
    expect(accept).toHaveAttribute("title", expect.stringContaining("scan"));
    fireEvent.click(screen.getByRole("tab", { name: /Links/ }));
    expect(await screen.findByRole("button", { name: "Get" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Get" })).toHaveAttribute(
      "title",
      expect.stringContaining("scan"),
    );
  });

  it("switches off Add rule for a Git project with the reason, but not while loading", async () => {
    serve({
      "bridges.show": () => answer({ ...SHOWN, file_version: undefined }),
      "bridges.suggest": () => answer(SUGGESTED),
    });
    render(() => <BridgesScreen />);
    const add = screen.getByRole("button", { name: "Add rule" });
    expect(add).toBeDisabled();
    expect(add).not.toHaveAttribute("title");
    await screen.findByText("GET /api/orders/{id}");
    expect(screen.getByRole("button", { name: "Add rule" })).toHaveAttribute(
      "title",
      expect.stringContaining("Git"),
    );
  });

  describe("of a main project", () => {
    const side = (project: string) => ({ project, language: "csharp", symbols: ["Orders.Get*"] });
    const MAIN: BridgesOut = {
      main: true,
      file_version: "7",
      max_links: 500,
      stale: true,
      oldest: "backend",
      flows: [{ rule: "orders", kind: "route", consumer: 12, provider: 11, count: 17 }],
      subs: [
        { project: 11, name: "backend", path: "backend", snapshot: 5, scanned_at: 1_000_000 },
        { project: 12, name: "web", path: "web", snapshot: 6, scanned_at: 2_000_000 },
        { project: 13, name: "mobile", path: "mobile", snapshot: null, scanned_at: null },
      ],
      rules: [
        {
          ...ORDERS,
          provider: side("backend"),
          consumer: side("*"),
          waiting: ["mobile"],
          sample: [
            {
              from: { ...ORDERS.sample[0]!.from, project: "web", project_id: 12 },
              to: { ...ORDERS.sample[0]!.to, project: "backend", project_id: 11 },
            },
          ],
        },
      ],
    };

    function serveMain() {
      serve({
        "bridges.show": () => answer(MAIN),
        "bridges.suggest": () => answer(SUGGESTED),
        "bridges.preview": () => answer({ ...SHOWN, scanned: false }),
        "bridges.set": () => answer({ rules: 1 }),
      });
    }

    it("names the sub project of each side, the ones without a scan and the older scan", async () => {
      serveMain();
      render(() => <BridgesScreen />);
      fireEvent.click(await screen.findByRole("tab", { name: /Rules/ }));
      expect(await screen.findByText("GET /api/orders/{id}")).toBeInTheDocument();
      expect(screen.getAllByText("backend").length).toBeGreaterThan(0);
      expect(screen.getByText("all")).toBeInTheDocument();
      expect(screen.getByText(/Not scanned yet: mobile/)).toBeInTheDocument();
      expect(screen.queryByText(/has not been scanned yet/)).toBeNull();
      fireEvent.click(screen.getByRole("button", { name: "Scan backend again" }));
      expect(fakes.rescan).toHaveBeenCalledWith(11);
    });

    it("starts on the diagram and shows the links of an arrow in the table below", async () => {
      serveMain();
      render(() => <BridgesScreen />);
      const arrow = await screen.findByRole("button", { name: "web → backend · 17 links" });
      expect(arrow.getAttribute("aria-pressed")).toBe("true");
      expect(screen.getByText("17 routes")).toBeInTheDocument();
      expect(screen.getByText("Not scanned yet")).toBeInTheDocument();
      expect(screen.getByText("orders")).toBeInTheDocument();
    });

    it("shows a renamed sub project by its name and lets a rule name it by its folder", async () => {
      const [first, ...others] = MAIN.subs ?? [];
      serve({
        "bridges.show": () =>
          answer({ ...MAIN, subs: [{ ...first!, name: "Shop API" }, ...others] }),
        "bridges.suggest": () => answer(SUGGESTED),
        "bridges.preview": () => answer({ ...SHOWN, scanned: false }),
      });
      render(() => <BridgesScreen />);
      fireEvent.click(await screen.findByRole("tab", { name: /Rules/ }));
      await screen.findByText("GET /api/orders/{id}");
      expect(screen.getAllByText("Shop API").length).toBeGreaterThan(0);
      fireEvent.click(screen.getAllByRole("button", { name: "Change" })[0] as HTMLElement);
      const dialog = await screen.findByRole("dialog");
      const [provider] = within(dialog).getAllByRole("combobox", { name: "Sub project" });
      expect((provider as HTMLSelectElement).value).toBe("backend");
    });

    it("lets go of the chosen arrow with a second click or a click on the empty drawing", async () => {
      serveMain();
      render(() => <BridgesScreen />);
      const arrow = await screen.findByRole("button", { name: "web → backend · 17 links" });
      expect(screen.getByText("17 routes")).toBeInTheDocument();
      fireEvent.click(arrow);
      expect(arrow.getAttribute("aria-pressed")).toBe("false");
      expect(screen.getByText("Choose an arrow to see its links.")).toBeInTheDocument();
      fireEvent.click(arrow);
      expect(arrow.getAttribute("aria-pressed")).toBe("true");
      fireEvent.click(screen.getByRole("group", { name: /Diagram/ }));
      expect(arrow.getAttribute("aria-pressed")).toBe("false");
    });

    it("opens the symbol in the explorer of its own sub project", async () => {
      serveMain();
      await jumpFromFirstLink();
    });

    it("names the code, starts on the rules and lets the sub project of a side be chosen when a rule names none", async () => {
      serve({
        "bridges.show": () => answer({ ...MAIN, invalid: "CFG-114", flows: [], stale: false }),
        "bridges.suggest": () => answer(SUGGESTED),
        "bridges.preview": () => answer({ ...SHOWN, scanned: false }),
      });
      render(() => <BridgesScreen />);
      const alert = await screen.findByRole("alert");
      expect(alert).toHaveTextContent("names no sub project");
      expect(alert).toHaveTextContent(".codeskimr.toml");
      expect(await screen.findByText("GET /api/orders/{id}")).toBeInTheDocument();
      fireEvent.click(screen.getAllByRole("button", { name: "Change" })[0] as HTMLElement);
      const dialog = await screen.findByRole("dialog");
      expect(within(dialog).getAllByRole("combobox", { name: "Sub project" })).toHaveLength(2);
    });

    it("demands a sub project on both sides before a rule can be saved", async () => {
      serveMain();
      render(() => <BridgesScreen />);
      fireEvent.click(await screen.findByRole("tab", { name: /Rules/ }));
      await screen.findByText("GET /api/orders/{id}");
      fireEvent.click(screen.getByRole("button", { name: "Add rule" }));
      const dialog = await screen.findByRole("dialog");
      fireEvent.input(within(dialog).getAllByRole("textbox")[0] as HTMLElement, {
        target: { value: "fresh" },
      });
      fireEvent.input(within(dialog).getAllByRole("textbox")[1] as HTMLElement, {
        target: { value: "GET /x" },
      });
      const [provider, consumer] = within(dialog).getAllByRole("combobox", { name: "Sub project" });
      for (const symbols of within(dialog).getAllByRole("textbox", { name: /^Symbols/ })) {
        fireEvent.input(symbols, { target: { value: "x" } });
      }
      expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
      fireEvent.change(provider as HTMLElement, { target: { value: "backend" } });
      expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
      fireEvent.change(consumer as HTMLElement, { target: { value: "*" } });
      expect(within(dialog).getByRole("button", { name: "Save" })).toBeEnabled();
    });
  });
});
