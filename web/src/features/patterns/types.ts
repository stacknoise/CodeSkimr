import type { MessageKey } from "../../shared/i18n/i18n";
import type { LessonLanguage } from "./consts";

/** A box of the diagram of a lesson. */
export interface LessonNode {
  id: string;
  x: number;
  y: number;
  w: number;
  title: string;
  sub: string;
  dashed: boolean;
}

/** An arrow of the diagram, with the place and the text of its word if it has one. */
export interface LessonEdge {
  id: string;
  path: string;
  label: { x: number; y: number; key: MessageKey } | null;
}

/** The lines of the code a step marks, in each language. */
export type StepLines = Record<LessonLanguage, [number, number]>;

/** One step of a lesson: its texts, what the diagram marks and which lines of the code. */
export interface LessonStep {
  title: MessageKey;
  text: MessageKey;
  /** The step is about the code without the pattern. */
  showBefore: boolean;
  nodes: string[];
  edges: string[];
  lines: StepLines;
}

/** The code of one language, without and with the pattern. */
export interface LessonCode {
  before: string;
  after: string;
}

/** A part of the example that can be switched on and off. */
export interface LessonPart {
  id: string;
  name: string;
  on: boolean;
  log: string;
  note: MessageKey;
}

/** A lesson as the generator writes it from `patterns/<id>.toml` (ADR 0152). */
export interface Lesson {
  id: string;
  category: string;
  title: MessageKey;
  summary: MessageKey;
  when: MessageKey;
  whenNot: MessageKey;
  diagram: { nodes: LessonNode[]; edges: LessonEdge[] };
  steps: LessonStep[];
  code: Record<LessonLanguage, LessonCode>;
  tryout: { event: string; parts: LessonPart[] };
}

/** One symbol in the role it plays in a pattern (`patterns.find`, ADR 0152). */
export interface PatternPlace {
  pattern: string;
  role: string;
  symbol: number;
  qualified_name: string;
  kind: string;
  path: string;
  certainty: string;
  /** The rule of the pattern is not measured yet (ADR 0152). */
  experimental: boolean;
  /** The symbol that the places of one find have in common. */
  group: number;
}

/** The answer of `patterns.find`. */
export interface PatternsAnswer {
  snapshot: number | null;
  places: PatternPlace[];
  truncated: boolean;
  left_out: number;
  not_judged: string[];
}
