import { createEffect, createMemo, createResource, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { failed } from "../explorer/failure";
import { projectsFailure, refreshProjects, rescanProject } from "../projects/projects";
import { busyReason } from "../projects/busy";
import { cancelScan } from "./cancel";
import {
  COMMAND_RELEASES_LIST,
  COMMAND_RELEASES_NAME,
  COMMAND_RELEASES_SUGGEST,
  COMMAND_SNAPSHOTS_LIST,
  RELEASE_MODE,
} from "./consts";
import type { ReleaseRequest } from "./releaseRequest";
import { adoptable, nameProblem, prefilled, snapshotToName } from "./releaseList";
import type {
  ReleaseListAnswer,
  ReleaseSuggestion,
  SnapshotEntry,
  SnapshotListAnswer,
} from "./types";

/** Why the dialog could not finish: a code of the server, or the scan that did not finish. */
export type FormFailure = { code: ErrorCode | null; scan: boolean };

/** The sentence for a failure of the dialog when it has no code: the scan that stopped, or a
 * general one. */
export function generalFailure(failure: FormFailure): MessageKey {
  return failure.scan ? I18N_KEYS.RELEASE_SCAN_FAILED : I18N_KEYS.RELEASE_CREATE_FAILED;
}

/** The snapshots and releases of the project, read when the dialog opens. */
function createLists(project: number) {
  const [snapshots] = createResource(() =>
    runCommand<SnapshotListAnswer>(COMMAND_SNAPSHOTS_LIST, { project }),
  );
  const [releases] = createResource(() =>
    runCommand<ReleaseListAnswer>(COMMAND_RELEASES_LIST, { project }),
  );
  const choices = createMemo<SnapshotEntry[]>(() =>
    adoptable(snapshots()?.snapshots ?? [], releases()?.releases ?? []),
  );
  return { snapshots, releases, choices };
}

/** The fields: the way to create, the chosen snapshot, name and note, and the name that Git
 * suggests for the snapshot the release will be made of. */
function createFields(
  project: number,
  request: ReleaseRequest,
  lists: ReturnType<typeof createLists>,
) {
  const [mode, setMode] = createSignal(request.mode);
  const [chosen, setChosen] = createSignal(request.snapshot);
  const [name, setName] = createSignal("");
  const [note, setNote] = createSignal("");
  const [touched, setTouched] = createSignal(false);
  const [suggestion, setSuggestion] = createSignal<string | null>(null);
  const snapshot = createMemo<number | undefined>(() =>
    mode() === RELEASE_MODE.adopt
      ? (chosen() ?? lists.choices()[0]?.snapshot)
      : lists.snapshots()?.snapshots[0]?.snapshot,
  );
  createEffect(() => {
    const id = snapshot();
    if (id === undefined) return;
    void runCommand<ReleaseSuggestion>(COMMAND_RELEASES_SUGGEST, { project, snapshot: id })
      .then((answer) => setSuggestion(answer.name))
      .catch(() => setSuggestion(null));
  });
  createEffect(() => setName((typed) => prefilled(touched(), typed, suggestion())));
  const type = (value: string) => {
    setTouched(true);
    setName(value);
  };
  return { mode, setMode, chosen, setChosen, name, type, note, setNote, suggestion, snapshot };
}

/** Starts a full scan and returns the snapshot it left as the newest, or `undefined` if the scan
 * did not finish. */
async function scanFully(project: number): Promise<number | undefined> {
  const listed = await runCommand<SnapshotListAnswer>(COMMAND_SNAPSHOTS_LIST, { project });
  const before = listed.snapshots[0]?.snapshot;
  await rescanProject(project, true, true);
  const after = await runCommand<SnapshotListAnswer>(COMMAND_SNAPSHOTS_LIST, { project });
  return snapshotToName(before, after.snapshots[0]?.snapshot, projectsFailure() !== null);
}

type Fields = ReturnType<typeof createFields>;
type Lists = ReturnType<typeof createLists>;

/** The snapshot the release is made of: the chosen one, or the newest after a full scan. A scan
 * that has run is not run again when naming failed and the user tries again. */
function createTarget(project: number, fields: Fields, lists: Lists) {
  const [scanned, setScanned] = createSignal<number | undefined>(undefined);
  const target = async (): Promise<number | undefined> => {
    if (fields.mode() === RELEASE_MODE.adopt) return fields.snapshot();
    const found = scanned() ?? (await scanFully(project));
    setScanned(found);
    return found;
  };
  return { target, scanned };
}

/** The check of the name, then the scan (if wanted) and the naming; the failure of any is shown. */
function createSubmission(project: number, fields: Fields, lists: Lists, onDone: () => void) {
  const [busy, setBusy] = createSignal(false);
  const [failure, setFailure] = createSignal<FormFailure | null>(null);
  const { target, scanned } = createTarget(project, fields, lists);
  const submit = async () => {
    const taken = (lists.releases()?.releases ?? []).map((release) => release.name);
    const problem = nameProblem(fields.name(), fields.note(), taken);
    setFailure(problem === null ? null : { code: problem, scan: false });
    if (problem !== null) return;
    setBusy(true);
    try {
      const snapshot = await target();
      if (snapshot === undefined) {
        setFailure({ code: null, scan: true });
        return;
      }
      await nameIt(project, snapshot, fields.name(), fields.note());
      onDone();
    } catch (error) {
      setFailure({ code: failed(error).code, scan: false });
    } finally {
      setBusy(false);
    }
  };
  const scanning = () => busy() && fields.mode() === RELEASE_MODE.scan && scanned() === undefined;
  return { busy, scanning, failure, submit };
}

/** The state and the actions of the dialog "Create release scan" (mock 146 b): the fields, the
 * check of the name, the full scan with the wait for it, and the naming. */
export function createReleaseForm(project: number, request: ReleaseRequest, onDone: () => void) {
  const lists = createLists(project);
  const fields = createFields(project, request, lists);
  const submission = createSubmission(project, fields, lists, onDone);
  const offReason = () =>
    fields.mode() === RELEASE_MODE.scan && !submission.busy() ? busyReason(project) : undefined;
  return {
    ...fields,
    ...submission,
    choices: lists.choices,
    offReason,
    cancelScan: () => void cancelScan(project),
  };
}

/** Gives the snapshot its name and note and tells the lists to read again. */
async function nameIt(project: number, snapshot: number, name: string, note: string) {
  const text = note.trim();
  await runCommand(COMMAND_RELEASES_NAME, {
    project,
    snapshot,
    name: name.trim(),
    ...(text === "" ? {} : { note: text }),
  });
  await refreshProjects();
}
