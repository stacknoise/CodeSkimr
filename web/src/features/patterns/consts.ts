import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { svgRef } from "../../shared/ui/svgRef";

/** The languages of the examples, in the order of the switch. */
export const LANGUAGE = { rust: "rust", typescript: "typescript", python: "python" } as const;
export type LessonLanguage = (typeof LANGUAGE)[keyof typeof LANGUAGE];
export const LANGUAGES: readonly LessonLanguage[] = [
  LANGUAGE.rust,
  LANGUAGE.typescript,
  LANGUAGE.python,
];
/** The language that is shown first. */
export const DEFAULT_LANGUAGE: LessonLanguage = LANGUAGE.rust;
/** A file name per language; its extension chooses the colours of the code. */
export const LANGUAGE_PATH: Record<LessonLanguage, string> = {
  rust: "lesson.rs",
  typescript: "lesson.ts",
  python: "lesson.py",
};
export const LANGUAGE_LABEL: Record<LessonLanguage, MessageKey> = {
  rust: I18N_KEYS.PATTERNS_LANGUAGE_RUST,
  typescript: I18N_KEYS.PATTERNS_LANGUAGE_TYPESCRIPT,
  python: I18N_KEYS.PATTERNS_LANGUAGE_PYTHON,
};

/** The categories of the list, in order, with the text of their heading. */
export const CATEGORIES: readonly { id: string; label: MessageKey }[] = [
  { id: "creation", label: I18N_KEYS.PATTERNS_CATEGORY_CREATION },
  { id: "structure", label: I18N_KEYS.PATTERNS_CATEGORY_STRUCTURE },
  { id: "behavior", label: I18N_KEYS.PATTERNS_CATEGORY_BEHAVIOR },
];

/** The two views of the code of a step. */
export const VIEW = { without: "without", with: "with" } as const;
export type CodeView = (typeof VIEW)[keyof typeof VIEW];

/** The first step, and the move of the arrow keys along the steps. */
export const FIRST_STEP = 0;
export const STEP_MOVE = { ArrowLeft: -1, ArrowRight: 1 } as const;

/** The size of the diagram: the same viewBox for every lesson. */
export const DIAGRAM_VIEW_BOX = "0 0 600 240";
export const ARROW_ID = "patterns-arrow";
export const ARROW_VIEW_BOX = "0 0 10 10";
export const ARROW_SIZE = 7;
export const ARROW_REF = { x: 9, y: 5 } as const;
export const ARROW_SHAPE = "M0 0L10 5L0 10z";
export const BOX_HEIGHT = 40;
export const BOX_RADIUS = 8;
export const TITLE_OFFSET = 17;
export const SUB_OFFSET = 32;
export const TEXT_MIDDLE = "middle";

/** The first lesson of the list, and the id of the page when there is none. */
export const FIRST_LESSON = 0;
export const NO_LESSON = "";
/** What a line of the result of the example says: the part did its work, or it was off. */
export const KIND = { ran: "ran", skipped: "skipped" } as const;
export type LineKind = (typeof KIND)[keyof typeof KIND];
/** Id of the region of the lesson, and the prefix of the ids of the steps. */
export const LESSON_REGION_ID = "patterns-lesson";
export const STEP_ID_PREFIX = "patterns-step-";
/** The text of a skipped part: it does nothing. */
export const NO_TEXT = "";
export const HALF = 2;

/** Id of the command that finds the patterns in the newest scan (ADR 0152). */
export const COMMAND_PATTERNS_FIND = "patterns.find";
/** The roles and certainties of a place, with the text of each. */
export const ROLE_LABEL: Record<string, MessageKey> = {
  base: I18N_KEYS.PATTERNS_ROLE_BASE,
  variant: I18N_KEYS.PATTERNS_ROLE_VARIANT,
  holder: I18N_KEYS.PATTERNS_ROLE_HOLDER,
  wrapper: I18N_KEYS.PATTERNS_ROLE_WRAPPER,
  instance: I18N_KEYS.PATTERNS_ROLE_INSTANCE,
  creator: I18N_KEYS.PATTERNS_ROLE_CREATOR,
};
export const CERTAINTY = { certain: "certain", probable: "probable" } as const;
export const CERTAINTY_LABEL: Record<string, MessageKey> = {
  certain: I18N_KEYS.PATTERNS_CERTAINTY_CERTAIN,
  probable: I18N_KEYS.PATTERNS_CERTAINTY_PROBABLE,
};
/** The filter value that shows every pattern, and the name of the table in the browser. */
export const ALL_PATTERNS = "";
export const PLACES_TABLE_KEY = "patterns-places";
export const PLACE_COLUMN = {
  pattern: "pattern",
  symbol: "symbol",
  path: "path",
  role: "role",
  certainty: "certainty",
} as const;
export const PLACE_COLUMNS = [
  { id: PLACE_COLUMN.pattern, label: I18N_KEYS.PATTERNS_PLACES_COLUMN_PATTERN, number: false },
  { id: PLACE_COLUMN.symbol, label: I18N_KEYS.PATTERNS_PLACES_COLUMN_SYMBOL, number: false },
  { id: PLACE_COLUMN.path, label: I18N_KEYS.PATTERNS_PLACES_COLUMN_PATH, number: false },
  { id: PLACE_COLUMN.role, label: I18N_KEYS.PATTERNS_PLACES_COLUMN_ROLE, number: false },
  { id: PLACE_COLUMN.certainty, label: I18N_KEYS.PATTERNS_PLACES_COLUMN_CERTAINTY, number: false },
] as const;
/** The separator of a list of languages in the note. */
export const LANGUAGE_JOIN = ", ";

/** The line break of the code of a lesson. */
export const LINE_BREAK = "\n";

/** The key under which the width of the side panel with the roles of a place is remembered. */
export const PANEL_PANE_KEY = "patterns.panel";

/** The reference to the arrow head marker, as the `marker-end` attribute wants it. */
export const ARROW_URL = svgRef(ARROW_ID);
