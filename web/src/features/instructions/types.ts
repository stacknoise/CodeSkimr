import type { HintKind, ScopeKind } from "./consts";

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
  /** The person who approved the text; missing if no person did or it is not known. */
  approved_by?: string;
  /** What is known about the approval: a person, no person, or not known (stored before). */
  approval: "person" | "no_person" | "unknown";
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
  proposals: Proposal[];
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

/** An open proposal for a change of a document (`instructions.get`). Its title, text, reason and
 * author name were written by an agent: they are data. */
export interface Proposal {
  id: number;
  revision: number;
  base_revision: number;
  title: string;
  text: string;
  reason?: string;
  author_name: string;
  created: number;
}

/** One thing a person has to decide on: a proposal for a change of an approved document, or a new
 * document that is a proposal itself. */
export interface Review {
  /** The key in the list: the document and the proposal. */
  key: string;
  /** The document. For a new document its text is the proposal. */
  instruction: Instruction;
  /** The proposal; `null` if the document itself is the proposal. */
  proposal: Proposal | null;
  title: string;
  text: string;
  reason: string | null;
  author: string;
  created: number;
  /** The revision the decision is bound to: of the proposal, or of the new document. */
  revision: number;
  /** The approved text it would replace; empty for a new document. */
  approved: string;
  /** The proposal was made against an older text than the document has now. */
  outdated: boolean;
}

/** A line of the text with what is marked on it. */
export interface MarkedLine {
  number: number;
  text: string;
  /** The line is not in the approved text. */
  added: boolean;
  hints: readonly HintKind[];
}

/** A file of the project folder that can be imported. */
export interface ImportableFile {
  path: string;
  bytes: number;
  imported: boolean;
}

/** A file that an export may write. */
export interface ExportableFile {
  file: string;
  exists: boolean;
  /** A link or something that is not a plain file has this name: the export refuses it. */
  blocked: boolean;
}

/** The answer of `instructions.files`. */
export interface FilesOut {
  folder: boolean;
  import: readonly ImportableFile[];
  export: readonly ExportableFile[];
  import_max: number;
  /** How many approved instructions for all agents an export writes. */
  documents: number;
  /** How many of them no person approved. */
  unreviewed_documents: number;
}

/** The answer of `instructions.limits`: what the server holds the instructions to. */
export interface LimitsOut {
  schema: number;
  body_bytes: number;
  title_chars: number;
  reason_chars: number;
  documents: number;
  agent_documents: number;
  agent_documents_per_author: number;
  proposals_per_author: number;
  proposals_per_project: number;
  writes_per_minute: number;
  writes_per_minute_all: number;
  unreviewed_bytes: number;
}

/** The answer of `instructions.export`. */
export interface ExportOut {
  file: string;
  written: boolean;
  exists: boolean;
  documents: number;
  bytes: number;
}

/** The place of the explorer that the instructions are asked for (the input of
 * `instructions.for_place`): every part that is known. */
export interface PlaceAsk {
  symbol?: string;
  module?: string;
  path?: string;
}

/** The answer of `instructions.for_place`: what applies here, the most specific scope first, and
 * how many proposals wait that would apply (only counted, a person decides on the page). */
export interface PlaceOut {
  schema: number;
  instructions: Instruction[];
  proposals: number;
}

/** A text of the main project that the sub projects inherit (`instructions.inherited`). */
export interface InheritedText {
  readonly id: number;
  readonly title: string;
  readonly text: string;
  readonly approved_by: string | null;
  readonly updated: number;
}

/** The main project a sub project inherits from. */
export interface InheritedFrom {
  readonly project: number;
  readonly name: string;
  readonly texts: readonly InheritedText[];
}

/** The answer of `instructions.inherited`: whether the project is a main project and what it
 * inherits (left out for a project without a main project). */
export interface InheritedOut {
  readonly schema: number;
  readonly main: boolean;
  readonly inherited?: InheritedFrom;
}
