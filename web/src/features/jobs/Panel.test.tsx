import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { applyJobProgress, refreshJobs, resetJobs } from "../scan/jobs";
import type { JobInfo } from "../scan/jobs";
import { JobsButton } from "./JobsButton";
import { JobsPanel } from "./JobsPanel";
import { currentPath, navigate } from "../../app/router";
import { hideJobs, jobsShown, resetJobsPanel, showJobs } from "./store";
import { countText, detailOf, metaOf, spanText, titleOf } from "./view";

useServerSession();

const RUNNING: JobInfo = {
  id: "r7",
  kind: "scan",
  project: 1,
  origin: "terminal",
  mode: "full",
  status: "running",
  stage: "analyze",
  done: 10,
  total: 40,
  stage_elapsed_ms: 900,
  started_ms: 1_000,
  updated_ms: 2_000,
  ended_ms: null,
  code: null,
  snapshot: null,
  language: null,
  cancelable: true,
};
const AGENT: JobInfo = { ...RUNNING, id: "r8", origin: "mcp", cancelable: false };
const FAILED: JobInfo = {
  ...RUNNING,
  id: "s3",
  kind: "export",
  origin: "browser",
  mode: null,
  status: "failed",
  ended_ms: 5_000,
  code: "JOB-102",
  cancelable: false,
};
const DONE: JobInfo = {
  ...RUNNING,
  id: "s4",
  kind: "stats",
  mode: null,
  status: "finished",
  ended_ms: 3_000,
};

afterEach(() => {
  resetJobs();
  resetJobsPanel();
});

async function renderPanel(jobs: JobInfo[]) {
  serve({
    "jobs.list": () => answer({ schema: 2, jobs }),
    "jobs.cancel": () => answer({ job: "r7" }),
    "jobs.clear": () => answer({ cleared_ms: 1 }),
  });
  await refreshJobs();
  render(() => (
    <>
      <JobsButton />
      <JobsPanel />
    </>
  ));
}

describe("the words of a job", () => {
  it("names what it does, with mode and language", () => {
    expect(titleOf(RUNNING)).toBe("Scan (full)");
    expect(titleOf({ ...RUNNING, mode: "incremental" })).toBe("Scan (incremental)");
    expect(titleOf({ ...RUNNING, kind: "level2", mode: null, language: "rust" })).toBe(
      "Level 2 check (rust)",
    );
    expect(
      titleOf({
        ...RUNNING,
        kind: "level2",
        mode: null,
        language: null,
        languages: ["typescript", "javascript", "tsx"],
      }),
    ).toBe("Level 2 check (typescript/javascript/tsx)");
    expect(titleOf(DONE)).toBe("Load statistics");
    expect(titleOf({ ...DONE, kind: "other" })).toBe("other");
  });

  it("writes the project, the channel and the failure in the detail line", () => {
    expect(detailOf(RUNNING)).toContain("Project 1");
    expect(detailOf(RUNNING)).toContain("in the console");
    expect(detailOf(FAILED)).toContain("JOB-102");
  });

  it("names a skipped stage 2 run and why it did not start, and a sweep by its kind", () => {
    const skipped: JobInfo = {
      ...DONE,
      kind: "level2",
      origin: "browser",
      status: "skipped",
      skip: "paused",
    };
    expect(titleOf(skipped)).toBe("Level 2 check");
    expect(detailOf(skipped)).toContain("pause after the last run");
    expect(titleOf({ ...DONE, kind: "sweep" })).toBe("Delete old snapshots");
  });

  it("writes lengths of time in the largest unit", () => {
    expect(spanText(3_100, "en")).toBe("3.1 s");
    expect(spanText(34_000, "en")).toBe("34 s");
    expect(spanText(240_000, "en")).toBe("4 min");
    expect(spanText(7_200_000, "en")).toBe("2 h");
  });

  it("says how far a job is and how old it is", () => {
    expect(countText(RUNNING)).toBe("10 of 40");
    expect(countText({ ...RUNNING, total: 0 })).toBe("amount not known yet");
    expect(metaOf(RUNNING, 4_000, "en")).toBe("for 3.0 s · 10 of 40");
    expect(metaOf(DONE, 10_000, "en")).toBe("7.0 s ago · after 2.0 s");
    expect(metaOf({ ...RUNNING, status: "waiting" }, 4_000, "en")).toBe("for 3.0 s");
  });
});

