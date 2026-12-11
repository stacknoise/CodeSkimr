import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { VIEW, VIEW_STORAGE_KEY } from "./consts";

/** A view that existed once (the local pseudocode) and is gone. */
const DROPPED_VIEW = "pseudo";

beforeEach(() => {
  window.localStorage.clear();
  vi.resetModules();
});
afterEach(() => window.localStorage.clear());

/** Loads the module anew, as a reload of the page does. */
async function reload() {
  return import("./explain");
}

describe("the chosen view", () => {
  it("is the flow diagram if nothing was chosen", async () => {
    expect((await reload()).explainView()).toBe(VIEW.flow);
  });

  it("is kept in the browser when it is chosen", async () => {
    (await reload()).chooseView(VIEW.flow);
    expect(window.localStorage.getItem(VIEW_STORAGE_KEY)).toBe(VIEW.flow);
  });

  it("falls back to the flow diagram for a view that does not exist any more", async () => {
    window.localStorage.setItem(VIEW_STORAGE_KEY, DROPPED_VIEW);
    expect((await reload()).explainView()).toBe(VIEW.flow);
  });
});
