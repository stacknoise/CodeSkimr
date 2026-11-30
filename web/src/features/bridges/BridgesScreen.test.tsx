import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { resetBridges } from "./bridges";
import { BridgesScreen } from "./BridgesScreen";
import { closeDialog } from "./dialog";
import type { BridgesOut, SuggestOut } from "./types";

useServerSession();

beforeEach(() => {
  resetBridges();
  closeDialog();
  openProject(1);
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

  it("lists the links in a table and jumps to the explorer by the symbol name", async () => {
    serveAll();
    render(() => <BridgesScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: /Links/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Orders.Controller.Get" }));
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
});