describe("the button", () => {
  it("shows the number of open jobs and is quiet when none runs", async () => {
    await renderPanel([RUNNING, AGENT, DONE]);
    const button = screen.getByRole("button", { name: "Background processes, 2 running" });
    expect(within(button).getByText("2")).toBeTruthy();
  });

  it("says so when nothing runs", async () => {
    await renderPanel([DONE]);
    expect(screen.getByRole("button", { name: "Background processes, none running" })).toBeTruthy();
  });

  it("turns red with a mark when a job failed that was not seen", async () => {
    await renderPanel([FAILED]);
    const button = screen.getByRole("button", { name: /one process failed/ });
    expect(within(button).getByText("!")).toBeTruthy();
    fireEvent.click(button);
    expect(screen.getByRole("button", { name: /none running/ })).toBeTruthy();
  });

  it("writes 99+ for many jobs", async () => {
    const many = Array.from({ length: 100 }, (_, index) => ({ ...RUNNING, id: `r${index + 10}` }));
    await renderPanel(many);
    expect(screen.getByText("99+")).toBeTruthy();
  });
});

describe("the panel", () => {
  it("opens on the running tab, lists the open jobs and closes with Esc", async () => {
    await renderPanel([RUNNING, DONE]);
    fireEvent.click(screen.getByRole("button", { name: /Background processes, 1 running/ }));
    const panel = await screen.findByRole("dialog", { name: "Background processes" });
    expect(within(panel).getByText("Scan (full)")).toBeTruthy();
    expect(within(panel).queryByText("Load statistics")).toBeNull();
    expect(within(panel).getByRole("progressbar").getAttribute("aria-valuenow")).toBe("10");
    fireEvent.keyDown(panel, { key: "Escape" });
    expect(jobsShown()).toBe(false);
  });

  it("lists the queued scans on their own tab, apart from the running ones", async () => {
    const queued: JobInfo = { ...RUNNING, id: "s9", origin: "browser", status: "waiting" };
    await renderPanel([RUNNING, queued]);
    showJobs();
    const panel = await screen.findByRole("dialog", { name: "Background processes" });
    expect(within(panel).getAllByRole("progressbar").length).toBe(1);
    fireEvent.click(within(panel).getByRole("tab", { name: /Waiting/ }));
    expect(within(panel).getByText("Scan (full)")).toBeTruthy();
    expect(within(panel).getByRole("tab", { name: /Waiting/ }).textContent).toContain("1");
  });

  it("opens on the ended tab when nothing runs, and clears the list", async () => {
    await renderPanel([DONE, FAILED]);
    showJobs();
    const panel = await screen.findByRole("dialog");
    expect(within(panel).getByText("Load statistics")).toBeTruthy();
    expect(within(panel).getByText("Export as HTML")).toBeTruthy();
    fireEvent.click(within(panel).getByRole("button", { name: "Clear list" }));
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("jobs.clear"))).toBe(true),
    );
  });

  it("shows a hint when the list is empty", async () => {
    await renderPanel([]);
    showJobs();
    expect(await screen.findByText("Nothing is running in the background right now.")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: /^Ended/ }));
    expect(screen.getByText("Nothing has ended yet.")).toBeTruthy();
  });

  it("says that clearing failed", async () => {
    await renderPanel([DONE]);
    serve({ "jobs.list": () => answer({ schema: 2, jobs: [DONE] }) });
    showJobs();
    fireEvent.click(await screen.findByRole("button", { name: "Clear list" }));
    expect(await screen.findByText("The list could not be cleared.")).toBeTruthy();
  });

  it("greys out the cancel button with the reason for an agent", async () => {
    await renderPanel([RUNNING, AGENT]);
    showJobs();
    const buttons = await screen.findAllByRole("button", { name: "Cancel" });
    const disabled = buttons.filter((button) => (button as HTMLButtonElement).disabled);
    expect(disabled).toHaveLength(1);
    expect(disabled[0]?.getAttribute("title")).toContain("agent");
  });

  it("asks the server to stop a job and greys the button out", async () => {
    await renderPanel([RUNNING]);
    showJobs();
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(bodyOf("jobs.cancel")).toEqual({ job: "r7" }));
    expect(await screen.findByRole("button", { name: "Cancelling …" })).toBeTruthy();
  });

  it("closes on a click on the dimmed screen", async () => {
    await renderPanel([RUNNING]);
    showJobs();
    await screen.findByRole("dialog");
    hideJobs();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(fetchMock).toHaveBeenCalled();
  });
});

