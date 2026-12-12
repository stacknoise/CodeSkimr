import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { ActionMenu } from "./ActionMenu";

describe("ActionMenu", () => {
  it("lists the entries under one button, runs the pressed one and closes", () => {
    const first = vi.fn();
    const second = vi.fn();
    render(() => (
      <ActionMenu
        label="Path"
        items={[
          { id: "a", label: "From here", title: "Start", onSelect: first },
          { id: "b", label: "To here", onSelect: second },
        ]}
      />
    ));
    expect(screen.queryByRole("menuitem")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Path" }));
    expect(screen.getByRole("menuitem", { name: "From here" })).toHaveAttribute("title", "Start");
    fireEvent.click(screen.getByRole("menuitem", { name: "To here" }));
    expect(second).toHaveBeenCalledTimes(1);
    expect(first).not.toHaveBeenCalled();
    expect(screen.queryByRole("menuitem")).toBeNull();
  });

  it("closes with Esc", () => {
    render(() => (
      <ActionMenu label="Path" items={[{ id: "a", label: "From here", onSelect: vi.fn() }]} />
    ));
    fireEvent.click(screen.getByRole("button", { name: "Path" }));
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("menuitem")).toBeNull();
  });
});
