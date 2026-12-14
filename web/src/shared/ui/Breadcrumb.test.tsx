import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { Breadcrumb } from "./Breadcrumb";

describe("Breadcrumb", () => {
  it("shows every step but the last as a link and the last as the current place", () => {
    const pick = vi.fn();
    const steps = ["All", "tests", "Nordhafen.Tests"].map((text) => ({
      id: text,
      text,
      onSelect: () => pick(text),
    }));
    render(() => <Breadcrumb steps={steps} label="Way" />);
    expect(screen.getAllByRole("link").map((link) => link.textContent)).toEqual(["All", "tests"]);
    expect(screen.getByText("Nordhafen.Tests")).toHaveAttribute("aria-current", "page");
    fireEvent.click(screen.getByText("tests"));
    expect(pick).toHaveBeenCalledWith("tests");
  });
});
