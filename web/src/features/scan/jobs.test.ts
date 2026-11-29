import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import {
  jobList,
  jobListFailed,
  cancelJob,
  jobsOf,
  parseJobEvent,
  refreshJobs,
  resetJobs,
  runsElsewhere,
  stoppableJobOf,
} from "./jobs";
import type { JobInfo } from "./jobs";

export const JOB: JobInfo = {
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
  started_ms: 1_800_000_000_000,
  updated_ms: 1_800_000_002_000,
  ended_ms: null,
  code: null,
  snapshot: null,
  language: null,
  cancelable: true,
};

useServerSession();

beforeEach(() => resetJobs());
afterEach(() => resetJobs());

describe("parseJobEvent", () => {
  it("names the project of a job message and ignores everything else", () => {
    expect(parseJobEvent('{"type":"job_changed","job":4,"project":7,"status":"running"}')).toBe(7);
    expect(parseJobEvent('{"type":"scan_progressed","project":7}')).toBeNull();
    expect(parseJobEvent('{"type":"job_changed","job":4}')).toBeNull();
    expect(parseJobEvent("not json")).toBeNull();
    expect(parseJobEvent("null")).toBeNull();
  });
});

describe("runsElsewhere", () => {
  it("is true for the channels of other programs only", () => {
    expect(runsElsewhere("terminal")).toBe(true);
    expect(runsElsewhere("watch")).toBe(true);
    expect(runsElsewhere("mcp")).toBe(true);
    expect(runsElsewhere("browser")).toBe(false);
    expect(runsElsewhere(null)).toBe(false);
    expect(runsElsewhere(undefined)).toBe(false);
  });
});

describe("refreshJobs", () => {
  it("keeps what the server listed, by project", async () => {
    serve({
      "jobs.list": () => answer({ schema: 2, jobs: [JOB, { ...JOB, id: "r8", project: 2 }] }),
    });
    await refreshJobs();
    expect(jobList()).toHaveLength(2);
    expect(jobsOf(1).map((job) => job.id)).toEqual(["r7"]);
    expect(jobListFailed()).toBe(false);
  });

  it("keeps the old list and says so when the call fails", async () => {
    serve({ "jobs.list": () => answer({ schema: 2, jobs: [JOB] }) });
    await refreshJobs();
    fetchMock.mockImplementation(() => Promise.reject(new TypeError("offline")));
    await refreshJobs();
    expect(jobList()).toHaveLength(1);
    expect(jobListFailed()).toBe(true);
    vi.clearAllMocks();
  });
});

describe("jobsOf", () => {
  it("leaves out a row of the channel browser: those scans are in the history", async () => {
    serve({
      "jobs.list": () =>
        answer({ schema: 2, jobs: [JOB, { ...JOB, id: "r8", origin: "browser" }] }),
    });
    await refreshJobs();
    expect(jobsOf(1).map((job) => job.id)).toEqual(["r7"]);
  });
});

describe("stoppableJobOf", () => {
  it("gives the running scan of a console and none for an agent, an ended scan or another project", async () => {
    serve({
      "jobs.list": () =>
        answer({
          schema: 2,
          jobs: [
            { ...JOB, id: "r1", origin: "mcp", cancelable: false },
            { ...JOB, id: "r2", status: "finished" },
            { ...JOB, id: "r3", project: 2 },
          ],
        }),
    });
    await refreshJobs();
    expect(stoppableJobOf(1)).toBeNull();
    serve({
      "jobs.list": () => answer({ schema: 2, jobs: [{ ...JOB, id: "r4", origin: "watch" }] }),
    });
    await refreshJobs();
    expect(stoppableJobOf(1)?.id).toBe("r4");
  });
});

describe("cancelJob", () => {
  it("asks the server to stop the job and survives a refusal", async () => {
    const asked = vi.fn(() => answer({ job: "r4" }));
    serve({ "jobs.cancel": asked });
    await cancelJob("r4");
    expect(asked).toHaveBeenCalledTimes(1);
    serve({
      "jobs.cancel": () => {
        throw new Error("refused");
      },
    });
    await expect(cancelJob("r4")).resolves.toBeUndefined();
  });
});
