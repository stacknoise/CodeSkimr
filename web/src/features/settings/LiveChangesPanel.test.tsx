import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { LiveChangesPanel } from "./LiveChangesPanel";
import { highlightChanges, setHighlightChanges } from "../../shared/live/preference";

describe("LiveChangesPanel", () => {
  it("shows the choice and changes it with the switch", () => {
    setHighlightChanges(true);
    render(() => <LiveChangesPanel />);
    const toggle = screen.getByRole("switch");
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    fireEvent.click(toggle);
    expect(highlightChanges()).toBe(false);
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    setHighlightChanges(true);
  });
});
