import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import {
  ABORT_EVENT,
  BROWSE_REQUEST_PREFIX,
  GROUP_COMMAND,
  GROUP_TARGET,
  LISTEN_ONCE,
  type Browsed,
  type CreatedGroup,
  type GroupInfo,
  type SubChoice,
} from "./groupConsts";
import { failed, refreshProjects, rescanProject, type Failure } from "./projects";

const [groupList, setGroupList] = createSignal<readonly GroupInfo[]>([]);

/** The main projects with their sub projects, as the server last said. */
export const groups = groupList;

/** Reads the main projects again; a failure keeps the old list, the list of projects shows it. */
export async function refreshGroups(): Promise<void> {
  try {
    const found = await runCommand<GroupInfo[]>(GROUP_COMMAND.groups);
    setGroupList(Array.isArray(found) ? found.filter((group) => Array.isArray(group.subs)) : []);
  } catch {
    // The projects stay as they are, without the nesting.
  }
}

/** The main project of a sub project, or `null` for a project that is none. */
export function mainOf(project: number): number | null {
  return (
    groupList().find((group) => group.subs.some((sub) => sub.project === project))?.main ?? null
  );
}

/** The group of a main project, or `null` for a project that has no sub projects. */
export function groupOf(main: number): GroupInfo | null {
  return groupList().find((group) => group.main === main) ?? null;
}

/** What the dialog asks of the server to browse a source. */
export interface BrowseSourceInput {
  source: string;
  branch: string;
  credential: string;
  /** The main project that is extended: the server then uses its own source and login. */
  project?: number;
  /** The sub paths of the sub projects that exist already (a main project that is extended). */
  taken: string[];
}

let browseCount = 0;

/** A name for one browse that is not used by another one of this page. */
function nextBrowseRequest(): string {
  browseCount += 1;
  return `${BROWSE_REQUEST_PREFIX}${Date.now()}-${browseCount}`;
}

/** Tells the server to stop the browse `request`; it does not matter if it was over already. */
function stopBrowse(request: string): void {
  void runCommand(GROUP_COMMAND.browseCancel, { request }).catch(() => undefined);
}

/** Looks into a folder or a repository for the tree of the dialog. When `signal` is aborted (the
 * dialog was closed) the walk of the server stops as well.
 *
 * @throws ApiError if the source cannot be browsed. */
export function browseSource(input: BrowseSourceInput, signal?: AbortSignal): Promise<Browsed> {
  const request = nextBrowseRequest();
  const stop = () => stopBrowse(request);
  signal?.addEventListener(ABORT_EVENT, stop, LISTEN_ONCE);
  return runCommand<Browsed>(
    GROUP_COMMAND.browse,
    {
      request,
      source: input.source,
      ...(input.project === undefined ? {} : { project: input.project }),
      ...(input.branch === "" ? {} : { branch: input.branch }),
      ...(input.credential === "" ? {} : { credential: input.credential }),
      taken: input.taken,
    },
    signal,
  ).finally(() => signal?.removeEventListener(ABORT_EVENT, stop));
}

/** What creates the projects: a new main project from a source, or sub projects of one that
 * exists. */
export type GroupTarget =
  | {
      kind: typeof GROUP_TARGET.new;
      source: string;
      branch: string;
      credential: string;
      name: string;
    }
  | { kind: typeof GROUP_TARGET.existing; main: number };

/** The target "a new main project" for the source that the form holds. */
export function newGroup(
  values: { source: string; branch: string; credential: string },
  name: string,
): GroupTarget {
  return { kind: GROUP_TARGET.new, ...values, name };
}

/** Creates the sub projects (and the main project) and queues a scan for each new sub project.
 * Returns `null` on success, else the failure. */
export async function createSubProjects(
  target: GroupTarget,
  subs: SubChoice[],
): Promise<Failure | null> {
  try {
    const created =
      target.kind === GROUP_TARGET.new
        ? await runCommand<CreatedGroup>(GROUP_COMMAND.addGroup, {
            source: target.source,
            ...(target.branch === "" ? {} : { branch: target.branch }),
            ...(target.credential === "" ? {} : { credential: target.credential }),
            name: target.name,
            subs,
          })
        : await runCommand<CreatedGroup>(GROUP_COMMAND.addSubs, { main: target.main, subs });
    await Promise.all([refreshProjects(), refreshGroups()]);
    for (const sub of created.subs) {
      // The server queues the scans one behind the other.
      void rescanProject(sub.project);
    }
    return null;
  } catch (error) {
    return failed(error);
  }
}
