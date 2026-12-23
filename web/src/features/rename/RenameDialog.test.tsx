import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { pendingFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { PREVIEW } from "../../tests/rename";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { closeRename, openRename, renameTarget } from "./rename";
import { RenameDialog } from "./RenameDialog";

useServerSession();
afterEach(closeRename);

const TARGET = {
  project: 1,
  symbol: 7,
  name: "PlaceOrder",
  qualified_name: "Shop.Orders.PlaceOrder",
  kind: "method",
};

const CONFLICT = {
  id: 9,
  qualified_name: "Shop.Orders.SubmitOrder",
  kind: "method",
  path: "Orders/IOrders.cs",
  signature: "Task SubmitOrder(Order order)",
  same_signature: true,
};

function renderDialog() {
  openProject(1);
  openRename(TARGET);
  return render(() => <RenameDialog target={TARGET} />);
}

async function check(name: string) {
  fireEvent.input(screen.getByLabelText("New name"), { target: { value: name } });
  fireEvent.keyDown(screen.getByLabelText("New name"), { key: "Enter" });
}

describe("RenameDialog", () => {
  it("asks for a name first and changes nothing before it", () => {
    renderDialog();
    expect(screen.getByText("Type the new name and press Enter.")).toBeTruthy();
    expect(fetchMock).not.toHaveBeenCalled();
    expect((screen.getByText("Copy list") as HTMLButtonElement).disabled).toBe(true);
  });

  it("sends the symbol and the new name and shows places, banners and text hits", async () => {
    serve({ "rename.preview": () => answer(PREVIEW) });
    renderDialog();
    await check("SubmitOrder");
    expect(await screen.findByText("Api/Orders.cs")).toBeTruthy();
    const body = JSON.parse(fetchMock.mock.calls[0]?.[1].body as string);
    expect(body).toEqual({ project: 1, symbol: 7, new_name: "SubmitOrder" });
    expect(screen.getByText("docs/api.md")).toBeTruthy();
    expect(screen.getAllByText("await orders.PlaceOrder(cart);").length).toBeGreaterThan(0);
    expect(screen.getByText("Level 1: 1 place is preliminary")).toBeTruthy();
    expect(screen.getByText(/CodeSkimr does not see callers outside this project/)).toBeTruthy();
    expect(screen.getByText(/does not say whether the code compiles/)).toBeTruthy();
  });

  it("shows the symbol that holds a place as a link into the explorer", async () => {
    serve({ "rename.preview": () => answer(PREVIEW) });
    renderDialog();
    await check("SubmitOrder");
    expect((await screen.findAllByText("Symbol")).length).toBeGreaterThan(0);
    const link = screen.getAllByText("Post")[0] as HTMLElement;
    expect(link.closest("button")).toBeTruthy();
    // The path of the symbol stands in its own column, not in the link.
    expect(screen.getAllByText("Shop.Api.OrdersController.Post")[0]?.closest("button")).toBeNull();
    // A declaration stands in the symbol itself.
    expect(screen.getByText("PlaceOrder").closest("button")).toBeTruthy();
  });

  it("colours the code line of a place with the syntax of its file", async () => {
    serve({
      "rename.preview": () => answer(PREVIEW),
      "code.highlight": () =>
        answer({
          pieces: [{ tokens: [{ line: 0, start: 0, end: 5, class: "keyword" }] }],
        }),
    });
    const { container } = renderDialog();
    await check("SubmitOrder");
    await screen.findByText("Api/Orders.cs");
    await waitFor(() => expect(container.ownerDocument.querySelector("td code span")).toBeTruthy());
  });

  it("sorts a list by the head that is pressed", async () => {
    serve({ "rename.preview": () => answer(PREVIEW) });
    renderDialog();
    await check("SubmitOrder");
    await screen.findByText("Api/Orders.cs");
    const files = () =>
      Array.from(document.querySelectorAll("table[aria-label='Code places'] td:nth-child(3)")).map(
        (cell) => cell.textContent,
      );
    expect(files()).toEqual(["Orders/IOrders.cs", "Api/Orders.cs"]);
    const head = document.querySelector("table[aria-label='Code places'] th:nth-child(3) button");
    fireEvent.click(head as Element);
    expect(files()).toEqual(["Api/Orders.cs", "Orders/IOrders.cs"]);
  });

  it("puts the text hits under a head for each kind with its whole count, until a head sorts", async () => {
    const hits = [
      { path: "b.cs", line: 7, text: "var x = PlaceOrder;", kind: "code", from: null },
      { path: "c.json", line: 1, text: "PlaceOrder", kind: "configuration", from: null },
      { path: "a.cs", line: 1, text: "// PlaceOrder", kind: "comment", from: null },
    ];
    const kinds = [
      { kind: "code", count: 1 },
      { kind: "configuration", count: 1 },
      { kind: "comment", count: 40 },
    ];
    serve({ "rename.preview": () => answer({ ...PREVIEW, text_hits: hits, text_kinds: kinds }) });
    renderDialog();
    await check("SubmitOrder");
    expect(await screen.findByText("comment · 40")).toBeTruthy();
    expect(screen.getByText("configuration · 1")).toBeTruthy();
    expect(screen.getByText("code · 1")).toBeTruthy();
    const heads = () =>
      document.querySelectorAll("table[aria-label='Text hits'] th[colspan]").length;
    expect(heads()).toBe(3);
    const sortHead = document.querySelector("table[aria-label='Text hits'] th:nth-child(1) button");
    fireEvent.click(sortHead as Element);
    expect(heads()).toBe(0);
  });

  it("names a conflicting symbol with its signature", async () => {
    serve({ "rename.preview": () => answer({ ...PREVIEW, conflicts: [CONFLICT] }) });
    renderDialog();
    await check("SubmitOrder");
    expect(
      await screen.findByText(/Shop.Orders.SubmitOrder \(Task SubmitOrder\(Order order\)\)/),
    ).toBeTruthy();
  });

  it("shows a conflicting symbol in the explorer and closes the dialog", async () => {
    serve({
      "rename.preview": () => answer({ ...PREVIEW, conflicts: [CONFLICT] }),
      "explorer.symbol": () => answer({ breadcrumb: [{ id: 3, name: "Orders", kind: "class" }] }),
    });
    renderDialog();
    await check("SubmitOrder");
    fireEvent.click(await screen.findByText("Show in the explorer"));
    await waitFor(() => expect(renameTarget()).toBeNull());
    expect(pendingFocus()).toEqual({ type: 3, member: 9, kind: "method" });
  });

  it("says that a refused name is no usable name", async () => {
    serve({ "rename.preview": () => answer({ code: "API-101" }, 400) });
    renderDialog();
    await check("two words");
    expect(await screen.findByText(/not a usable new name/)).toBeTruthy();
  });

  it("closes with Esc", async () => {
    renderDialog();
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(renameTarget()).toBeNull());
  });
});
