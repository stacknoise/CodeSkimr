import { createEffect, createMemo, createResource, createSignal, untrack } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { projectsReadCount, refreshProjects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { BYTES_PER_MB, COMMAND_RETENTION_GET, COMMAND_RETENTION_SET_RECENT } from "./consts";
import type { RetentionAnswer } from "./types";

/** The size of the file of the project in bytes if it is above the warning limit, else `null`. */
export function overLimit(row: ProjectRow, answer: RetentionAnswer): number | null {
  const bytes = row.database?.size_bytes ?? 0;
  return bytes > answer.warn_size_mb * BYTES_PER_MB ? bytes : null;
}

/** The number in the field as a whole number from 1 to `max`, or `undefined`. */
export function validCount(draft: string, max: number): number | undefined {
  const count = Number(draft);
  return draft.trim() !== "" && Number.isInteger(count) && count >= 1 && count <= max
    ? count
    : undefined;
}

/** The text of a field that follows `shown` (the saved number) as long as the user has not typed
 * another one: a new answer (the scan started, the list was read) must not wipe a number that was
 * typed and not saved yet. */
function createDraft(shown: () => number | undefined) {
  const [draft, setDraft] = createSignal("");
  let last: string | undefined;
  createEffect(() => {
    const now = shown();
    if (now === undefined) return;
    const next = String(now);
    if (last === undefined || untrack(draft) === last) setDraft(next);
    last = next;
  });
  return [draft, setDraft] as const;
}

/** The number of last scans of a project: what it is, the text in the field and the call that
 * saves it. No number limits the snapshots (ADR 0272). */
export function createRetention(row: () => ProjectRow) {
  // Read again when the newest scan changes or the list of projects was read.
  const source = createMemo(() => ({
    project: row().id,
    created: row().scan?.created ?? null,
    running: row().running,
    reads: projectsReadCount(),
  }));
  const [answer, { mutate }] = createResource(source, (input) =>
    runCommand<RetentionAnswer>(COMMAND_RETENTION_GET, { project: input.project }),
  );
  // `latest` throws while the read failed, so a failed read counts as no answer.
  const current = () => (answer.error ? undefined : answer.latest);
  const [recentDraft, setRecentDraft] = createDraft(() => current()?.recent);
  const [failure, setFailure] = createSignal<Failure | undefined>(undefined);
  const send = (command: string) => async (count: number | null) => {
    setFailure(undefined);
    try {
      mutate(await runCommand<RetentionAnswer>(command, { project: row().id, count }));
      void refreshProjects();
    } catch (error) {
      setFailure(failed(error));
    }
  };
  return {
    answer,
    failure,
    recentDraft,
    setRecentDraft,
    saveRecent: send(COMMAND_RETENTION_SET_RECENT),
  };
}
