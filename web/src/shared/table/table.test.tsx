import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { COLUMN_MIN_PX } from "./consts";
import { createTableColumns, parseWidths } from "./columns";
import { ColumnWidths, ResizableTh } from "./ResizableHead";

const IDS = ["one", "two", "three"] as const;

function Sample(props: { name: string; action?: boolean | number }) {
  const columns = createTableColumns(props.name, IDS, props.action);
  return (
    <table data-testid="table" {...columns.attrs()}>
      <ColumnWidths columns={columns} />
      <thead>
        <tr>
          {IDS.map((id) => (
            <ResizableTh columns={columns} id={id} name={id}>
              {id}
            </ResizableTh>
          ))}
        </tr>
      </thead>
    </table>
  );
}

const grip = (name: string) =>
  screen.getByRole("separator", { name: `Change width of column ${name} (drag, or arrow keys)` });

describe("resizable table", () => {
  beforeEach(() => localStorage.clear());

  it("has a handle on every column, the last one included, and sizes itself at first", () => {
    render(() => <Sample name="first" />);
    expect(screen.getAllByRole("separator")).toHaveLength(IDS.length);
    expect(screen.getByTestId("table").style.tableLayout).toBe("");
    expect(screen.getByTestId("table").style.width).toBe("max-content");
    expect(screen.getByTestId("table")).not.toHaveAttribute("data-fixed");
  });

  it("marks the table once its widths are fixed, and names every head in its tooltip", () => {
    render(() => <Sample name="marked" />);
    expect(screen.getByText("two").closest("th")).toHaveAttribute("title", "two");
    fireEvent.keyDown(grip("two"), { key: "ArrowRight" });
    expect(screen.getByTestId("table")).toHaveAttribute("data-fixed");
  });

  it("ends with its last column when it has no column of buttons (no empty column behind it)", () => {
    render(() => <Sample name="plain" />);
    fireEvent.keyDown(grip("three"), { key: "ArrowRight" });
    const table = screen.getByTestId("table");
    expect(table.querySelectorAll("col")).toHaveLength(IDS.length);
    expect(table.style.width).toMatch(/^\d+px$/);
    expect(table.style.minWidth).toBe("");
  });

  it("fixes the widths of all columns at the first change and widens the one that moved", () => {
    render(() => <Sample name="second" action />);
    fireEvent.keyDown(grip("three"), { key: "ArrowRight" });
    const table = screen.getByTestId("table");
    expect(table.style.tableLayout).toBe("fixed");
    expect(table.querySelectorAll("col")).toHaveLength(IDS.length + 1);
    expect((table.querySelectorAll("col")[IDS.length] as HTMLElement).style.width).toBe("");
    const before = Number(grip("three").getAttribute("aria-valuenow"));
    fireEvent.keyDown(grip("three"), { key: "ArrowRight", shiftKey: true });
    expect(Number(grip("three").getAttribute("aria-valuenow"))).toBeGreaterThan(before);
    expect(Number(grip("one").getAttribute("aria-valuenow"))).toBeGreaterThan(0);
  });

  it("leaves the rest of the width to the column of buttons behind the last one and still widens the table", () => {
    render(() => <Sample name="last" action />);
    fireEvent.keyDown(grip("one"), { key: "ArrowRight" });
    const table = screen.getByTestId("table");
    expect(table.style.width).toBe("100%");
    const cols = table.querySelectorAll("col");
    expect(cols[0]?.style.width).not.toBe("");
    expect(cols[IDS.length - 1]?.style.width).not.toBe("");
    expect(cols[IDS.length]?.style.width).toBe("");
    const minWidth = () => Number.parseInt(table.style.minWidth, 10);
    const before = minWidth();
    fireEvent.keyDown(grip("three"), { key: "ArrowRight", shiftKey: true });
    expect(minWidth()).toBeGreaterThan(before);
  });

  it("changes the column of the handle and no other", () => {
    render(() => <Sample name="only" />);
    fireEvent.keyDown(grip("one"), { key: "ArrowRight" });
    const widths = () =>
      Array.from(screen.getByTestId("table").querySelectorAll("col")).map((col) => col.style.width);
    const before = widths();
    fireEvent.keyDown(grip("two"), { key: "ArrowRight", shiftKey: true });
    const after = widths();
    expect(after[1]).not.toBe(before[1]);
    expect([after[0], after[2], after[3]]).toEqual([before[0], before[2], before[3]]);
    fireEvent.keyDown(grip("two"), { key: "ArrowLeft", shiftKey: true });
    expect(widths()).toEqual(before);
  });

  it("gives every column its width when buttons follow, the last handle included", () => {
    render(() => <Sample name="action" action={200} />);
    fireEvent.keyDown(grip("three"), { key: "ArrowRight" });
    const cols = screen.getByTestId("table").querySelectorAll("col");
    expect(cols).toHaveLength(IDS.length + 1);
    expect(cols[IDS.length - 1]?.style.width).not.toBe("");
    expect(cols[IDS.length]?.style.width).toBe("");
    const minWidth = Number.parseInt(screen.getByTestId("table").style.minWidth, 10);
    expect(minWidth).toBeGreaterThanOrEqual(200);
  });

  it("never goes below the minimum, remembers the widths and goes back on a double click", () => {
    const first = render(() => <Sample name="third" />);
    for (let press = 0; press < 20; press += 1) {
      fireEvent.keyDown(grip("two"), { key: "ArrowLeft" });
    }
    expect(Number(grip("two").getAttribute("aria-valuenow"))).toBe(COLUMN_MIN_PX);
    first.unmount();
    render(() => <Sample name="third" />);
    expect(screen.getByTestId("table").style.tableLayout).toBe("fixed");
    fireEvent.dblClick(grip("two"));
    expect(screen.getByTestId("table").style.tableLayout).toBe("");
  });

  it("drops stored widths that are not widths", () => {
    expect(parseWidths('{"one":120,"two":"x","four":9}', IDS)).toEqual({ one: 120 });
    expect(parseWidths("not json", IDS)).toEqual({});
    expect(parseWidths(null, IDS)).toEqual({});
    expect(parseWidths(`{"one":20}`, IDS)).toEqual({ one: COLUMN_MIN_PX });
  });

  it("reports the width on focus while the table sizes itself, and keeps sizing itself", () => {
    const original = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetWidth");
    Object.defineProperty(HTMLElement.prototype, "offsetWidth", { configurable: true, value: 90 });
    try {
      render(() => <Sample name="fourth" />);
      const handle = grip("two");
      expect(handle.getAttribute("aria-valuenow")).toBeNull();
      fireEvent.focus(handle);
      expect(Number(handle.getAttribute("aria-valuenow"))).toBe(90);
      expect(screen.getByTestId("table").style.tableLayout).toBe("");
    } finally {
      if (original) {
        Object.defineProperty(HTMLElement.prototype, "offsetWidth", original);
      }
    }
  });

  it("takes all columns back to their first widths with Home", () => {
    render(() => <Sample name="fifth" />);
    fireEvent.keyDown(grip("one"), { key: "ArrowRight" });
    expect(screen.getByTestId("table").style.tableLayout).toBe("fixed");
    fireEvent.keyDown(grip("three"), { key: "Home" });
    expect(screen.getByTestId("table").style.tableLayout).toBe("");
  });

  it("starts from the width of now, not of the focus, and forgets the width after Home", () => {
    const original = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetWidth");
    const width = (value: number) =>
      Object.defineProperty(HTMLElement.prototype, "offsetWidth", { configurable: true, value });
    try {
      width(90);
      render(() => <Sample name="sixth" />);
      fireEvent.focus(grip("two"));
      width(140);
      fireEvent.keyDown(grip("two"), { key: "ArrowRight" });
      expect(Number(grip("two").getAttribute("aria-valuenow"))).toBe(152);
      fireEvent.keyDown(grip("two"), { key: "Home" });
      expect(grip("two").getAttribute("aria-valuenow")).toBeNull();
    } finally {
      if (original) {
        Object.defineProperty(HTMLElement.prototype, "offsetWidth", original);
      }
    }
  });
});
