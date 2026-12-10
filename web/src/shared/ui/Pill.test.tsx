import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { Pill } from "./Pill";

describe("Pill", () => {
  it("names its whole text in the tooltip, as a narrow column cuts it", () => {
    render(() => <Pill>6 probable open</Pill>);
    expect(screen.getByText("6 probable open")).toHaveAttribute("title", "6 probable open");
  });

  it("puts its explanation behind the text", () => {
    render(() => <Pill title="Not adapted yet">open</Pill>);
    expect(screen.getByText("open")).toHaveAttribute("title", "open: Not adapted yet");
  });

  it("is marked, so that a table cell can cut it", () => {
    render(() => <Pill>x</Pill>);
    expect(screen.getByText("x")).toHaveAttribute("data-pill");
  });
});
