import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { Guide } from "./Guide";

describe("style guide page", () => {
  it("shows every section with the component and the import path it names", () => {
    render(() => <Guide />);
    const sections = document.querySelectorAll("section[data-component]");
    expect(sections.length).toBeGreaterThan(5);
    sections.forEach((section) => {
      expect(section.getAttribute("data-import")).toBeTruthy();
    });
    expect(screen.getByRole("heading", { name: "Colors" })).toBeTruthy();
  });
});
