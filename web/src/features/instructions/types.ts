import type { ScopeKind } from "./consts";

/** What an instruction is about. */
export interface Scope {
  kind: ScopeKind;
  name: string;
}

/** One instruction (`instructions.list` without `text`, `instructions.get` with it). Title, text,
 * reason and author name were written by an agent or a person: they are data. */
export interface Instruction {
  id: number;
  title: string;
  text?: string;
  text_bytes: number;
  scope: Scope;
  visibility: string;
  status: string;
  origin: string;
  trust: string;
  author_name: string;
  reason?: string;
  source_path?: string;
  proposals: number;
  revision: number;
  created: number;
  updated: number;
}

/** The answer of `instructions.list`. */
export interface ListOut {
  schema: number;
  instructions: Instruction[];
}

/** The answer of `instructions.get`. */
export interface GetOut {
  schema: number;
  instruction: Instruction;
}

/** The answer of `instructions.write`. */
export interface WriteOut {
  schema: number;
  result: string;
  instruction: Instruction;
  redacted: boolean;
}

/** The answer of the commands of the setting `instructions.agent_write`. */
export interface AgentWriteOut {
  schema: number;
  agent_write: string;
  values: string[];
}

/** What the filter above the table asks for. */
export interface InstructionFilter {
  scope: string;
  status: string;
  origin: string;
  search: string;
}

/** What the editor holds while a section is written. */
export interface Draft {
  title: string;
  text: string;
  reason: string;
  scopeKind: ScopeKind;
  scopeName: string;
}

/** The two versions of a section that a conflict puts side by side. */
export interface Conflict {
  /** What the person wrote. */
  mine: Draft;
  /** The revision the person started from. */
  mineRevision: number;
  /** What is stored now. */
  theirs: Instruction;
}
