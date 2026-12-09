import { describe, expect, it, vi } from "vitest";
import { peekView, readScrolls, viewIfCurrent, writeQuery, writeView } from "./screenState";

describe("state of a screen in the history", () => {
  it("keeps the view in the entry and the state it already had", () => {
    window.history.replaceState({ other: 1 }, "", "/change");
    writeView("change", { project: 1, generation: 5, data: { row: "a" } });
    expect(peekView("change")?.data).toEqual({ row: "a" });
    expect((window.history.state as { other: number }).other).toBe(1);
  });

  it("gives the view back only for the same project and the same newest snapshot", () => {
    const memory = { project: 1, generation: 5, data: { row: "a" } };
    expect(viewIfCurrent(memory, 1, 5)).toEqual({ row: "a" });
    expect(viewIfCurrent(memory, 1, 6)).toBeNull();
    expect(viewIfCurrent(memory, 2, 5)).toBeNull();
    expect(viewIfCurrent(null, 1, 5)).toBeNull();
  });

  it("keeps the fragment of the address, as the export page routes by it", () => {
    window.history.replaceState(null, "", "/export.html#/graph");
    writeQuery({ view: "matrix" });
    expect(window.location.search).toBe("?view=matrix");
    expect(window.location.hash).toBe("#/graph");
  });

  it("changes the query without a new entry and leaves the view state", () => {
    window.history.replaceState(null, "", "/change");
    writeView("change", { project: 1, generation: 5, data: 1 });
    const length = window.history.length;
    writeQuery({ q: "x" });
    expect(window.location.search).toBe("?q=x");
    writeQuery({ q: "" });
    expect(window.location.search).toBe("");
    expect(window.history.length).toBe(length);
    expect(peekView("change")).not.toBeNull();
  });
});

describe("a browser that refuses to change the entry", () => {
  it("does not break the screen", () => {
    const spy = vi.spyOn(window.history, "replaceState").mockImplementation(() => {
      throw new DOMException("too many calls", "SecurityError");
    });
    expect(() => writeQuery({ q: "x" })).not.toThrow();
    expect(() => writeView("change", { project: 1, generation: 1, data: 1 })).not.toThrow();
    spy.mockRestore();
  });
});

describe("scroll positions of boxes", () => {
  it("reads the box that is the root itself and only the wanted keys", () => {
    const root = document.createElement("div");
    root.setAttribute("data-scroll-key", "main");
    root.scrollTop = 40;
    const inner = document.createElement("div");
    inner.setAttribute("data-scroll-key", "symbols");
    root.append(inner);
    expect(Object.keys(readScrolls(root)).sort()).toEqual(["main", "symbols"]);
    expect(readScrolls(root, ["main"])).toEqual({ main: 40 });
  });
});
