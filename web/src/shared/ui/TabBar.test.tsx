import { fireEvent, render, screen } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { TabBar } from "./TabBar";

const TABS = [
  { id: "a", label: "First", count: 3 },
  { id: "b", label: "Second" },
] as const;

function Bar() {
  const [current, setCurrent] = createSignal<"a" | "b">("a");
  return <TabBar tabs={TABS} current={current()} idPrefix="t-" onSelect={setCurrent} />;
}

describe("TabBar", () => {
  it("marks the tab that is shown and shows the count of a tab that has one", () => {
    render(() => <Bar />);
    expect(screen.getByRole("tab", { name: "First 3" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByRole("tab", { name: "Second" })).toHaveAttribute("tabindex", "-1");
  });

  it("selects a tab by click and moves along the tabs with the arrow keys", () => {
    render(() => <Bar />);
    fireEvent.click(screen.getByRole("tab", { name: "Second" }));
    expect(screen.getByRole("tab", { name: "Second" })).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(screen.getByRole("tablist"), { key: "ArrowRight" });
    expect(screen.getByRole("tab", { name: "First 3" })).toHaveAttribute("aria-selected", "true");
  });
});
