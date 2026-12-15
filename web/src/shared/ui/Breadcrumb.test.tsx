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

  it("gives a step its own address and leaves a click with a key held to the browser", () => {
    const pick = vi.fn();
    const steps = [
      { id: "a", text: "A", onSelect: pick, href: "/stats?folder=a" },
      { id: "b", text: "B", onSelect: pick },
    ];
    render(() => <Breadcrumb steps={steps} label="Way" />);
    const link = screen.getByRole("link", { name: "A" });
    expect(link).toHaveAttribute("href", "/stats?folder=a");
    // jsdom cannot navigate; the browser would open the address here.
    link.addEventListener("click", (event) => event.preventDefault());
    fireEvent.click(link, { ctrlKey: true });
    expect(pick).not.toHaveBeenCalled();
    fireEvent.click(link);
    expect(pick).toHaveBeenCalledTimes(1);
  });
});
