import { createEffect, createMemo, createResource, createSignal, untrack } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { projectsReadCount, refreshProjects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { COMMAND_RETENTION_GET, COMMAND_RETENTION_SET } from "./consts";
import type { RetentionAnswer } from "./types";

/** The number in the field as a whole number from 1 to `max`, or `undefined`. */
export function validCount(draft: string, max: number): number | undefined {
  const count = Number(draft);
  return draft.trim() !== "" && Number.isInteger(count) && count >= 1 && count <= max
    ? count
    : undefined;
}

/** How many scans the next scan would delete after `count` (`null`: the default). */
export function deletedBy(answer: RetentionAnswer, count: number | null): number {
  return Math.max(0, answer.kept - (count ?? answer.default));
}

/** The number of kept scans of a project: what it is, the text in the field, the question that
 * asks before a number deletes scans, and the calls that save. */
export function createRetention(row: () => ProjectRow) {
  const project = () => row().id;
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
  const [draft, setDraft] = createSignal("");
  const [asking, setAsking] = createSignal<number | null | undefined>(undefined);
  const [failure, setFailure] = createSignal<Failure | undefined>(undefined);
  // A new answer (the scan started, the list was read) must not wipe a number the user typed and
  // has not saved yet: the field follows the answer only while it still shows the old number.
  let shown: string | undefined;
  createEffect(() => {
    const now = current();
    if (now === undefined) return;
    const next = String(now.count);
    if (shown === undefined || untrack(draft) === shown) setDraft(next);
    shown = next;
  });
  const save = async (count: number | null) => {
    setAsking(undefined);
    setFailure(undefined);
    try {
      mutate(
        await runCommand<RetentionAnswer>(COMMAND_RETENTION_SET, { project: project(), count }),
      );
      void refreshProjects();
    } catch (error) {
      setFailure(failed(error));
    }
  };
  /** Saves `count`, or asks first when it deletes scans. */
  const request = (count: number | null) => {
    const now = current();
    if (now !== undefined && deletedBy(now, count) > 0) setAsking(count);
    else void save(count);
  };
  return { answer, draft, setDraft, asking, setAsking, failure, request, save };
}
