import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { ColumnGrip } from "../../shared/table/ColumnGrip";
import { createPaneSize } from "../../shared/layout/paneSize";
import { FIT_SLACK_PX, HIT_LIST_ATTRIBUTE, HIT_ROW_ATTRIBUTE } from "./consts";
import { widestCell } from "./fit";

const WIDTHS = [40, 120, 90];

function list(): HTMLElement {
  const box = document.createElement("div");
  box.setAttribute(HIT_LIST_ATTRIBUTE, "true");
  WIDTHS.forEach((width) => {
    const row = document.createElement("div");
    row.setAttribute(HIT_ROW_ATTRIBUTE, "true");
    const cell = document.createElement("span");
    Object.defineProperty(cell, "scrollWidth", { value: width });
    row.append(cell);
    box.append(row);
  });
  const grip = document.createElement("span");
  box.append(grip);
  return box;
}

describe("widest cell of a column (issue #1363)", () => {
  it("is the longest cell plus the slack, or nothing without a row", () => {
    const box = list();
    expect(widestCell(box.lastElementChild as Element, 0)).toBe(120 + FIT_SLACK_PX);
    expect(widestCell(document.createElement("span"), 0)).toBeUndefined();
  });

  it("is what a double click on the handle sets", () => {
    const width = createPaneSize("fit.test", { initial: 100, min: 50, max: 400 });
    render(() => <ColumnGrip width={width} name="Code" fit={() => 250} />);
    fireEvent.dblClick(screen.getByRole("separator"));
    expect(width.size()).toBe(250);
  });

  it("is what Enter on the handle sets, and Enter does nothing where nothing can be measured", () => {
    const width = createPaneSize("fit.enter", { initial: 100, min: 50, max: 400 });
    const { unmount } = render(() => <ColumnGrip width={width} name="Code" fit={() => 250} />);
    fireEvent.keyDown(screen.getByRole("separator"), { key: "Enter" });
    expect(width.size()).toBe(250);
    unmount();
    const plain = createPaneSize("fit.enter.none", { initial: 100, min: 50, max: 400 });
    plain.set(300);
    render(() => <ColumnGrip width={plain} name="Code" fit={() => undefined} />);
    fireEvent.keyDown(screen.getByRole("separator"), { key: "Enter" });
    expect(plain.size()).toBe(300);
  });

  it("goes back to the first width on a double click when nothing can be measured", () => {
    const width = createPaneSize("fit.none", { initial: 100, min: 50, max: 400 });
    width.set(300);
    render(() => <ColumnGrip width={width} name="Code" fit={() => undefined} />);
    fireEvent.dblClick(screen.getByRole("separator"));
    expect(width.size()).toBe(100);
  });
});
