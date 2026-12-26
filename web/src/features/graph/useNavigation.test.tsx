import { createRoot } from "solid-js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MOVING_IDLE_MS } from "./consts";
import { useNavigation } from "./useNavigation";

describe("useNavigation: moving", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("counts as moving while the wheel turns and rests shortly after the last step", () => {
    const area = document.createElement("div");
    let dispose: () => void = () => undefined;
    const navigation = createRoot((stop) => {
      dispose = stop;
      return useNavigation(
        () => area,
        () => ({ scale: 1, x: 0, y: 0 }),
        () => undefined,
      );
    });
    expect(navigation.moving()).toBe(false);
    area.dispatchEvent(new WheelEvent("wheel", { deltaY: 100, cancelable: true }));
    expect(navigation.moving()).toBe(true);
    vi.advanceTimersByTime(MOVING_IDLE_MS - 1);
    expect(navigation.moving()).toBe(true);
    vi.advanceTimersByTime(2);
    expect(navigation.moving()).toBe(false);
    dispose();
  });
});
