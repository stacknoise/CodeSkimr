import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { FoldSummary } from "./FoldSummary";

describe("FoldSummary", () => {
  it("shows the arrow of rule 5a in front of the text and hides it from screen readers", () => {
    const { container } = render(() => (
      <details>
        <FoldSummary>More</FoldSummary>
        <p>Body</p>
      </details>
    ));
    const summary = screen.getByText("More");
    expect(summary.tagName).toBe("SUMMARY");
    const arrow = container.querySelector("summary > span");
    expect(arrow).toHaveAttribute("aria-hidden", "true");
    expect(summary.firstElementChild).toBe(arrow);
  });
});
