import { afterEach, describe, expect, it, vi } from "vitest";
import { alignColumns } from "./alignColumns";

const WIDE = [120, 80];
const NARROW = [60, 200];

/** A box with two lists of two head cells each, whose natural widths are `WIDE` and `NARROW`. */
function box(): HTMLElement {
  const root = document.createElement("div");
  root.innerHTML = [WIDE, NARROW]
    .map(
      (widths) =>
        `<table><thead><tr>${widths.map((w) => `<th data-w="${w}"></th>`).join("")}</tr></thead></table>`,
    )
    .join("");
  return root;
}

/** The minimum widths set on all head cells, in document order. */
function minWidths(root: HTMLElement): string[] {
  return Array.from(root.querySelectorAll<HTMLElement>("th")).map((cell) => cell.style.minWidth);
}

describe("alignColumns", () => {
  afterEach(() => vi.restoreAllMocks());

  it("gives every column of both lists the widest natural width of the two", () => {
    vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockImplementation(function (
      this: HTMLElement,
    ) {
      return Number(this.dataset.w);
    });
    const root = box();
    alignColumns(root);
    const widths = minWidths(root);
    expect(widths).toEqual(["120px", "200px", "120px", "200px"]);
  });

  it("leaves a list without width alone", () => {
    const root = box();
    alignColumns(root);
    const widths = minWidths(root);
    expect(widths).toEqual(["", "", "", ""]);
  });
});
