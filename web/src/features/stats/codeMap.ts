import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import { COMMAND, MAP_ROOT } from "./consts";
import { enterFolder, filesIn, parentFolder } from "./treemap";
import type { Rest } from "./treemap";
import type { CodeMapAnswer, MapFile } from "./types";

const [answer, setAnswer] = createSignal<CodeMapAnswer | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [folder, setFolder] = createSignal(MAP_ROOT);
const [opened, setOpened] = createSignal<Rest | null>(null);

/** The code map that was loaded last, `null` until the first answer. */
export const codeMap = answer;
/** The path of the selected file. */
export const codeMapSelected = selected;
/** Selects a file of the map. */
export const selectMapFile = setSelected;

/** The folder the map shows: the root shows all folders, any other is a folder path. */
export const codeMapFolder = folder;

/** The bundle of small areas that the map shows on its own, `null` while it shows the folder. */
export const openedRest = opened;

/** Shows the areas of a bundle on their own. */
export const openMapRest = setOpened;

/** Closes the bundle and shows the folder again. */
export const closeMapRest = () => setOpened(null);

/** Puts a folder from the address into the map before it is loaded; the load drops a folder that
 * the project does not have. */
export const setMapFolder = setFolder;

/** Opens a folder of the map; a folder with nothing but one subfolder is passed. */
export function openMapFolder(path: string): void {
  setOpened(null);
  setFolder(enterFolder(answer()?.files ?? [], path));
}

/** Goes one folder up; at the root nothing happens. */
export function closeMapFolder(): void {
  setOpened(null);
  setFolder(parentFolder(answer()?.files ?? [], folder()));
}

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
  setOpened(null);
  if (filesIn(loaded.files, folder()).length === 0) {
    setFolder(MAP_ROOT);
  }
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
  setFolder(MAP_ROOT);
  setOpened(null);
}
