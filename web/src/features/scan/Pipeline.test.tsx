import { render, screen } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, serve, useServerSession } from "../../tests/commands";
import { Pipeline } from "./Pipeline";
import { applyEvent } from "./run";
import type { Run, WireEvent } from "./types";

const STARTED = 1_000_000;

function writing(step: string, number: number): WireEvent {
  return {
    type: "scan_progressed",
    project: 1,
    stage: "persist",
    done: 0,
    total: 1,
    step,
    step_number: number,
    steps: 11,
  };
}

describe("Pipeline while the snapshot is written", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(STARTED);
    setLanguage("de");
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("shows the step with its place and a time that keeps running between events", () => {
    const run: Run[] = applyEvent([], writing("reference_indexes", 5), STARTED);
    render(() => <Pipeline run={run[0]} />);
    expect(screen.getByText("Verweis-Indizes anlegen · 5 / 11 · seit 0:00")).toBeTruthy();
    vi.advanceTimersByTime(252_000);
    expect(screen.getByText("Verweis-Indizes anlegen · 5 / 11 · seit 4:12")).toBeTruthy();
  });

  it("shows the usual detail of the stage when no step is reported", () => {
    const run: Run[] = applyEvent(
      [],
      { type: "scan_progressed", project: 1, stage: "persist", done: 0, total: 1 },
      STARTED,
    );
    render(() => <Pipeline run={run[0]} />);
    expect(screen.getByText("SQLite, Suchindex")).toBeTruthy();
  });
});

describe("Pipeline parse times of the languages", () => {
  const languages = [
    {
      language: "rust",
      files: 3,
      loc: 9,
      symbols: 4,
      parse_micros: 1_200_000,
      tier: "full" as const,
    },
    {
      language: "python",
      files: 3,
      loc: 9,
      symbols: 4,
      parse_micros: 3_400_000,
      tier: "full" as const,
    },
    { language: "go", files: 1, loc: 2, symbols: 1, parse_micros: null, tier: null },
  ];
  const over: WireEvent[] = [
    { type: "scan_progressed", project: 1, stage: "analyze", done: 4, total: 4 },
    { type: "scan_progressed", project: 1, stage: "resolve", done: 0, total: 0 },
  ];
  const fold = (events: WireEvent[]) =>
    events.reduce<Run[]>((runs, event) => applyEvent(runs, event, STARTED), [])[0];

  beforeEach(() => setLanguage("en"));

  it("lists them as sub-steps of Parse, slowest first, once the stage is over", () => {
    render(() => <Pipeline run={fold(over)} languages={languages} />);
    const list = screen.getByRole("list", {
      name: "Share of the parse time per language (last full scan)",
    });
    expect(list.textContent).toMatch(/Python.*73\.9%.*3\.40 s.*Rust.*26\.1%.*1\.20 s/);
    expect(list.textContent).not.toMatch(/Go/);
  });

  it("shows none while the stage still parses", () => {
    render(() => (
      <Pipeline
        run={fold(over.slice(0, 1).map((e) => ({ ...e, done: 1 })))}
        languages={languages}
      />
    ));
    expect(screen.queryByRole("list", { name: /Share of the parse time per language/ })).toBeNull();
  });
});
