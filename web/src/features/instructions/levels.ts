import { createResource, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { failed, type Failure } from "../explorer/failure";
import type { GroupInfo } from "../projects/groupConsts";
import { projects } from "../projects/projects";
import { LEVEL_IDS_SEPARATOR } from "./consts";
import { readFiles } from "./store";
import type { FilesOut } from "./types";

/** One level of a main project: the main project itself or one of its sub projects. Everything
 * that is done for a level goes through the commands of that project, with its id from the
 * group the server named (ADR 0256): no path is built from the sub path. */
export interface Level {
  project: number;
  /** "Main project shop" or "Sub project payments". */
  label: string;
  /** The folder of a sub project below the main folder; `null` for the main project. */
  subPath: string | null;
}

/** What the files of a level are: its listing, or why it could not be read. */
export interface LevelFiles {
  level: Level;
  /** The listing; `null` if it could not be read. */
  files: FilesOut | null;
  /** Why it could not be read; `null` if it could. */
  failure: Failure | null;
}

/** The name of a project as the list of projects shows it. */
function nameOf(project: number): string {
  return projects().find((row) => row.id === project)?.name ?? String(project);
}

/** The levels of a group, the main project first. */
export function levelsOf(group: GroupInfo): Level[] {
  return [
    {
      project: group.main,
      label: t(I18N_KEYS.INSTR_LEVELS_MAIN, { name: nameOf(group.main) }),
      subPath: null,
    },
    ...group.subs.map((sub) => ({
      project: sub.project,
      label: t(I18N_KEYS.INSTR_LEVELS_SUB, { name: nameOf(sub.project) }),
      subPath: sub.path,
    })),
  ];
}

/** Reads the files of every level; a level that fails is kept with its failure. */
export function readLevels(levels: readonly Level[]): Promise<LevelFiles[]> {
  return Promise.all(
    levels.map(async (level): Promise<LevelFiles> => {
      try {
        return { level, files: await readFiles(level.project), failure: null };
      } catch (error) {
        return { level, files: null, failure: failed(error) };
      }
    }),
  );
}

/** Whether `path` (below the main folder) lies inside the folder of a sub project: the file then
 * belongs to that level and is listed there, not at the main project. */
export function insideSub(path: string, subs: readonly (string | null)[]): boolean {
  return subs.some((sub) => sub !== null && (path === sub || path.startsWith(`${sub}/`)));
}

/** The files of the levels of a group, read again by `refetch`. The read is keyed by the projects
 * alone: a refresh of the list of projects (a new name, a new state) does not read the files anew
 * and so does not take back what the person ticked. */
export function createLevelFiles(group: GroupInfo) {
  const key = () => [group.main, ...group.subs.map((sub) => sub.project)].join(LEVEL_IDS_SEPARATOR);
  return createResource(key, () => readLevels(untrack(() => levelsOf(group))));
}
