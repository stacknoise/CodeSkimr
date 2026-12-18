import { fireEvent, render, screen } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createTableColumns } from "./columns";
import { COLUMN_MIN_PX, GEAR_ROOM_PX, HIDDEN_ATTRIBUTE, MENU_HOST_ATTRIBUTE } from "./consts";
import { ActionHead } from "./ActionHead";
import { ColumnWidths, ResizableTh } from "./ResizableHead";

const IDS = ["name", "path", "kind"] as const;
const LABEL: Record<string, string> = { name: "Name", path: "Path", kind: "Kind" };

function Sample(props: { name: string }) {
  const columns = createTableColumns(props.name, IDS, true);
  return (
    <table {...columns.attrs()}>
      <ColumnWidths columns={columns} />
      <thead>
        <tr>
          {IDS.map((id) => (
            <ResizableTh columns={columns} id={id} name={LABEL[id] ?? id}>
              {LABEL[id]}
            </ResizableTh>
          ))}
          <ActionHead />
        </tr>
      </thead>
      <tbody>
        <tr>
          <td>n1</td>
          <td>p1</td>
          <td>k1</td>
          <td>
            <button type="button">go</button>
          </td>
        </tr>
      </tbody>
    </table>
  );
}

const cells = (row: number) =>
  Array.from(document.querySelectorAll("tr")[row]?.children ?? []).filter(
    (cell) => !cell.hasAttribute(HIDDEN_ATTRIBUTE),
  );
const texts = (row: number) => cells(row).map((cell) => cell.textContent?.replace(/\s+/g, ""));
const open = async () => {
  fireEvent.click(await screen.findByRole("button", { name: "Columns" }));
};

describe("column menu", () => {
  beforeEach(() => localStorage.clear());
  // A menu stands outside the table (in the page), so it is removed here with the rest.
  afterEach(() => {
    document.body.replaceChildren();
  });

  it("limits the menu to the room below the button, so a long menu scrolls", async () => {
    render(() => <Sample name="menu-room" />);
    await open();
    const menu = screen.getByRole("group", { name: "Columns of this table" });
    expect(menu.style.maxHeight).toMatch(/^\d+(\.\d+)?px$/);
  });

  it("hides a column in the head and in every row, and shows it again", async () => {
    render(() => <Sample name="menu-hide" />);
    await open();
    fireEvent.click(screen.getByRole("switch", { name: "Path" }));
    expect(texts(0).slice(0, 2)).toEqual(["Name", "Kind"]);
    expect(texts(1).slice(0, 2)).toEqual(["n1", "k1"]);
    expect(screen.getByText("1 column hidden")).toBeTruthy();
    fireEvent.click(screen.getAllByRole("button", { name: "Show all" })[0] as HTMLElement);
    expect(texts(1).slice(0, 3)).toEqual(["n1", "p1", "k1"]);
  });

  it("keeps the first column on and puts the others in the order that was chosen", async () => {
    render(() => <Sample name="menu-order" />);
    await open();
    expect(screen.getByRole("switch", { name: "Name" }).getAttribute("aria-disabled")).toBe("true");
    const grip = screen.getByRole("button", { name: /Move column Path/ });
    fireEvent.keyDown(grip, { key: "ArrowDown" });
    expect(texts(0).slice(0, 3)).toEqual(["Name", "Kind", "Path"]);
    expect(texts(1).slice(0, 3)).toEqual(["n1", "k1", "p1"]);
    expect(
      JSON.parse(localStorage.getItem("codeskimr.table.menu-order.layout") ?? "{}").order,
    ).toEqual(["name", "kind", "path", "action-column"]);
  });

  it("lets the column of buttons be moved and hidden like the others", async () => {
    render(() => <Sample name="menu-actions" />);
    await open();
    const grip = screen.getByRole("button", { name: /Move column Actions/ });
    fireEvent.keyDown(grip, { key: "ArrowUp" });
    expect(texts(0).slice(0, 4)).toEqual(["Name", "Path", "Actions", "Kind"]);
    expect(texts(1).slice(0, 4)).toEqual(["n1", "p1", "go", "k1"]);
    fireEvent.click(screen.getByRole("switch", { name: "Actions" }));
    expect(texts(0).slice(0, 3)).toEqual(["Name", "Path", "Kind"]);
    expect(texts(1).slice(0, 3)).toEqual(["n1", "p1", "k1"]);
    expect(screen.getByText("1 column hidden")).toBeTruthy();
  });

  it("does not keep a width for the column of buttons when the widths are fixed", () => {
    render(() => <Sample name="menu-widths" />);
    fireEvent.keyDown(screen.getAllByRole("separator")[1] as HTMLElement, { key: "ArrowRight" });
    const stored = JSON.parse(localStorage.getItem("codeskimr.table.menu-widths") ?? "{}");
    expect(Object.keys(stored).sort()).toEqual(["kind", "name", "path"]);
  });

  it("keeps the gear in the last shown head cell and moves it with the layout", async () => {
    render(() => <Sample name="menu-gear" />);
    const host = () => document.querySelector(`[${MENU_HOST_ATTRIBUTE}]`);
    expect(host()?.textContent).toContain("Actions");
    expect(host()?.querySelector("button")).not.toBeNull();
    await open();
    fireEvent.click(screen.getByRole("switch", { name: "Actions" }));
    expect(host()?.textContent).toContain("Kind");
    expect(document.querySelectorAll(`[${MENU_HOST_ATTRIBUTE}]`)).toHaveLength(1);
    fireEvent.keyDown(screen.getByRole("button", { name: /Move column Kind/ }), {
      key: "ArrowUp",
    });
    expect(host()?.textContent).toContain("Path");
  });

  it("never lets a column get narrower than the gear", () => {
    expect(COLUMN_MIN_PX).toBeGreaterThanOrEqual(GEAR_ROOM_PX);
  });

  it("remembers the layout of a table", async () => {
    localStorage.setItem(
      "codeskimr.table.menu-saved.layout",
      JSON.stringify({ order: ["name", "kind", "path"], hidden: ["path"] }),
    );
    render(() => <Sample name="menu-saved" />);
    await screen.findByRole("button", { name: "Columns" });
    expect(texts(1).slice(0, 2)).toEqual(["n1", "k1"]);
  });

  it("leaves a table alone whose cells do not follow its columns", async () => {
    function Odd() {
      const columns = createTableColumns("menu-odd", IDS);
      return (
        <table {...columns.attrs()}>
          <thead>
            <tr>
              <ResizableTh columns={columns} id="path" name="Path">
                Path
              </ResizableTh>
              <ResizableTh columns={columns} id="name" name="Name">
                Name
              </ResizableTh>
              <ResizableTh columns={columns} id="kind" name="Kind">
                Kind
              </ResizableTh>
            </tr>
          </thead>
        </table>
      );
    }
    render(() => <Odd />);
    await Promise.resolve();
    expect(screen.queryByRole("button", { name: "Columns" })).toBeNull();
  });
});
