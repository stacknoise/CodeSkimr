import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { SIDE_PANEL_BOUNDS } from "./consts";
import { createPaneSize } from "./paneSize";
import { SidePanel, SidePanelHead } from "./SidePanel";

beforeEach(() => localStorage.clear());

describe("the side panel", () => {
  it("is a labelled column of the shared width with a handle for it", () => {
    const pane = createPaneSize("test.side", SIDE_PANEL_BOUNDS);
    render(() => (
      <SidePanel pane={pane} label="Details">
        <SidePanelHead kind="class" title="Order" />
      </SidePanel>
    ));
    const panel = screen.getByRole("complementary", { name: "Details" });
    expect(panel.style.getPropertyValue("--panel-width")).toBe("300px");
    expect(screen.getByRole("heading", { name: "Order" })).toBeTruthy();
    expect(screen.getByText("class")).toBeTruthy();
    expect(screen.getByRole("separator")).toBeTruthy();
  });

  it("keeps the width within 280 and 480 px when the handle is moved", () => {
    const pane = createPaneSize("test.side", SIDE_PANEL_BOUNDS);
    render(() => (
      <SidePanel pane={pane} label="Details">
        <p>x</p>
      </SidePanel>
    ));
    const handle = screen.getByRole("separator");
    fireEvent.keyDown(handle, { key: "Home" });
    expect(pane.size()).toBe(SIDE_PANEL_BOUNDS.max);
    fireEvent.keyDown(handle, { key: "End" });
    expect(pane.size()).toBe(SIDE_PANEL_BOUNDS.min);
  });
});
