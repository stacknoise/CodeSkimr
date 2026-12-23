import { createSignal } from "solid-js";
import { readSetting, writeSetting } from "../../shared/settings/storage";
import { EMPTY_STORE } from "./consts";
import { shownTitle } from "./title";
import {
  DECISION,
  DECIDED_KEEP,
  MS_PER_SECOND,
  DECIDED_STORAGE_KEY,
  type Decision,
} from "./consts";

/** One decision of a person on an instruction that an agent proposed. Only the title is kept, as
 * the agent wrote it (shown as plain text), never the text of the proposal. */
export interface Decided {
  title: string;
  result: Decision;
  /** Seconds since 1970. */
  at: number;
}

type Store = Record<string, Decided[]>;

const RESULTS: readonly string[] = Object.values(DECISION);

/** Whether a value read from the browser is a decision of this shape; the storage may hold
 * anything, so each entry is checked. */
function isDecided(value: unknown): value is Decided {
  const entry = value as Partial<Decided> | null;
  return (
    typeof entry === "object" &&
    entry !== null &&
    typeof entry.title === "string" &&
    typeof entry.result === "string" &&
    RESULTS.includes(entry.result) &&
    typeof entry.at === "number" &&
    Number.isFinite(entry.at)
  );
}

/** The entries of a stored value that are decisions, as many as are kept for one project. */
function validEntries(list: unknown): Decided[] {
  return (Array.isArray(list) ? list : []).filter(isDecided).slice(0, DECIDED_KEEP);
}

function read(): Store {
  try {
    const value: unknown = JSON.parse(readSetting(DECIDED_STORAGE_KEY) ?? EMPTY_STORE);
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
      return {};
    }
    return Object.fromEntries(
      Object.entries(value).map(([project, list]) => [project, validEntries(list)]),
    );
  } catch {
    return {};
  }
}

const [store, setStore] = createSignal<Store>(read());

/** The decisions on instructions of a project, the newest first. They are kept in this browser:
 * the server does not record who rejected what. */
export function decidedInstructions(project: number | null): readonly Decided[] {
  return project === null ? [] : (store()[String(project)] ?? []);
}

/** Notes a decision. The newest are kept, `DECIDED_KEEP` for each project. */
export function recordDecision(project: number, title: string, result: Decision): void {
  const key = String(project);
  const now = Math.floor(Date.now() / MS_PER_SECOND);
  const next: Store = {
    ...store(),
    [key]: [{ title: shownTitle(title), result, at: now }, ...(store()[key] ?? [])].slice(
      0,
      DECIDED_KEEP,
    ),
  };
  setStore(next);
  writeSetting(DECIDED_STORAGE_KEY, JSON.stringify(next));
}

/** Forgets every note; for tests. */
export function resetDecided(): void {
  setStore({});
  writeSetting(DECIDED_STORAGE_KEY, null);
}
