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

  it("counts as moving during a drag on the background and rests when it ends", () => {
    const area = document.createElement("div");
    area.setPointerCapture = () => undefined;
    const navigation = createRoot(() =>
      useNavigation(
        () => area,
        () => ({ scale: 1, x: 0, y: 0 }),
        () => undefined,
      ),
    );
    expect(navigation.moving()).toBe(false);
    navigation.start({
      button: 0,
      target: area,
      pointerId: 1,
      preventDefault: () => undefined,
    } as unknown as PointerEvent);
    expect(navigation.moving()).toBe(true);
    navigation.stop();
    expect(navigation.moving()).toBe(false);
  });
});
