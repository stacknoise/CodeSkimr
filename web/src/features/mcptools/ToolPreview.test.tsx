import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { ToolPreview } from "./ToolPreview";
import type { ToolGroupState } from "./types";

const GROUPS: ToolGroupState[] = [
  {
    group: "check_scan",
    writes: false,
    tools: [
      { name: "rescan", on: false, locked: true, bytes: 100 },
      { name: "check_rules", on: true, bytes: 250 },
    ],
  },
  {
    group: "review_changes",
    writes: false,
    tools: [{ name: "get_review", on: false, bytes: 400 }],
  },
  {
    group: "write_architecture",
    writes: true,
    tools: [{ name: "edit_architecture", on: false, locked: true, bytes: 300 }],
  },
  {
    group: "write_explanations",
    writes: true,
    tools: [{ name: "sync_explanations", on: true, older_off: true, bytes: 500 }],
  },
  {
    group: "search_read",
    writes: false,
    tools: [{ name: "search_symbols", on: true, bytes: 1000 }],
  },
];

describe("ToolPreview", () => {
  it("says for each group whether it is on, partly or off and by whom", () => {
    render(() => <ToolPreview groups={GROUPS} title="List" />);
    expect(screen.getByText("partly")).toBeTruthy();
    expect(screen.getAllByText("off: project").length).toBe(2);
    expect(screen.getByText("off: app")).toBeTruthy();
    expect(screen.getAllByText("on").length).toBe(1);
  });

  it("does not count a tool that an older switch still holds off", () => {
    render(() => <ToolPreview groups={GROUPS} title="List" />);
    expect(screen.getByText("0 of 1 tools · off: sync_explanations")).toBeTruthy();
  });

  it("adds up the tools and the characters of what is offered", () => {
    render(() => <ToolPreview groups={GROUPS} title="List" />);
    expect(screen.getByText(/Together 2 tools, about 1,?250 characters/)).toBeTruthy();
  });
});
