import { createSignal } from "solid-js";
import { MERGE_MS } from "./consts";

const [versions, setVersions] = createSignal<ReadonlyMap<number, number>>(new Map());
const waiting = new Map<number, ReturnType<typeof setTimeout>>();

/** Tells that the data of `project` changed: a scan of this program, over MCP or from the console
 * ended, or stage 2 finished (ADR 0275). Reports within `MERGE_MS` count once. */
export function notifyDataChanged(project: number): void {
  if (waiting.has(project)) {
    return;
  }
  waiting.set(
    project,
    setTimeout(() => {
      waiting.delete(project);
      setVersions((previous) => new Map(previous).set(project, (previous.get(project) ?? 0) + 1));
    }, MERGE_MS),
  );
}

/** How often the data of `project` changed since this page was opened. A screen reads it inside an
 * effect and reads its data again when the number grows; it never reads it for display. */
export function dataVersion(project: number): number {
  return versions().get(project) ?? 0;
}

/** Forgets every version and cancels the reports that wait; for tests. */
export function resetDataVersions(): void {
  waiting.forEach((timer) => clearTimeout(timer));
  waiting.clear();
  setVersions(new Map());
}
