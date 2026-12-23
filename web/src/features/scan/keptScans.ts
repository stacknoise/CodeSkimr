import { createEffect, createMemo, createResource, createSignal, untrack } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { projectsReadCount, refreshProjects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import {
  BYTES_PER_MB,
  COMMAND_RETENTION_GET,
  COMMAND_RETENTION_SET,
  COMMAND_RETENTION_SET_RECENT,
} from "./consts";
import type { RetentionAnswer } from "./types";

/** The number of kept snapshots that means "all of them until the user deletes them" (ADR 0272). */
export const UNLIMITED = 0;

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

/** How many scans the next scan would delete after `count` (`null`: the default). */
export function deletedBy(answer: RetentionAnswer, count: number | null): number {
  const keep = count ?? answer.default;
  return keep === UNLIMITED ? 0 : Math.max(0, answer.kept - keep);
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

/** The number of kept scans and of last scans of a project: what they are, the text in the fields
 * and the calls that save them. */
export function createRetention(row: () => ProjectRow) {
  // Read again when the newest scan changes or the list of projects was read: a scan alters the
  // number of scans the project holds.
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
  const [draft, setDraft] = createDraft(() => {
    const count = current()?.count;
    return count === UNLIMITED ? undefined : count;
  });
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
    draft,
    setDraft,
    failure,
    save: send(COMMAND_RETENTION_SET),
    recentDraft,
    setRecentDraft,
    saveRecent: send(COMMAND_RETENTION_SET_RECENT),
  };
}
