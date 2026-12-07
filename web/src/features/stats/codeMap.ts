import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import { COMMAND } from "./consts";
import type { CodeMapAnswer, MapFile } from "./types";

const [answer, setAnswer] = createSignal<CodeMapAnswer | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);

/** The code map that was loaded last, `null` until the first answer. */
export const codeMap = answer;
/** The path of the selected file. */
export const codeMapSelected = selected;
/** Selects a file of the map. */
export const selectMapFile = setSelected;

/** The file that is selected, if the map still holds it. */
export function currentMapFile(): MapFile | null {
  return answer()?.files.find((file) => file.path === selected()) ?? null;
}

/** Loads the code map of a project. The caller says whether the load is still the newest. */
export async function fetchCodeMap(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
): Promise<void> {
  const loaded = await runCommand<CodeMapAnswer>(COMMAND.codeMap, { project }, signal);
  if (!current()) {
    return;
  }
  setAnswer(loaded);
  if (!loaded.files.some((file) => file.path === selected())) {
    setSelected(loaded.files[0]?.path ?? null);
  }
}

/** Shows a file in the explorer: its first type. */
export function openMapFile(file: MapFile): void {
  if (file.first_type === null) {
    return;
  }
  requestFocus({ type: file.first_type, member: null, kind: null });
  navigate(EXPLORER_ROUTE.path);
}

/** Forgets the map; for tests and when the project changes. */
export function resetCodeMap(): void {
  setAnswer(null);
  setSelected(null);
}
