import { createSignal } from "solid-js";
import { readKind, readNotePage } from "./api";
import { BOARD, KIND, STATUS, type BoardState } from "./consts";
import { targetKey } from "./join";
import type { Annotation, Target } from "./types";

/** The filters above the columns (mock 16). */
export interface Filters {
  mine: boolean;
  critical: boolean;
  due: boolean;
}

/** All filters off. */
export const NO_FILTERS: Filters = { mine: false, critical: false, due: false };

const [tasks, setTasks] = createSignal<Annotation[]>([]);
const [notes, setNotes] = createSignal<Annotation[]>([]);
const [criticalList, setCriticalList] = createSignal<Annotation[]>([]);
const [marked, setMarked] = createSignal<ReadonlySet<string>>(new Set());
const [state, setState] = createSignal<BoardState>(BOARD.loading);
const [noteTotal, setNoteTotal] = createSignal(0);
const [noteNext, setNoteNext] = createSignal<number | null>(null);
const [moreFailed, setMoreFailed] = createSignal(false);

/** Counts the reads, so that the answer of an earlier one is dropped. */
let generation = 0;

/** The tasks and the notes of the project, and what the board is doing. */
export const boardTasks = tasks;
export const boardNoteList = notes;
export const boardState = state;
/** The critical marks of the project, one for each marked symbol. */
export const boardCriticalList = criticalList;
/** How many notes the project has, of which the board holds the first ones (#522). */
export const boardNoteTotal = noteTotal;
/** Whether more notes can be read: the offset of the next page, `null` if all are held. */
export const boardNotesNext = noteNext;
/** Whether the last read of more notes failed. */
export const boardNotesFailed = moreFailed;

function keyOfTarget(target: Target): string {
  return targetKey(target.kind, target.name, target.parameters);
}

/** Reads what the board shows: the tasks and the critical symbols page by page, and the first page
 * of the notes with their number; more notes follow on request (`loadMoreNotes`, #522). Never one
 * call for each task. */
export async function loadBoard(project: number): Promise<void> {
  generation += 1;
  const mine = generation;
  try {
    const [taskList, firstNotes, marks] = await Promise.all([
      readKind(project, KIND.task),
      readNotePage(project, 0),
      readKind(project, KIND.critical),
    ]);
    if (mine === generation) {
      setTasks(taskList);
      setNotes(firstNotes.items);
      setNoteTotal(firstNotes.total);
      setNoteNext(firstNotes.next_offset);
      setMoreFailed(false);
      setCriticalList(marks);
      setMarked(new Set<string>(marks.map((mark) => keyOfTarget(mark.target))));
      setState(BOARD.ready);
    }
  } catch {
    if (mine === generation) {
      setState(BOARD.failed);
    }
  }
}

/** Reads the next page of the notes and adds it to the held ones. A failed read is reported by
 * `boardNotesFailed` and leaves what is held as it is. */
export async function loadMoreNotes(project: number): Promise<void> {
  const offset = noteNext();
  if (offset === null) {
    return;
  }
  const mine = generation;
  try {
    const page = await readNotePage(project, offset);
    if (mine === generation) {
      setNotes((held) => [...held, ...page.items]);
      setNoteTotal(page.total);
      setNoteNext(page.next_offset);
      setMoreFailed(false);
    }
  } catch {
    if (mine === generation) {
      setMoreFailed(true);
    }
  }
}

/** Whether the symbol of a task is marked as critical. */
export function isMarked(target: Target): boolean {
  return marked().has(keyOfTarget(target));
}

/** The tasks that pass the filters. "Mine" are the tasks assigned to `me`, the name the server gave
 * as author of the annotations made here; "Due" are the tasks that are not done and have a date. */
export function filterTasks(
  all: readonly Annotation[],
  filters: Filters,
  mark: (target: Target) => boolean,
  me: string | null,
): Annotation[] {
  return all.filter(
    (task) =>
      (!filters.mine || (me !== null && task.assignee === me)) &&
      (!filters.critical || mark(task.target)) &&
      (!filters.due || (task.due != null && task.status !== STATUS.done)),
  );
}

/** The tasks of a column: the ones with the nearest due date first, then the others by the time
 * they were made. */
export function column(tasksOf: readonly Annotation[], status: string): Annotation[] {
  return tasksOf
    .filter((task) => (task.status ?? STATUS.open) === status)
    .sort((a, b) => (a.due ?? Infinity) - (b.due ?? Infinity) || a.created - b.created);
}

/** The number of tasks that are not done. */
export function openTasks(all: readonly Annotation[]): number {
  return all.filter((task) => task.status !== STATUS.done).length;
}

/** Forgets what is held; for tests. */
export function resetBoard(): void {
  generation += 1;
  setTasks([]);
  setNotes([]);
  setNoteTotal(0);
  setNoteNext(null);
  setMoreFailed(false);
  setCriticalList([]);
  setMarked(new Set<string>());
  setState(BOARD.loading);
}
