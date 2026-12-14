import { afterEach, describe, expect, it, vi } from "vitest";

const navigate = vi.hoisted(() => vi.fn());
vi.mock("../../app/router", () => ({ navigate }));

import { graphIsOffered, showInGraph, withdrawGraph } from "./show";

afterEach(() => vi.restoreAllMocks());

describe("the jumps to the dependency map", () => {
  it("are offered at first and gone once the page withdraws them", async () => {
    expect(graphIsOffered()).toBe(true);
    withdrawGraph();
    expect(graphIsOffered()).toBe(false);
    await showInGraph(1, 2);
    expect(navigate).not.toHaveBeenCalled();
  });
});