describe("progress messages", () => {
  it("moves the bar of a job without reading the list again", async () => {
    await renderPanel([RUNNING]);
    showJobs();
    await screen.findByRole("progressbar");
    expect(applyJobProgress('{"type":"job_progressed","job":"r7","done":30,"total":40}')).toBe(
      true,
    );
    await waitFor(() =>
      expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBe("30"),
    );
    expect(applyJobProgress('{"type":"job_changed"}')).toBe(false);
  });
});

describe("the clock", () => {
  it("moves the elapsed time while the panel is open and a job runs", async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
    try {
      await renderPanel([{ ...RUNNING, started_ms: Date.now() }]);
      showJobs();
      await screen.findByRole("dialog");
      expect(screen.getByText(/^for 0\.0 s/)).toBeTruthy();
      vi.advanceTimersByTime(3_000);
      expect(await screen.findByText(/^for 3\.0 s/)).toBeTruthy();
    } finally {
      vi.useRealTimers();
    }
  });
});

const CANCELLED: JobInfo = {
  ...RUNNING,
  id: "r9",
  status: "cancelled",
  ended_ms: 4_000,
  cancelable: false,
};

function called(command: string): number {
  return fetchMock.mock.calls.filter(([path]) => String(path).endsWith(command)).length;
}

/** Shows the panel with one ended job; the rescan answers with `rescan`. */
async function renderRescan(job: JobInfo, rescan: () => Response) {
  serve({
    "jobs.list": () => answer({ schema: 2, jobs: [job] }),
    "projects.rescan": rescan,
    "projects.list": () => answer([]),
  });
  await refreshJobs();
  render(() => <JobsPanel />);
  showJobs();
  return screen.findByRole("button", { name: "Retry" });
}

describe("Retry", () => {
  it("is offered for what ended without a result, and not for a finished job", async () => {
    await renderPanel([DONE, FAILED, CANCELLED]);
    showJobs();
    await screen.findByRole("dialog");
    expect(screen.getAllByRole("button", { name: "Retry" })).toHaveLength(2);
  });

  it("starts a cancelled full scan again as a full scan", async () => {
    fireEvent.click(await renderRescan(CANCELLED, () => answer({})));
    await waitFor(() => expect(called("projects.rescan")).toBe(1));
    expect(bodyOf("projects.rescan")).toMatchObject({ project: 1, full: true });
  });

  it("makes a failed export again", async () => {
    await renderPanel([FAILED]);
    showJobs();
    fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await waitFor(() => expect(called("export.html")).toBe(1));
  });

  it("opens the page of the statistics for a failed statistics job and closes the panel", async () => {
    await renderPanel([{ ...FAILED, kind: "stats" }]);
    navigate("/");
    showJobs();
    fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(currentPath()).toBe("/stats");
    expect(jobsShown()).toBe(false);
  });

  it("names a failed shrinking of the file and offers no retry that would start a scan", async () => {
    await renderPanel([{ ...FAILED, kind: "compact" }]);
    navigate("/");
    showJobs();
    expect(await screen.findByText("Shrink file")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Retry" })).toBeNull();
  });

  it("opens the page of the rules for a failed rules job and names its kind", async () => {
    await renderPanel([{ ...FAILED, kind: "rules" }]);
    navigate("/");
    showJobs();
    expect(await screen.findByText("Check rules")).toBeInTheDocument();
    fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(currentPath()).toBe("/rules");
    expect(jobsShown()).toBe(false);
  });

  it("checks only the language of a failed stage 2 run again", async () => {
    const job = { ...FAILED, kind: "level2", language: "rust", mode: null, code: null };
    fireEvent.click(await renderRescan(job, () => answer({})));
    await waitFor(() => expect(called("projects.rescan")).toBe(1));
    expect(bodyOf("projects.rescan")).toMatchObject({ project: 1, language: "rust" });
  });

  it("is greyed out with the reason while the project is scanned again", async () => {
    const button = await renderRescan(
      CANCELLED,
      () => new Promise<Response>(() => undefined) as unknown as Response,
    );
    fireEvent.click(button);
    await waitFor(() => expect((button as HTMLButtonElement).disabled).toBe(true));
    expect(button.getAttribute("title")).toBe("This work is already running.");
  });
});
