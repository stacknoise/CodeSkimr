import { createSignal } from "solid-js";
import { notifyDataChanged } from "../../shared/live/dataVersion";
import { applyAlertsEvent, parseAlertsEvent } from "../alerts/store";
import { noteLevel2Finished, noteLevel2Progress } from "../projects/level2run";
import {
  noteScanReport,
  projectsReadCount,
  refreshProjects,
  runningProjects,
} from "../projects/projects";
import {
  EVENT,
  EVENTS_PATH,
  LEVEL2_EVENT,
  RECONNECT_MS,
  RESYNC_MS,
  SCHEME_SEPARATOR,
  SETTLE_GRACE_MS,
  SOCKET_SCHEME,
  SOCKET_SCHEME_DEFAULT,
  STAGES,
  STATE,
} from "./consts";
import { applyJobProgress, parseJobEvent, refreshJobs } from "./jobs";
import { applyEvent } from "./run";
import type { Run, Stage, WireEvent } from "./types";

const [runs, setRuns] = createSignal<Run[]>([]);
const [clock, setClock] = createSignal(Date.now());

/** When the last event arrived, in milliseconds: the "now" of a running scan, so that its
 * numbers change when something happened and not on a timer. */
export const lastEventAt = clock;

/** The scans that the stream told of since this page was opened, oldest first. */
export const scanRuns = runs;

function isStage(value: unknown): value is Stage {
  return STAGES.some((stage) => stage === value);
}

/** The event in `text`, or `null` if it is not one this screen knows. Anything else on the stream
 * is ignored: a newer server may send more kinds. */
export function parseEvent(text: string): WireEvent | null {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return null;
  }
  const event = value as Partial<WireEvent> | null;
  if (typeof event?.project !== "number") {
    return null;
  }
  if (event.type === EVENT.progressed) {
    return isStage(event.stage) ? (event as WireEvent) : null;
  }
  const known: readonly string[] = [EVENT.created, EVENT.stopped, EVENT.changed];
  return typeof event.type === "string" && known.includes(event.type) ? (event as WireEvent) : null;
}

/** Level 2 events carry a project and counts or labels; anything else is not one. */
function applyLevel2Event(text: string): boolean {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return false;
  }
  const event = value as Record<string, unknown> | null;
  if (typeof event?.project !== "number") {
    return false;
  }
  if (event.type === LEVEL2_EVENT.progressed) {
    noteLevel2Progress(event.project, {
      language: String(event.language ?? ""),
      stage: String(event.stage ?? ""),
    });
    return true;
  }
  if (event.type === LEVEL2_EVENT.finished) {
    noteLevel2Finished(event.project, {
      checked: Number(event.checked ?? 0),
      skipped: Number(event.skipped ?? 0),
      failed: Number(event.failed ?? 0),
    });
    notifyDataChanged(event.project);
    void refreshProjects();
    return true;
  }
  return false;
}

/** A scan of another program started, ended or was lost: the list of projects and the jobs are
 * read again. Its progress comes as an ordinary `scan_progressed`. */
function applyJobEvent(text: string): boolean {
  if (parseJobEvent(text) === null) {
    return false;
  }
  void refreshProjects();
  void refreshJobs();
  return true;
}

function handle(text: string): void {
  if (applyLevel2Event(text) || applyJobEvent(text) || applyJobProgress(text)) {
    return;
  }
  const alerts = parseAlertsEvent(text);
  if (alerts !== null) {
    applyAlertsEvent(alerts.project, alerts.open);
    return;
  }
  const event = parseEvent(text);
  if (event === null) {
    return;
  }
  if (event.type === EVENT.progressed) {
    noteScanReport(event.project);
  }
  const now = Date.now();
  setRuns((previous) => applyEvent(previous, event, now));
  setClock(now);
  if (event.type === EVENT.created || event.type === EVENT.stopped) {
    if (event.type === EVENT.created && event.unchanged !== true) {
      notifyDataChanged(event.project);
    }
    void refreshProjects();
  }
}

/** Drops the runs that the list of projects no longer calls running: an event that got lost (the
 * stream was down for a moment) must not keep a scan on the screen that is long over. A run that
 * has just begun stays: the list may be older than it. */
export function settleRuns(running: ReadonlySet<number>, now: number): void {
  setRuns((previous) => {
    const open = (run: Run) =>
      run.state !== STATE.running ||
      running.has(run.project) ||
      now - run.startedAt < SETTLE_GRACE_MS;
    return previous.every(open) ? previous : previous.filter(open);
  });
}

/** Reads the list of projects and closes the runs it does not know as running. A list that could
 * not be read is as old as the last reading, so nothing is closed by it. */
async function resync(): Promise<void> {
  const reads = projectsReadCount();
  await refreshProjects();
  if (projectsReadCount() > reads) {
    settleRuns(runningProjects(), Date.now());
  }
}

function address(): string {
  const { protocol, host } = window.location;
  return `${SOCKET_SCHEME[protocol] ?? SOCKET_SCHEME_DEFAULT}${SCHEME_SEPARATOR}${host}${EVENTS_PATH}`;
}

/** Listens to the event stream until the returned function is called. A lost connection is
 * opened again after a pause: a timer that only runs while the stream is down. */
export function listenToScans(): () => void {
  let socket: WebSocket | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let stopped = false;
  let lost = false;
  const open = () => {
    socket = new WebSocket(address());
    socket.onopen = () => {
      if (lost) {
        void resync();
      }
    };
    socket.onmessage = (message: MessageEvent) => {
      if (typeof message.data === "string") {
        handle(message.data);
      }
    };
    socket.onclose = () => {
      socket = null;
      lost = true;
      if (!stopped) {
        timer = setTimeout(open, RECONNECT_MS);
      }
    };
  };
  open();
  const resyncing = setInterval(() => {
    if (runs().some((run) => run.state === STATE.running)) {
      void resync();
    }
  }, RESYNC_MS);
  return () => {
    stopped = true;
    clearInterval(resyncing);
    clearTimeout(timer);
    socket?.close();
  };
}

/** Forgets every run; for tests. */
export function resetRuns(): void {
  setRuns([]);
}
