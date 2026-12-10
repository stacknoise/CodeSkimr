import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { activeCount, SwitchMenu } from "./SwitchMenu";

const ITEMS = (onChange: (on: boolean) => void) => [
  { id: "a", label: "Alpha", checked: true, onChange },
  { id: "b", label: "Beta", checked: true, onChange, off: "Not here" },
];

describe("SwitchMenu", () => {
  it("counts only the switches that are on and usable", () => {
    expect(activeCount(ITEMS(vi.fn()))).toBe(1);
  });

  it("stays open while switching, greys out with the reason and closes with Esc", () => {
    const change = vi.fn();
    render(() => <SwitchMenu label="Display (1)" items={ITEMS(change)} />);
    expect(screen.queryByRole("switch")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Display (1)" }));
    fireEvent.click(screen.getByRole("switch", { name: "Alpha" }));
    expect(change).toHaveBeenCalledWith(false);
    expect(screen.getByRole("switch", { name: "Beta" })).toHaveAttribute("title", "Not here");
    fireEvent.click(screen.getByRole("switch", { name: "Beta" }));
    expect(change).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("switch")).toBeNull();
  });
});
