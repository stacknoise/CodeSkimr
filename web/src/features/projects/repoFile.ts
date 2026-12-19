import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { ADOPT_PHASE, COMMAND_ADOPT_REPO_FILE } from "./consts";
import { rescanProject } from "./projects";

/** Where taking over the project file of the repository stands. */
export type AdoptState = (typeof ADOPT_PHASE)[keyof typeof ADOPT_PHASE] | { failure: Failure };

/** The state of taking over the project file of the repository of `project` and the call that does
 * it. After a success the project is scanned again (stage 1 only), so that the layers apply. */
export function createAdopt(project: () => number) {
  const [state, setState] = createSignal<AdoptState>(ADOPT_PHASE.idle);
  const run = async () => {
    setState(ADOPT_PHASE.running);
    try {
      await runCommand(COMMAND_ADOPT_REPO_FILE, { project: project() });
      setState(ADOPT_PHASE.done);
    } catch (error) {
      setState({ failure: failed(error) });
      return;
    }
    await rescanProject(project(), false);
  };
  return { state, run };
}
