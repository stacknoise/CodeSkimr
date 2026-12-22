import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { listenToScans, parseEvent, resetRuns, scanRuns, settleRuns } from "./events";
import { dataVersion, resetDataVersions } from "../../shared/live/dataVersion";
import { MERGE_MS } from "../../shared/live/consts";

class FakeSocket {
  static all: FakeSocket[] = [];
  onmessage: ((message: { data: unknown }) => void) | null = null;
  onopen: (() => void) | null = null;
  onclose: (() => void) | null = null;
  closed = false;
  constructor(readonly url: string) {
    FakeSocket.all.push(this);
  }
  close() {
    this.closed = true;
  }
}

beforeEach(() => {
  FakeSocket.all = [];
  vi.stubGlobal("WebSocket", FakeSocket);
  vi.stubGlobal(
    "fetch",
    vi.fn(() => Promise.resolve(new Response("[]"))),
  );
  vi.useFakeTimers();
  resetRuns();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("parseEvent", () => {
  it("accepts the events of the server and ignores everything else", () => {
    expect(
      parseEvent('{"type":"scan_progressed","project":1,"stage":"analyze","done":1,"total":2}'),
    ).not.toBeNull();
    expect(parseEvent('{"type":"snapshot_created","project":1,"snapshot":2}')).not.toBeNull();
    expect(
      parseEvent('{"type":"scan_progressed","project":1,"stage":"warp","done":1,"total":2}'),
    ).toBeNull();
    expect(parseEvent('{"type":"something_new","project":1}')).toBeNull();
    expect(parseEvent('{"type":"scan_stopped"}')).toBeNull();
    expect(parseEvent("not json")).toBeNull();
    expect(parseEvent("null")).toBeNull();
  });
});

describe("listenToScans", () => {
  it("opens the stream of this page and turns messages into runs", () => {
    const stop = listenToScans();
    const [socket] = FakeSocket.all;
    expect(socket?.url).toBe("ws://localhost:3000/api/v1/events");
    socket?.onmessage?.({
      data: '{"type":"scan_progressed","project":1,"stage":"analyze","done":3,"total":9}',
    });
    expect(scanRuns()[0]?.stages.analyze?.done).toBe(3);
    stop();
  });

  it("opens the stream again after it was lost, and not after the listener ended", () => {
    const stop = listenToScans();
    FakeSocket.all[0]?.onclose?.();
    vi.advanceTimersByTime(2000);
    expect(FakeSocket.all).toHaveLength(2);
    stop();
    FakeSocket.all[1]?.onclose?.();
    vi.advanceTimersByTime(10_000);
    expect(FakeSocket.all).toHaveLength(2);
    expect(FakeSocket.all[1]?.closed).toBe(true);
  });
});

describe("the event of the job register", () => {
  it("asks for the project list and the jobs again", () => {
    const calls: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn((path: string) => {
        calls.push(String(path));
        return Promise.resolve(new Response("[]"));
      }),
    );
    const stop = listenToScans();
    FakeSocket.all[0]?.onmessage?.({
      data: '{"type":"job_changed","job":3,"kind":"scan","project":1,"origin":"terminal","status":"running"}',
    });
    expect(calls.some((path) => path.endsWith("projects.list"))).toBe(true);
    expect(calls.some((path) => path.endsWith("jobs.list"))).toBe(true);
    stop();
  });
});

describe("the events of a level 2 run", () => {
  it("shows what the run does and clears it when it ended", async () => {
    const { level2DoneOf, level2RunOf, resetLevel2Runs } = await import("../projects/level2run");
    resetLevel2Runs();
    const stop = listenToScans();
    const [socket] = FakeSocket.all;
    socket?.onmessage?.({
      data: '{"type":"level2_progressed","project":3,"language":"csharp","stage":"level2_running"}',
    });
    expect(level2RunOf(3)).toEqual({ language: "csharp", stage: "level2_running" });
    socket?.onmessage?.({
      data: '{"type":"level2_finished","project":3,"snapshot":8,"checked":1,"skipped":2,"failed":0}',
    });
    expect(level2RunOf(3)).toBeNull();
    expect(level2DoneOf(3)).toEqual({ checked: 1, skipped: 2, failed: 0 });
    stop();
  });
});

describe("settleRuns", () => {
  const begin = (project: number) => {
    const socket = FakeSocket.all[FakeSocket.all.length - 1];
    socket?.onmessage?.({
      data: `{"type":"scan_progressed","project":${project},"stage":"persist","done":1,"total":1}`,
    });
  };

  it("closes a run that the list of projects no longer calls running, and only that", () => {
    const stop = listenToScans();
    begin(1);
    begin(2);
    const startedAt = scanRuns()[0]?.startedAt ?? 0;
    // Project 2 still runs; project 1 lost its end event.
    settleRuns(new Set([2]), startedAt + 60_000);
    expect(scanRuns().map((run) => run.project)).toEqual([2]);
    stop();
  });

  it("keeps a run that has just begun, whatever the list says", () => {
    const stop = listenToScans();
    begin(1);
    const startedAt = scanRuns()[0]?.startedAt ?? 0;
    settleRuns(new Set(), startedAt + 1000);
    expect(scanRuns()).toHaveLength(1);
    stop();
  });

  it("keeps the runs that ended", () => {
    const stop = listenToScans();
    begin(1);
    FakeSocket.all[0]?.onmessage?.({
      data: '{"type":"snapshot_created","project":1,"snapshot":2}',
    });
    settleRuns(new Set(), Date.now() + 60_000);
    expect(scanRuns()[0]?.state).toBe("done");
    stop();
  });

  it("asks the list again every few seconds while a scan runs", async () => {
    const stop = listenToScans();
    begin(1);
    await vi.advanceTimersByTimeAsync(30_000);
    // The list says nothing runs (the stub answers an empty list): the run is closed.
    expect(scanRuns()).toHaveLength(0);
    stop();
  });

  it("closes nothing when the list could not be read", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.reject(new Error("offline"))),
    );
    const stop = listenToScans();
    begin(1);
    await vi.advanceTimersByTimeAsync(30_000);
    expect(scanRuns()).toHaveLength(1);
    stop();
  });
});

describe("the signal of new data (ADR 0275)", () => {
  function send(text: string): void {
    const stop = listenToScans();
    FakeSocket.all[0]?.onmessage?.({ data: text });
    stop();
  }

  it("is given by a snapshot that changed something, and merged", () => {
    resetDataVersions();
    send('{"type":"snapshot_created","project":4,"snapshot":9,"unchanged":false}');
    vi.advanceTimersByTime(MERGE_MS);
    expect(dataVersion(4)).toBe(1);
  });

  it("is not given by a scan that found nothing changed", () => {
    resetDataVersions();
    send('{"type":"snapshot_created","project":4,"snapshot":9,"unchanged":true}');
    vi.advanceTimersByTime(MERGE_MS);
    expect(dataVersion(4)).toBe(0);
  });

  it("is given when level 2 finished", () => {
    resetDataVersions();
    send('{"type":"level2_finished","project":4,"checked":1,"skipped":0,"failed":0}');
    vi.advanceTimersByTime(MERGE_MS);
    expect(dataVersion(4)).toBe(1);
  });
});
