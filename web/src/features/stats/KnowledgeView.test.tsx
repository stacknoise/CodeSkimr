import { fireEvent, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, fetchMock, openStatsTab, useStatsSession } from "../../tests/statsKit";
import type { KnowledgeAnswer, KnowledgeModule } from "./types";

function module(name: string, patch: Partial<KnowledgeModule> = {}): KnowledgeModule {
  return {
    name,
    lines: 8420,
    files: 12,
    files_left_out: 0,
    nobody: 3,
    bus_factor: 3,
    hint: null,
    persons: [
      { who: "Ada Example", share: 61 },
      { who: "Bob Sample", share: 25 },
    ],
    others: 11,
    ...patch,
  };
}

const READY: KnowledgeAnswer = {
  enabled: true,
  state: "ready",
  old: true,
  computed: 1_765_000_000,
  partial: true,
  files_left_out: 4,
  depth_months: 12,
  modules: [
    module("Shop.Orders"),
    module("Shop.Pricing", {
      bus_factor: 1,
      hint: "only_one",
      persons: [{ who: "Cy Test", share: 88 }],
    }),
    module("Shop.Tiny", { lines: 50, bus_factor: null, hint: "history_too_short", persons: [] }),
  ],
};

useStatsSession();

async function openKnowledge(found: KnowledgeAnswer) {
  await openStatsTab(/Knowledge distribution/, {
    "git_history.knowledge": () => answer(found),
    "git_history.knowledge_read": () => answer({ started: true }),
  });
}

describe("the tab Knowledge distribution (ADR 0263, package 5)", () => {
  it("lists the modules with main author, bus factor and hint, under a notice about personal data", async () => {
    await openKnowledge(READY);
    const table = await screen.findByRole("table", { name: "Knowledge distribution per module" });
    expect(table.textContent).toContain("Shop.Orders");
    expect(table.textContent).toContain("Ada Example · 61 %");
    expect(table.textContent).toContain("3 persons");
    expect(table.textContent).toContain("1 person");
    expect(table.textContent).toContain("only one person");
    expect(table.textContent).toContain("no person named");
    expect(table.textContent).toContain("history too short");
    expect(screen.getByText("Personal data.")).toBeTruthy();
  });

  it("says when the reading is incomplete or old", async () => {
    await openKnowledge(READY);
    expect(await screen.findByText("incomplete: 4 files not read")).toBeTruthy();
    expect(screen.getByText("the repository has moved on since")).toBeTruthy();
  });

  it("starts the reading from the button", async () => {
    await openKnowledge(READY);
    fireEvent.click(await screen.findByRole("button", { name: "Read again" }));
    const asked = fetchMock.mock.calls.map(([path]) => path);
    expect(asked).toContain("/api/v1/commands/git_history.knowledge_read");
  });

  it("offers the first reading when nothing was read", async () => {
    await openKnowledge({ ...READY, state: "none", modules: [], computed: null });
    expect(await screen.findByText(/Nothing was read yet/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Read knowledge distribution" })).toBeTruthy();
  });

  it("says that the history is off and offers the settings", async () => {
    await openKnowledge({ ...READY, enabled: false, state: "none", modules: [] });
    expect(await screen.findByText(/switched off/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Open settings" })).toBeTruthy();
  });
});
