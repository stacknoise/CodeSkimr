import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRoot, createSignal } from "solid-js";
import { notifyDataChanged, resetDataVersions } from "./dataVersion";
import { MERGE_MS } from "./consts";
import { useLiveRefresh } from "./refresh";

beforeEach(() => {
  vi.useFakeTimers();
  resetDataVersions();
});
afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = "";
});

function open(read: (project: number) => void) {
  const [project] = createSignal<number | null>(3);
  return createRoot((dispose) => {
    useLiveRefresh(project, read);
    return dispose;
  });
}

describe("useLiveRefresh", () => {
  it("reads when the data of the open project changed, not before and not for another project", async () => {
    const read = vi.fn();
    const dispose = open(read);
    await Promise.resolve();
    notifyDataChanged(9);
    vi.advanceTimersByTime(MERGE_MS);
    await Promise.resolve();
    expect(read).not.toHaveBeenCalled();
    notifyDataChanged(3);
    vi.advanceTimersByTime(MERGE_MS);
    await Promise.resolve();
    expect(read).toHaveBeenCalledWith(3);
    dispose();
  });

  it("waits while a dialog is open and reads when it closes", async () => {
    const read = vi.fn();
    const dispose = open(read);
    const dialog = document.createElement("div");
    dialog.setAttribute("aria-modal", "true");
    document.body.append(dialog);
    notifyDataChanged(3);
    vi.advanceTimersByTime(MERGE_MS);
    await Promise.resolve();
    expect(read).not.toHaveBeenCalled();
    dialog.remove();
    await Promise.resolve();
    expect(read).toHaveBeenCalledWith(3);
    dispose();
  });
});
