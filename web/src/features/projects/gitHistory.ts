import { createEffect, createSignal, on, untrack } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { jobList } from "../scan/jobs";
import { GIT_COMMAND, GIT_DEPTH_ALL, GIT_IMPORT_JOB, type GitDisplay } from "./consts";

/** What `git_history.get` answers: the settings and the numbers of the stored rows. It holds no
 * name and no author. */
export interface GitHistory {
  enabled: boolean;
  depth_months: number | null;
  display: GitDisplay;
  names_in_exports: boolean;
  commits: number;
  authors: number;
  /** The own ticket patterns, one expression each; none means the built-in rule. */
  ticket_patterns: string[];
  /** The template of the link of a ticket with `{id}`; empty means no link. */
  ticket_link: string;
}

/** The settings a change sends; `git_history.set` takes all of them each time. */
export type GitSettingsChange = Partial<
  Pick<
    GitHistory,
    "enabled" | "depth_months" | "display" | "names_in_exports" | "ticket_patterns" | "ticket_link"
  >
>;

/** The id of a depth in the dropdown: the months, or "all". */
export function depthId(months: number | null): string {
  return months === null ? GIT_DEPTH_ALL : String(months);
}

/** The months of the id of a depth, `null` for "all". */
export function depthMonths(id: string): number | null {
  return id === GIT_DEPTH_ALL ? null : Number(id);
}

/** The settings of the state: what `git_history.set` takes, without the numbers. */
function settingsOf(now: GitHistory | null): GitSettingsChange {
  if (now === null) {
    return {};
  }
  return {
    enabled: now.enabled,
    depth_months: now.depth_months,
    display: now.display,
    names_in_exports: now.names_in_exports,
  };
}

/** Runs a call of the tab: `busy` while it runs and the failure it ends with, if any. */
function createAttempt() {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const [busy, setBusy] = createSignal(false);
  const attempt = async (call: () => Promise<void>) => {
    setBusy(true);
    setFailure(null);
    try {
      await call();
    } catch (error) {
      setFailure(failed(error));
    } finally {
      setBusy(false);
    }
  };
  return { failure, busy, attempt };
}

/** The settings and the numbers of the stored rows of a project. */
function read(project: number): Promise<GitHistory> {
  return runCommand<GitHistory>(GIT_COMMAND.get, { project });
}

/** Reads the state of the project that is shown and sets it; the answer of a project that was left
 * meanwhile is not shown for the new one. */
async function showAnswer(project: () => number, set: (data: GitHistory) => void): Promise<void> {
  const asked = project();
  const answer = await read(asked);
  if (project() === asked) {
    set(answer);
  }
}

/** Starts the reading of the history; `false` if one runs already or it could not start. */
async function startReading(project: number): Promise<boolean> {
  const answer = await runCommand<{ started: boolean }>(GIT_COMMAND.import, { project });
  return answer.started;
}

/** What the register says about the readings of the Git history of `project`, as one text that
 * changes when a reading starts, ends or fails (a short one may be over before it is seen). */
function readings(project: number): string {
  return jobList()
    .filter((job) => job.kind === GIT_IMPORT_JOB && job.project === project)
    .map((job) => `${job.id}${job.status}`)
    .join("");
}

/** The numbers change when a reading starts or ends, so `load` runs again then. */
function reloadWhenReadingChanges(project: () => number, load: () => Promise<void>): void {
  createEffect(
    on(
      () => readings(project()),
      () => untrack(() => void load()),
      { defer: true },
    ),
  );
}

/** The state of the Git history of a project and the calls that change it. */
export function createGitHistory(project: () => number) {
  const [data, setData] = createSignal<GitHistory | null>(null);
  const [started, setStarted] = createSignal<boolean | null>(null);
  const { failure, busy, attempt } = createAttempt();
  const reload = () => showAnswer(project, setData);
  const load = () => attempt(reload);
  const save = (change: GitSettingsChange, confirmNames = false) =>
    attempt(async () => {
      const now = data();
      if (now !== null) {
        await runCommand(GIT_COMMAND.set, {
          project: project(),
          ...settingsOf(now),
          ...change,
          confirm_names: confirmNames,
        });
        await reload();
      }
    });
  const clear = () =>
    attempt(async () => {
      await runCommand(GIT_COMMAND.clear, { project: project() });
      await reload();
    });
  const update = () =>
    attempt(async () => {
      setStarted(await startReading(project()));
    });

  // Another project starts again; the answer of an earlier one is not shown for it.
  createEffect(() => {
    project();
    setData(null);
    setStarted(null);
    untrack(() => void load());
  });
  reloadWhenReadingChanges(project, load);
  return { data, failure, busy, started, save, clear, update };
}
