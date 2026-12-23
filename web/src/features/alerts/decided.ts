import { createSignal } from "solid-js";
import { readSetting, writeSetting } from "../../shared/settings/storage";
import { DECIDED_KEEP, MS_PER_SECOND, DECIDED_STORAGE_KEY, type Decision } from "./consts";

/** One decision of a person on an instruction that an agent proposed. Only the title is kept, as
 * the agent wrote it (shown as plain text), never the text of the proposal. */
export interface Decided {
  title: string;
  result: Decision;
  /** Seconds since 1970. */
  at: number;
}

type Store = Record<string, Decided[]>;

function read(): Store {
  try {
    const value: unknown = JSON.parse(readSetting(DECIDED_STORAGE_KEY) ?? "{}");
    return typeof value === "object" && value !== null ? (value as Store) : {};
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
    [key]: [{ title, result, at: now }, ...(store()[key] ?? [])].slice(0, DECIDED_KEEP),
  };
  setStore(next);
  writeSetting(DECIDED_STORAGE_KEY, JSON.stringify(next));
}

/** Forgets every note; for tests. */
export function resetDecided(): void {
  setStore({});
  writeSetting(DECIDED_STORAGE_KEY, null);
}
