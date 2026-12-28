import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { writeSetting } from "../../shared/settings/storage";
import {
  DECIDED_COMMAND,
  DECIDED_OLD_STORAGE_KEY,
  DECISION,
  MS_PER_SECOND,
  type Decision,
} from "./consts";
import { shownTitle } from "./title";

/** One decision of a person on an instruction that an agent proposed. Only the title is kept, as
 * the agent wrote it (shown as plain text), never the text of the proposal. */
export interface Decided {
  title: string;
  result: Decision;
  /** Seconds since 1970. */
  at: number;
}

interface DecidedAnswer {
  decisions: { title: string; result: string; at: number }[];
}

type Store = Record<string, Decided[]>;

const RESULTS: readonly string[] = Object.values(DECISION);

const [store, setStore] = createSignal<Store>({});

// Earlier versions kept the list in this browser; the server keeps it now, so the old copy goes.
writeSetting(DECIDED_OLD_STORAGE_KEY, null);

/** Whether an entry of the answer is a decision of this shape: the answer is data, so each entry
 * is checked. */
function isDecided(value: unknown): value is DecidedAnswer["decisions"][number] {
  const entry = value as Partial<DecidedAnswer["decisions"][number]> | null;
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

/** The decisions on instructions of a project, the newest first, as the server kept them: every
 * browser and the console see the same list. */
export function decidedInstructions(project: number | null): readonly Decided[] {
  return project === null ? [] : (store()[String(project)] ?? []);
}

/** Reads the decisions of a project from the server. A failed read keeps the last list. */
export async function loadDecided(project: number): Promise<void> {
  try {
    const answer = await runCommand<DecidedAnswer>(DECIDED_COMMAND, { project });
    const list = Array.isArray(answer?.decisions) ? answer.decisions : [];
    const entries = list.filter(isDecided).map((entry) => ({
      title: shownTitle(entry.title),
      result: entry.result as Decision,
      at: Math.floor(entry.at / MS_PER_SECOND),
    }));
    setStore({ ...store(), [String(project)]: entries });
  } catch {
    // The last list stays: the next read corrects it.
  }
}

/** Forgets every entry; for tests. */
export function resetDecided(): void {
  setStore({});
}
