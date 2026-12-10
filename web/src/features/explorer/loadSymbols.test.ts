import { afterEach, describe, expect, it, vi } from "vitest";
import { ORDER } from "../../tests/explorer";
import { READ_PARALLEL } from "./consts";
import { forgetExplorer, loadSymbol, loadSymbols } from "./explorer";

const run = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));

afterEach(() => {
  run.mockReset();
  forgetExplorer();
});

describe("reading symbols for a filter", () => {
  it("reads a symbol once while it is being read", async () => {
    run.mockImplementation(async (_command, args: { symbol: number }) => ({
      ...ORDER,
      id: args.symbol,
    }));
    await Promise.all([loadSymbol(1, 7), loadSymbol(1, 7)]);
    await loadSymbol(1, 7);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("reads at most a few symbols at the same time, each one once", async () => {
    let running = 0;
    let most = 0;
    run.mockImplementation(async (_command, args: { symbol: number }) => {
      running += 1;
      most = Math.max(most, running);
      await Promise.resolve();
      running -= 1;
      return { ...ORDER, id: args.symbol };
    });
    const ids = Array.from({ length: 20 }, (_, index) => 100 + index);
    await Promise.all([loadSymbols(1, ids), loadSymbols(1, ids)]);
    expect(run).toHaveBeenCalledTimes(ids.length);
    expect(most).toBeLessThanOrEqual(READ_PARALLEL);
  });
});
