import { createEffect, createSignal, onCleanup } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { linesToList } from "./settingEdit";
import { LIST_PREVIEW_COMMAND, PREVIEW_DELAY_MS } from "./consts";

/** What one entry of the draft matches, as `settings.list_preview` answers it. */
export interface EntryMatches {
  entry: string;
  valid: boolean;
  count: number;
  samples: string[];
}

/** The answer of `settings.list_preview`. */
export interface ListPreview {
  files: number;
  entries: EntryMatches[];
}

/** Why the preview cannot show matches. */
export const PREVIEW_STATE = {
  ready: "ready",
  noProject: "no-project",
  noScan: "no-scan",
  failed: "failed",
} as const;

/** The state of the preview and, once ready, its rows. */
export interface PreviewView {
  state: (typeof PREVIEW_STATE)[keyof typeof PREVIEW_STATE];
  entries: EntryMatches[];
}

/** Asks the server which files of the newest scan of `project` the entries match.
 *
 * @throws ApiError if the server refuses the question.
 */
export function loadListPreview(
  project: number,
  key: string,
  entries: string[],
): Promise<ListPreview> {
  return runCommand<ListPreview>(LIST_PREVIEW_COMMAND, { project, key, entries });
}

/** The preview of the draft in the field of a list: it asks again when the lines change and the
 * field has rested for a moment, and it stays empty without an active project. */
export function createListPreview(key: () => string, text: () => string) {
  const [view, setView] = createSignal<PreviewView>({
    state: activeProject() === null ? PREVIEW_STATE.noProject : PREVIEW_STATE.ready,
    entries: [],
  });
  createEffect(() => {
    const project = activeProject();
    const entries = linesToList(text());
    if (project === null) {
      return setView({ state: PREVIEW_STATE.noProject, entries: [] });
    }
    const timer = setTimeout(() => void ask(project, entries), PREVIEW_DELAY_MS);
    onCleanup(() => clearTimeout(timer));
  });
  // The newest question wins: an answer to an older draft that arrives late is dropped.
  let latest = 0;
  const ask = async (project: number, entries: string[]) => {
    latest += 1;
    const mine = latest;
    try {
      const answer = await loadListPreview(project, key(), entries);
      if (mine !== latest) {
        return;
      }
      setView({
        state: answer.files === 0 ? PREVIEW_STATE.noScan : PREVIEW_STATE.ready,
        entries: answer.entries,
      });
    } catch {
      if (mine === latest) {
        setView({ state: PREVIEW_STATE.failed, entries: [] });
      }
    }
  };
  return view;
}
