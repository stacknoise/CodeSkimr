import { render } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { useUsagesKeys } from "./keys";

/** Mounts the keys of the screen with spies and returns them. */
function mount() {
  const keys = { step: vi.fn(), open: vi.fn() };
  render(() => {
    useUsagesKeys(keys);
    return <div />;
  });
  return keys;
}

/** Presses `key` on the document; `taken` marks the event as taken by an element ahead of it. */
function press(key: string, taken = false): void {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
  if (taken) {
    event.preventDefault();
  }
  document.dispatchEvent(event);
}

describe("useUsagesKeys", () => {
  it("opens the selected hit on Enter and steps on F8", () => {
    const keys = mount();
    press("Enter");
    press("F8");
    expect(keys.open).toHaveBeenCalledTimes(1);
    expect(keys.step).toHaveBeenCalledTimes(1);
  });

  it("leaves a key alone that an element took already, like Enter on a column handle", () => {
    const keys = mount();
    press("Enter", true);
    press("F8", true);
    expect(keys.open).not.toHaveBeenCalled();
    expect(keys.step).not.toHaveBeenCalled();
  });
});
