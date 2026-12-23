import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { AGENT_SETUP_COMMAND } from "./consts";
import type { AgentSetup, SetupPart } from "./types";

const [folder, setFolder] = createSignal("");
const [coreTools, setCoreTools] = createSignal(false);
const [parts, setParts] = createSignal<readonly SetupPart[]>([]);
const [chosenPart, setChosenPart] = createSignal("");
const [failure, setFailure] = createSignal<Failure | null>(null);

/** The project folder the texts are built for; empty until the person names one. */
export const setupFolder = folder;
export const setSetupFolder = setFolder;
/** Whether the entry asks for the short tool list (ADR 0241). */
export const setupCoreTools = coreTools;
export const setSetupCoreTools = setCoreTools;
/** The texts of the last read; empty before the first answer and without a folder. */
export const setupParts = parts;
/** The id of the text whose tab is shown; empty means the first one. */
export const setupChosenPart = chosenPart;
export const setSetupChosenPart = setChosenPart;
/** The failure of the last read, `null` if it worked. */
export const setupFailure = failure;

/** The number of the newest read; an older answer that comes late is dropped. */
let latestRead = 0;

/** Reads the texts for the folder. Without a folder nothing is asked and nothing is shown. */
export async function loadSetup(): Promise<void> {
  const mine = ++latestRead;
  const asked = folder().trim();
  if (asked === "") {
    setParts([]);
    setFailure(null);
    return;
  }
  try {
    const answer = await runCommand<AgentSetup>(AGENT_SETUP_COMMAND, {
      folder: asked,
      core_tools: coreTools(),
    });
    if (mine === latestRead) {
      setParts(answer.parts);
      setFailure(null);
    }
  } catch (error) {
    if (mine === latestRead) {
      setFailure(failed(error));
    }
  }
}

/** Forgets what was read and chosen (the tests of the screen). */
export function resetSetup(): void {
  setFolder("");
  setCoreTools(false);
  forgetTexts();
}

/** Drops the texts, the tab that was chosen and the failure; an answer still on its way is dropped. */
function forgetTexts(): void {
  latestRead += 1;
  setChosenPart("");
  setParts([]);
  setFailure(null);
}
