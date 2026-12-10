import { createRoot, createSignal } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NOW_TICK_MS } from "./consts";
import { useNow } from "./useNow";

describe("useNow", () => {
  afterEach(() => vi.useRealTimers());

  it("moves on every tick while running and stops after the owner is gone", () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(0));
    const { dispose, now } = createRoot((stop) => ({ dispose: stop, now: useNow(() => true) }));
    expect(now()).toBe(0);
    vi.advanceTimersByTime(NOW_TICK_MS);
    expect(now()).toBe(NOW_TICK_MS);
    vi.advanceTimersByTime(NOW_TICK_MS);
    expect(now()).toBe(NOW_TICK_MS * 2);
    dispose();
    vi.advanceTimersByTime(NOW_TICK_MS);
    expect(now()).toBe(NOW_TICK_MS * 2);
  });

  it("has no timer while nothing runs and reads the time when the operation changes", () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(0));
    const [running, setRunning] = createSignal(false);
    const { dispose, now } = createRoot((stop) => ({ dispose: stop, now: useNow(running) }));
    vi.advanceTimersByTime(NOW_TICK_MS * 3);
    expect(vi.getTimerCount()).toBe(0);
    expect(now()).toBe(0);
    setRunning(true);
    expect(now()).toBe(NOW_TICK_MS * 3);
    expect(vi.getTimerCount()).toBe(1);
    vi.advanceTimersByTime(NOW_TICK_MS);
    setRunning(false);
    expect(vi.getTimerCount()).toBe(0);
    dispose();
  });
});
