import { fireEvent, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { answer, fetchMock, openStatsTab, useStatsSession } from "../../tests/statsKit";
import { refreshJobs, resetJobs, type JobInfo } from "../scan/jobs";
import { busTone } from "./KnowledgeView";
import { barParts } from "./knowledge";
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

function reading(status: string): JobInfo {
  return {
    id: "s1",
    kind: "git_knowledge",
    project: 1,
    origin: "browser",
    mode: null,
    status,
    stage: null,
    language: null,
    done: 1,
    total: 2,
    stage_elapsed_ms: 0,
    started_ms: 0,
    updated_ms: 0,
    ended_ms: null,
    code: null,
    snapshot: null,
    cancelable: true,
  };
}

function loads(): number {
  return fetchMock.mock.calls.filter(([path]) => path === "/api/v1/commands/git_history.knowledge")
    .length;
}

describe("the reading of the knowledge distribution as a background process", () => {
  afterEach(resetJobs);

  it("greys the button while it runs and loads the answer again when it ends", async () => {
    let jobs: JobInfo[] = [];
    await openStatsTab(/Knowledge distribution/, {
      "git_history.knowledge": () => answer(READY),
      "jobs.list": () => answer({ jobs }),
    });
    await screen.findByRole("table", { name: "Knowledge distribution per module" });
    const before = loads();
    jobs = [reading("running")];
    await refreshJobs();
    const busy = await screen.findByRole("button", { name: "Reading in progress" });
    expect((busy as HTMLButtonElement).disabled).toBe(true);
    await waitFor(() => expect(loads()).toBeGreaterThan(before));
    const running = loads();
    jobs = [reading("finished")];
    await refreshJobs();
    await waitFor(() => expect(loads()).toBeGreaterThan(running));
    expect(await screen.findByRole("button", { name: "Read again" })).toBeTruthy();
  });
});

describe("the helpers of the knowledge distribution", () => {
  it("colours the bus factor by how many persons hold the lines", () => {
    expect([1, 2, 3, 5].map(busTone)).toEqual(["bad", "warn", "good", "good"]);
  });

  it("builds the bar by rank, drops empty parts and puts later persons into the rest", () => {
    const parts = barParts(
      module("A", {
        persons: [1, 2, 3, 4].map((rank) => ({ who: null, share: 30 - rank * 5 })),
        others: 0,
        nobody: 5,
      }),
    );
    expect(parts.map((one) => one.part)).toEqual(["first", "second", "third", "rest", "nobody"]);
    expect(parts.map((one) => one.share)).toEqual([25, 20, 15, 10, 5]);
  });

  it("reads the bar out as text without a name", async () => {
    await openKnowledge({
      ...READY,
      modules: [module("Shop.Orders", { persons: [{ who: null, share: 70 }] })],
    });
    expect(await screen.findByRole("img", { name: /70 %, 11 %, 3 %/ })).toBeTruthy();
    expect(screen.getByText("no person named")).toBeTruthy();
  });
});
