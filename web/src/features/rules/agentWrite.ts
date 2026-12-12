import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";

/** The commands of the setting `architecture.agent_write` (ADR 0188). */
const COMMAND_GET = "architecture.settings_get";
const COMMAND_SET = "architecture.settings_set";

/** What the server answers for the setting. */
export interface ArchitectureWriteOut {
  agent_write: string;
  values: string[];
}

const [setting, setSetting] = createSignal<ArchitectureWriteOut | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
/** Counts the loads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** The setting as the server told it last; `null` before the first answer. */
export const architectureWrite = setting;
/** The failure of the last read or change; `null` if it worked. */
export const architectureWriteFailure = failure;

/** Reads the setting of a project. */
export async function loadArchitectureWrite(project: number): Promise<void> {
  const mine = ++latest;
  setSetting(null);
  try {
    const read = await runCommand<ArchitectureWriteOut>(COMMAND_GET, { project });
    if (mine === latest) {
      setSetting(read);
      setFailure(null);
    }
  } catch (error) {
    if (mine === latest) {
      setFailure(failed(error));
    }
  }
}

/** Changes the setting; the answer is what holds now. */
export async function changeArchitectureWrite(project: number, value: string): Promise<void> {
  try {
    setSetting(
      await runCommand<ArchitectureWriteOut>(COMMAND_SET, { project, agent_write: value }),
    );
    setFailure(null);
  } catch (error) {
    setFailure(failed(error));
  }
}
