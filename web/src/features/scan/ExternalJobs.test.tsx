import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, serve, useServerSession } from "../../tests/commands";
import { ExternalJobs } from "./ExternalJobs";
import { refreshJobs, resetJobs } from "./jobs";
import { JOB } from "./jobs.test";

useServerSession();

beforeEach(() => {
  resetJobs();
  setLanguage("en");
});

async function shownWith(jobs: unknown[]) {
  serve({ "jobs.list": () => answer({ schema: 1, jobs }) });
  await refreshJobs();
  render(() => <ExternalJobs project={1} />);
}

function bodyRows() {
  return within(screen.getByRole("table")).getAllByRole("row").slice(1);
}

describe("the list of the scans of other programs", () => {
  it("says that there was none when the register holds nothing for the project", async () => {
    await shownWith([{ ...JOB, project: 2 }]);
    expect(screen.getByText("No scan of another program lately.")).toBeInTheDocument();
    expect(screen.queryByRole("table")).toBeNull();
  });

  it("shows a running scan with its stage and count and the channel in words", async () => {
    await shownWith([JOB]);
    const [row] = bodyRows();
    const cells = within(row as HTMLElement);
    expect(cells.getByText("in the console")).toBeInTheDocument();
    expect(cells.getByText("running")).toBeInTheDocument();
    expect(cells.getByText("Parse: 10 of 40")).toBeInTheDocument();
  });

  it("names a failure with its code and a lost scan as ended without a sign of life", async () => {
    await shownWith([
      { ...JOB, id: "r9", status: "failed", code: "PRJ-101", ended_ms: JOB.started_ms + 5000 },
      { ...JOB, id: "r8", status: "lost", ended_ms: JOB.started_ms + 3000, origin: "mcp" },
    ]);
    expect(screen.getByText("PRJ-101")).toBeInTheDocument();
    expect(screen.getByText("ended without a sign of life")).toBeInTheDocument();
    expect(screen.getByText("by an agent (MCP)")).toBeInTheDocument();
  });

  it("says that level 1 was saved when a scan was lost after its last stage", async () => {
    await shownWith([
      {
        ...JOB,
        id: "r7",
        status: "lost",
        stage: "persist",
        done: 1,
        total: 1,
        ended_ms: JOB.started_ms + 3000,
      },
    ]);
    expect(
      screen.getByText("ended without a sign of life, level 1 saved, level 2 missing"),
    ).toBeInTheDocument();
    expect(screen.getByText("3.0 s")).toBeInTheDocument();
  });

  it("keeps the plain words for a lost scan of a channel that may run without level 2", async () => {
    await shownWith([
      {
        ...JOB,
        id: "r6",
        status: "lost",
        stage: "persist",
        done: 1,
        total: 1,
        ended_ms: JOB.started_ms + 3000,
        origin: "mcp",
      },
    ]);
    expect(screen.getByText("ended without a sign of life")).toBeInTheDocument();
  });

  it("starts with the newest scan and sorts by a column when its head is pressed", async () => {
    await shownWith([
      {
        ...JOB,
        id: "r1",
        status: "finished",
        started_ms: JOB.started_ms,
        ended_ms: JOB.started_ms + 9000,
      },
      {
        ...JOB,
        id: "r2",
        status: "finished",
        started_ms: JOB.started_ms + 60_000,
        ended_ms: JOB.started_ms + 61_000,
        origin: "watch",
      },
    ]);
    expect(
      within(bodyRows()[0] as HTMLElement).getByText("watch mode of the console"),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Duration/ }));
    expect(within(bodyRows()[0] as HTMLElement).getByText("9.0 s")).toBeInTheDocument();
  });

  it("gives every column a handle for its width", async () => {
    await shownWith([JOB]);
    expect(screen.getAllByRole("separator").length).toBeGreaterThanOrEqual(6);
  });

  it("sorts the column Kind by the words of the language, not by the stored value", async () => {
    setLanguage("de");
    await shownWith([
      { ...JOB, id: "r1", mode: "full", status: "finished", ended_ms: JOB.started_ms + 1000 },
      {
        ...JOB,
        id: "r2",
        mode: "incremental",
        status: "finished",
        started_ms: JOB.started_ms + 5000,
        ended_ms: JOB.started_ms + 6000,
      },
    ]);
    fireEvent.click(screen.getByRole("button", { name: /Art/ }));
    expect(within(bodyRows()[0] as HTMLElement).getByText("inkrementell")).toBeInTheDocument();
  });

  it("is a list like the last scans, with its title, the number of scans and one line", async () => {
    await shownWith([JOB, { ...JOB, id: "r8", status: "finished", ended_ms: JOB.started_ms + 1 }]);
    const section = screen.getByRole("region", { name: "Scans of other programs" });
    expect(within(section).getByRole("heading", { name: "Scans of other programs" })).toBeVisible();
    expect(within(section).getByText("2 scans")).toBeInTheDocument();
    expect(within(section).getByText(/Console, watch mode or agent/)).toBeInTheDocument();
  });

  it("has no column that is empty unless a scan failed", async () => {
    await shownWith([JOB]);
    expect(screen.queryByRole("button", { name: /Code/ })).toBeNull();
    expect(screen.getAllByRole("columnheader")).toHaveLength(6);
  });
});
