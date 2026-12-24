import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import type { AgentSetting, AgentText } from "./types";

const [setting, setSetting] = createSignal<AgentSetting | null>(null);
const [settingFailure, setSettingFailure] = createSignal<Failure | null>(null);
const [text, setText] = createSignal<AgentText | null>(null);
const [textFailure, setTextFailure] = createSignal<Failure | null>(null);
/** Count the reads, so that an answer for a project or a symbol that is no longer shown is dropped. */
let latestSetting = 0;
let latestText = 0;

/** The setting of the project as the server told it last; `null` before the first answer. */
export const agentSetting = setting;
/** The failure of the last read or change of the setting; `null` if it worked. */
export const agentSettingFailure = settingFailure;
/** The text of the agent for the shown symbol; `null` if there is none. */
export const agentText = text;
/** The failure of the last read or deletion of a text; `null` if it worked. */
export const agentTextFailure = textFailure;

/** Reads the setting and the counters of a project. */
export async function loadAgentSetting(project: number): Promise<void> {
  const mine = ++latestSetting;
  try {
    const read = await runCommand<AgentSetting>(COMMAND.settings, { project });
    if (mine === latestSetting) {
      setSetting(read);
      setSettingFailure(null);
    }
  } catch (error) {
    if (mine === latestSetting) {
      setSettingFailure(failed(error));
    }
  }
}

/** Changes the setting; the answer is what holds now. */
export async function changeAgentWrite(project: number, value: string): Promise<void> {
  const mine = ++latestSetting;
  try {
    const changed = await runCommand<AgentSetting>(COMMAND.settingsSet, {
      project,
      agent_write: value,
    });
    if (mine === latestSetting) {
      setSetting(changed);
      setSettingFailure(null);
    }
  } catch (error) {
    if (mine === latestSetting) {
      setSettingFailure(failed(error));
    }
  }
}

/** Reads the text an agent wrote for a symbol. */
export async function loadAgentText(project: number, symbol: number): Promise<void> {
  const mine = ++latestText;
  setText(null);
  try {
    const read = await runCommand<{ explanation: AgentText | null }>(COMMAND.text, {
      project,
      symbol,
    });
    if (mine === latestText) {
      setText(read.explanation);
      setTextFailure(null);
    }
  } catch (error) {
    if (mine === latestText) {
      setTextFailure(failed(error));
    }
  }
}

/** Deletes the text of the agent for a symbol, then reads it again. */
export async function removeAgentText(project: number, symbol: number): Promise<void> {
  try {
    await runCommand(COMMAND.remove, { project, symbol });
    await loadAgentText(project, symbol);
  } catch (error) {
    setTextFailure(failed(error));
  }
}
