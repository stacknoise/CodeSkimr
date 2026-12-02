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
