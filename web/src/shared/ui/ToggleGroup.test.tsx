import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { ToggleGroup } from "./ToggleGroup";

const OPTIONS = [
  { id: "a", text: "Alpha" },
  { id: "b", text: "Beta" },
] as const;

describe("ToggleGroup", () => {
  it("presses the chosen button and reports a click on another one", () => {
    const onChange = vi.fn();
    render(() => <ToggleGroup label="Pick" options={OPTIONS} value="a" onChange={onChange} />);
    expect(screen.getByRole("group", { name: "Pick" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Alpha" })).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByRole("button", { name: "Beta" })).toHaveAttribute("aria-pressed", "false");
    fireEvent.click(screen.getByRole("button", { name: "Beta" }));
    expect(onChange).toHaveBeenCalledWith("b");
  });
});
