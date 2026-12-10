import { createRoot } from "solid-js";
import { beforeEach, describe, expect, it } from "vitest";
import { HIDDEN_LINES_PREFIX, LEGEND_DIAGRAM } from "./consts";
import { createHiddenLines } from "./hiddenLines";

const KEY = HIDDEN_LINES_PREFIX + LEGEND_DIAGRAM.usages;

beforeEach(() => sessionStorage.clear());

describe("createHiddenLines", () => {
  it("starts with every line shown", () => {
    createRoot(() => expect(createHiddenLines(LEGEND_DIAGRAM.usages).isHidden("out")).toBe(false));
  });

  it("hides and shows a line type and writes the choice to sessionStorage", () => {
    createRoot(() => {
      const lines = createHiddenLines(LEGEND_DIAGRAM.usages);
      lines.toggle("out");
      lines.toggle("in");
      expect(lines.isHidden("out")).toBe(true);
      expect(sessionStorage.getItem(KEY)).toBe("out,in");
      lines.toggle("out");
      expect(lines.isHidden("out")).toBe(false);
      expect(sessionStorage.getItem(KEY)).toBe("in");
    });
  });

  it("reads the choice of an earlier visit", () => {
    sessionStorage.setItem(KEY, "weak");
    createRoot(() => {
      const lines = createHiddenLines(LEGEND_DIAGRAM.usages);
      expect(lines.isHidden("weak")).toBe(true);
      expect(lines.isHidden("out")).toBe(false);
    });
  });
});
