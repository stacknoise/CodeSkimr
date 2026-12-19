import { createSignal } from "solid-js";
import { activeProject } from "../../shared/project/active";
import { showTarget } from "../annotations/jump";
import { JOB_STATUS } from "../scan/consts";
import { jobList, type JobInfo } from "../scan/jobs";
import { REVIEW_JOB_KIND } from "./consts";

/** One entry of the message panel about an AI code review (ADR 0257, point 9). It is derived from
 * the job register and stored nowhere: it is gone with the program, like the result itself. */
export interface ReviewEntry {
  /** The id of the job; the key of the entry. */
  id: string;
  project: number;
  review: number;
  symbol: string;
  symbolKind: string;
  /** `running`, `finished`, `failed` or `cancelled`. */
  status: string;
  /** How many findings the review has; only once it is finished. */
  findings: number | null;
  code: string | null;
  startedMs: number;
  endedMs: number | null;
}

const [closed, setClosed] = createSignal<ReadonlySet<string>>(new Set());
const [shown, setShown] = createSignal<{ project: number; symbol: string } | null>(null);
type Opener = (project: number, review: number) => void;
let opener: Opener | null = null;

/** The states of a job that end a review and give it an entry. A lost job is a failed one. */
const ENDED: readonly string[] = [JOB_STATUS.finished, JOB_STATUS.failed, JOB_STATUS.cancelled];

/** The explorer tells which symbol shows its tab "KI Codereview" right now (`null` for none). A
 * review of that symbol that finishes while it is on screen gets no entry: the person sees it. */
export function setReviewTabSymbol(project: number, symbol: string | null): void {
  setShown(symbol === null ? null : { project, symbol });
}

/** The tab "KI Codereview" tells how it opens a result: it shows the tab of the symbol that is on
 * screen and loads the review with this id. Without it the entry only jumps to the symbol. */
export function setReviewOpener(open: Opener | null): void {
  opener = open;
}

function entryOf(job: JobInfo): ReviewEntry | null {
  if (job.kind !== REVIEW_JOB_KIND || job.review == null || !job.symbol) {
    return null;
  }
  const status = job.status === JOB_STATUS.lost ? JOB_STATUS.failed : job.status;
  if (status !== JOB_STATUS.running && !ENDED.includes(status)) {
    return null;
  }
  return {
    id: job.id,
    project: job.project,
    review: Number(job.review),
    symbol: job.symbol,
    symbolKind: job.symbol_kind ?? "",
    status,
    findings: job.findings ?? null,
    code: job.code,
    startedMs: job.started_ms,
    endedMs: job.ended_ms,
  };
}

/** Whether the person is looking at the result of this finished review already. */
function onScreen(entry: ReviewEntry): boolean {
  const now = shown();
  return (
    entry.status === JOB_STATUS.finished &&
    now !== null &&
    now.project === entry.project &&
    now.symbol === entry.symbol
  );
}

/** The entries of a project: what runs first, then what ended, the newest first. A closed entry
 * and a review that finished under the eyes of the person are not listed. */
export function reviewEntries(project: number | null): ReviewEntry[] {
  if (project === null) {
    return [];
  }
  const entries = jobList()
    .map(entryOf)
    .filter((entry): entry is ReviewEntry => entry !== null)
    .filter((entry) => entry.project === project && !closed().has(entry.id) && !onScreen(entry));
  const running = entries.filter((entry) => entry.status === JOB_STATUS.running);
  const ended = entries.filter((entry) => entry.status !== JOB_STATUS.running);
  ended.sort((left, right) => (right.endedMs ?? 0) - (left.endedMs ?? 0));
  return [...running, ...ended];
}

/** How many entries the bell adds to its number: what runs and what ended unseen. */
export function reviewEntryCount(): number {
  return reviewEntries(activeProject()).length;
}

/** Closes an entry: it is not listed again, and a new review is another job. */
export function closeEntry(id: string): void {
  setClosed((was) => new Set(was).add(id));
}

/** "View": shows the symbol of the review in the explorer, opens the tab with its result and closes
 * the entry. A symbol that the newest scan does not hold keeps the entry and says nothing more:
 * the explorer shows why it could not jump. */
export async function viewEntry(entry: ReviewEntry): Promise<boolean> {
  const found = await showTarget(entry.project, { kind: entry.symbolKind, name: entry.symbol });
  if (found) {
    opener?.(entry.project, entry.review);
    closeEntry(entry.id);
  }
  return found;
}

/** Forgets what was closed and what is on screen; for tests and a project that was left. */
export function resetReviewEntries(): void {
  setClosed(new Set<string>());
  setShown(null);
  opener = null;
}
