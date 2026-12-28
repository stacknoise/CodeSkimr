import { runCommand } from "../../shared/api/commands";
import { COMMAND, STATUS } from "../instructions/consts";
import type { ListOut } from "../instructions/types";

/** What a removal takes with it that no scan brings back: the text that people approved and the
 * proposals that wait for a person (ADR 0153). They live in the project file. */
export interface InstructionLoss {
  /** The approved instructions. */
  instructions: number;
  /** The proposed instructions and the open proposals for approved ones. */
  proposals: number;
}

/** Reads what the removal of a project takes of its instructions; `null` if it cannot be read,
 * so the dialog says nothing about it instead of something wrong. */
export async function loadInstructionLoss(project: number): Promise<InstructionLoss | null> {
  try {
    const answer = await runCommand<ListOut>(COMMAND.list, { project });
    const approved = answer.instructions.filter((row) => row.status === STATUS.approved);
    const proposed = answer.instructions.filter((row) => row.status === STATUS.proposed);
    const open = answer.instructions.reduce((sum, row) => sum + row.proposals, 0);
    return { instructions: approved.length, proposals: proposed.length + open };
  } catch {
    return null;
  }
}
