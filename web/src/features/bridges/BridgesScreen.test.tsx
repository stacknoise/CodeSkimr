import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { resetBridges } from "./bridges";
import { BridgesScreen } from "./BridgesScreen";
import { closeDialog } from "./dialog";
import type { BridgesOut, SuggestOut } from "./types";

const fakes = vi.hoisted(() => ({ rows: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows }));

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
    render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Get" }));
    await Promise.resolve();
    expect(pendingFocus()).toEqual({ type: 9, member: null, kind: null });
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
});
