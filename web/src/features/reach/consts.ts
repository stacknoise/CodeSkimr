import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";

/** `tests.untested`: the code that no test reaches, or only indirectly (ADR 0218). */
export const COMMAND_UNTESTED = "tests.untested";
/** `tests.for_symbol`: the tests that reach one symbol. */
export const COMMAND_FOR_SYMBOL = "tests.for_symbol";
/** The key under which the widths of the columns of the table are kept. */
export const REACH_TABLE_KEY = "reach-untested";
/** The most symbols one question asks for; the answer says how many there are in all. */
export const REACH_LIMIT = 1000;
/** The most tests the side panel lists. */
export const PANEL_TEST_LIMIT = 20;
/** From this many steps a reach counts as indirect (`TESTS_DIRECT_MAX_DEPTH` + 1 in the domain). */
export const INDIRECT_FROM_STEPS = 3;
/** The share of a total, in percent. */
export const PERCENT = 100;

/** How near the tests reach a symbol. */
export const REACH_STATE = {
  direct: "direct",
  indirect: "indirect",
  notReached: "not_reached",
} as const;

/** Which symbols the list holds. */
export const REACH_FILTER = {
  needsTest: "needs_test",
  notReached: "not_reached",
  indirect: "indirect",
  all: "all",
} as const;
export const REACH_FILTERS = [
  { id: REACH_FILTER.needsTest, label: I18N_KEYS.REACH_FILTER_NEEDS_TEST },
  { id: REACH_FILTER.notReached, label: I18N_KEYS.REACH_FILTER_NOT_REACHED },
  { id: REACH_FILTER.indirect, label: I18N_KEYS.REACH_FILTER_INDIRECT },
  { id: REACH_FILTER.all, label: I18N_KEYS.REACH_FILTER_ALL },
] as const;

/** "All visibilities" in the dropdown; any other value is the label of a visibility. */
export const VISIBILITY_ALL = "all";
export const VISIBILITIES = [
  { id: "public", label: I18N_KEYS.REACH_VISIBILITY_PUBLIC },
  { id: "internal", label: I18N_KEYS.REACH_VISIBILITY_INTERNAL },
  { id: "protected", label: I18N_KEYS.REACH_VISIBILITY_PROTECTED },
  { id: "private", label: I18N_KEYS.REACH_VISIBILITY_PRIVATE },
] as const;

export const REACH_COLUMN = {
  symbol: "symbol",
  qualified: "qualified",
  path: "path",
  visibility: "visibility",
  usages: "usages",
  state: "state",
} as const;
export const REACH_COLUMNS = [
  { id: REACH_COLUMN.symbol, label: I18N_KEYS.REACH_COLUMN_SYMBOL, number: false },
  { id: REACH_COLUMN.qualified, label: I18N_KEYS.REACH_COLUMN_QUALIFIED, number: false },
  { id: REACH_COLUMN.path, label: I18N_KEYS.REACH_COLUMN_PATH, number: false },
  { id: REACH_COLUMN.visibility, label: I18N_KEYS.REACH_COLUMN_VISIBILITY, number: false },
  { id: REACH_COLUMN.usages, label: I18N_KEYS.REACH_COLUMN_USAGES, number: true },
  { id: REACH_COLUMN.state, label: I18N_KEYS.REACH_COLUMN_STATE, number: false },
] as const;

/** The text and tone of the pill of a state. */
export const STATE_PILL = {
  [REACH_STATE.direct]: { label: I18N_KEYS.REACH_STATE_DIRECT, tone: TONE.good },
  [REACH_STATE.indirect]: { label: I18N_KEYS.REACH_STATE_INDIRECT, tone: TONE.warn },
  [REACH_STATE.notReached]: { label: I18N_KEYS.REACH_STATE_NOT_REACHED, tone: TONE.bad },
} as const;
/** The order of the states when the table is sorted by state: the worst first. */
export const STATE_ORDER = {
  [REACH_STATE.notReached]: 0,
  [REACH_STATE.indirect]: 1,
  [REACH_STATE.direct]: 2,
} as const;

/** The kind a test has in the place of a link: the answer names no kind, tests are callables. */
export const TEST_KIND = "function";

/** The key under which the width of the side panel is kept. */
export const PANEL_PANE_KEY = "reach.panel";

/** The name of the column of the symbol in the command `tests.untested`. */
export const SERVER_NAME_COLUMN = "name";

/** The space between a pill and the chip next to it, and after a label. */
export const SPACE = " ";
