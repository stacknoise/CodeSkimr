import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { PROJECT_ROW } from "../../tests/project-row";
import { resetDrift } from "./drift";
import { DriftScreen } from "./DriftScreen";
import type { DriftReport } from "./types";

const DAY = 86_400;
const START = 1_700_000_000;

function points(values: (number | null)[]) {
  return values.map((value, index) => ({ at: START + index * DAY, value }));
}

const REPORT: DriftReport = {
  schema: 1,
  grouping: "scan",
  scans: 3,
  first_at: START,
  series: [
    { figure: "layer_violations_new", points: points([4, 6, 5]) },
    { figure: "layer_violations_old", points: points([9, 9, 8]) },
    { figure: "module_cycles", points: points([1, null, 2]) },
    { figure: "coupling_ce", points: points([20, 21, 22]) },
  ],
  markers: [
    { at: START + DAY, kind: "program_version", program_version: "1.1.0" },
    { at: START + 2 * DAY, kind: "rules_changed", program_version: null },
  ],
  rows: [
    { figure: "layer_violations_new", now: 5, days_30: 4, days_180: null, verdict: "worse" },
    { figure: "layer_violations_old", now: 8, days_30: 9, days_180: null, verdict: "better" },
    { figure: "module_cycles", now: 2, days_30: 2, days_180: null, verdict: "same" },
    { figure: "coupling_ce", now: 22, days_30: null, days_180: null, verdict: "unknown" },
  ],
};

useServerSession();

beforeEach(() => {
  resetDrift();
  openProject(1);
  setLanguage("en");
});

function served(report: DriftReport) {
  serve({
    "projects.list": () => answer([PROJECT_ROW]),
    "stats.drift": () => answer(report),
  });
}

describe("DriftScreen (ADR 0219)", () => {
  it("draws the three charts with their markers and the table of the figures", async () => {
    served(REPORT);
    render(() => <DriftScreen />);
    expect(await screen.findByRole("img", { name: "Chart: Layer violations" })).toBeTruthy();
    expect(screen.getByRole("img", { name: "Chart: Cycles between modules" })).toBeTruthy();
    expect(screen.getByRole("img", { name: "Chart: Coupling (Ce, sum)" })).toBeTruthy();
    expect(screen.getAllByText("Version 1.1.0").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Rules changed").length).toBeGreaterThan(0);
    const table = screen.getByRole("table", { name: "The figures now and before" });
    expect(table.textContent).toContain("worse");
    expect(table.textContent).toContain("no comparison yet");
  });

  it("asks for the window and the grouping that were chosen", async () => {
    served(REPORT);
    render(() => <DriftScreen />);
    await screen.findByRole("table", { name: "The figures now and before" });
    fireEvent.change(screen.getByLabelText("Put together"), { target: { value: "week" } });
    await waitFor(() => {
      const last = fetchMock.mock.calls
        .filter(([path]) => path === "/api/v1/commands/stats.drift")
        .map(([, init]) => JSON.parse((init as RequestInit).body as string));
      expect(last.at(-1)).toMatchObject({ project: 1, grouping: "week", window_days: 180 });
    });
  });

  it("says that there is no series yet instead of drawing empty charts", async () => {
    served({ ...REPORT, scans: 0, series: [], markers: [], rows: [] });
    render(() => <DriftScreen />);
    expect(await screen.findByText(/no scan with figures yet/)).toBeTruthy();
    expect(screen.queryByRole("img")).toBeNull();
  });
});
