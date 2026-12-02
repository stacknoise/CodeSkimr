import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { SORT_DIRECTION } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";
import type { ErrorCode } from "../../shared/api/error-codes.generated";

/** Ids of the commands of the screen (crates/app/src/ui_commands/consts.rs). The ones that change
 * something are commands of the UI: the server wants the proof of the page for them (ADR 0153),
 * which the browser gives by itself when the page calls its own server. */
export const COMMAND = {
  list: "instructions.list",
  get: "instructions.get",
  write: "instructions.write",
  remove: "instructions.delete",
  settings: "instructions.settings_get",
  settingsSet: "instructions.settings_set",
} as const;

/** The key under which the column widths of the table are kept. */
export const INSTRUCTIONS_TABLE_KEY = "instructions";

/** The columns of the table. */
export const COLUMN = {
  title: "title",
  scope: "scope",
  author: "author",
  status: "status",
  changed: "changed",
} as const;
/** The heads of the table: the column, its text and whether it holds numbers. */
export const COLUMN_HEADS = [
  { id: COLUMN.title, label: I18N_KEYS.INSTR_COL_TITLE, number: false },
  { id: COLUMN.scope, label: I18N_KEYS.INSTR_COL_SCOPE, number: false },
  { id: COLUMN.author, label: I18N_KEYS.INSTR_COL_AUTHOR, number: false },
  { id: COLUMN.status, label: I18N_KEYS.INSTR_COL_STATUS, number: false },
  { id: COLUMN.changed, label: I18N_KEYS.INSTR_COL_CHANGED, number: true },
] as const;
/** The columns in their order. */
export const COLUMNS: readonly string[] = [
  COLUMN.title,
  COLUMN.scope,
  COLUMN.author,
  COLUMN.status,
  COLUMN.changed,
];
/** The list starts sorted by title, as in mock 56 a. */
export const DEFAULT_SORT: SortState | null = {
  column: COLUMN.title,
  direction: SORT_DIRECTION.ascending,
};

/** The value of the choice "all" of a filter. */
export const ALL = "";
/** The id of the field of the search. */
export const SEARCH_ID = "instructions-search";

/** What an instruction is about. */
export const SCOPE_KIND = {
  project: "project",
  folder: "folder",
  module: "module",
  symbol: "symbol",
} as const;
export type ScopeKind = (typeof SCOPE_KIND)[keyof typeof SCOPE_KIND];
/** The kinds in the order of the choices, with their words. */
export const SCOPE_KINDS: readonly { id: ScopeKind; label: MessageKey }[] = [
  { id: SCOPE_KIND.project, label: I18N_KEYS.INSTR_SCOPE_PROJECT },
  { id: SCOPE_KIND.folder, label: I18N_KEYS.INSTR_SCOPE_FOLDER },
  { id: SCOPE_KIND.module, label: I18N_KEYS.INSTR_SCOPE_MODULE },
  { id: SCOPE_KIND.symbol, label: I18N_KEYS.INSTR_SCOPE_SYMBOL },
];
/** The hint of the field "name" for each kind that has a name. */
export const NAME_HINTS: Record<string, MessageKey> = {
  [SCOPE_KIND.folder]: I18N_KEYS.INSTR_FIELD_NAME_FOLDER,
  [SCOPE_KIND.module]: I18N_KEYS.INSTR_FIELD_NAME_MODULE,
  [SCOPE_KIND.symbol]: I18N_KEYS.INSTR_FIELD_NAME_SYMBOL,
};

/** The status of an instruction. */
export const STATUS = { approved: "approved", proposed: "proposed" } as const;
/** The words of the status. */
export const STATUS_LABELS: Record<string, MessageKey> = {
  [STATUS.approved]: I18N_KEYS.INSTR_STATUS_APPROVED,
  [STATUS.proposed]: I18N_KEYS.INSTR_STATUS_PROPOSED,
};

/** The origin of the last change. */
export const ORIGIN = { person: "person", agent: "agent", imported: "imported" } as const;
/** The words of the origin. */
export const ORIGIN_LABELS: Record<string, MessageKey> = {
  [ORIGIN.person]: I18N_KEYS.INSTR_ORIGIN_PERSON,
  [ORIGIN.agent]: I18N_KEYS.INSTR_ORIGIN_AGENT,
  [ORIGIN.imported]: I18N_KEYS.INSTR_ORIGIN_IMPORTED,
};

/** Who may see an instruction. A person's text is for all agents. */
export const VISIBILITY = { own: "own", project: "project" } as const;
/** The values of the setting `instructions.agent_write`, with their words. */
export const AGENT_WRITE = { off: "off", proposal: "proposal", direct: "direct" } as const;
export const AGENT_WRITE_LABELS: Record<string, MessageKey> = {
  [AGENT_WRITE.off]: I18N_KEYS.INSTR_AGENT_WRITE_OFF,
  [AGENT_WRITE.proposal]: I18N_KEYS.INSTR_AGENT_WRITE_PROPOSAL,
  [AGENT_WRITE.direct]: I18N_KEYS.INSTR_AGENT_WRITE_DIRECT,
};

/** What the right side of the screen shows. */
export const VIEW = { read: "read", edit: "edit", origin: "origin" } as const;
export type View = (typeof VIEW)[keyof typeof VIEW];

/** The tabs of the editor. */
export const EDIT_TAB = { write: "write", preview: "preview" } as const;
export type EditTab = (typeof EDIT_TAB)[keyof typeof EDIT_TAB];
/** The prefix of the ids of the tab buttons of the editor. */
export const EDIT_TAB_PREFIX = "instructions-tab-";

/** What a new section starts with. */
export const EMPTY_DRAFT = {
  title: "",
  text: "",
  reason: "",
  scopeKind: SCOPE_KIND.project,
  scopeName: "",
} as const;

/** The code of a save against a revision that is not the current one (`INS-301`). */
export const CONFLICT_CODE: ErrorCode = "INS-301";
/** The code of an instruction that does not exist (`INS-201`). */
export const NOT_FOUND_CODE: ErrorCode = "INS-201";

/** The kinds of scope that name a place of the project and can lead to the explorer. */
export const LINKED_KINDS: readonly string[] = [SCOPE_KIND.module, SCOPE_KIND.symbol];

/** The result of a write: a document is saved, anything else was only a proposal. */
export const SAVED = "saved";

/** Milliseconds in a second: the server counts seconds, the browser milliseconds. */
export const MS_PER_SECOND = 1000;
/** How a moment is written: day, month, hours and minutes (`28.11. 16:41`). */
export const WHEN_FORMAT: Intl.DateTimeFormatOptions = {
  day: "2-digit",
  month: "2-digit",
  hour: "2-digit",
  minute: "2-digit",
};
/** The same with the year, for the facts of the origin. */
export const WHEN_FORMAT_LONG: Intl.DateTimeFormatOptions = {
  ...WHEN_FORMAT,
  year: "numeric",
};
/** The first letter of the name that the round mark of an author shows. */
export const MARK_LENGTH = 1;
/** The end of a line of a text. */
export const NEWLINE = "\n";

/** The kinds of line of the text that the preview draws. */
export const BLOCK = {
  heading: "heading",
  code: "code",
  list: "list",
  paragraph: "paragraph",
} as const;
/** A line that opens or closes a block of code. */
export const FENCE = "```";
/** A heading: one to six marks, a space and the text. */
export const HEADING_PATTERN = /^(?<marks>#{1,6})\s+(?<text>.*)$/;
/** An item of a list. */
export const ITEM_PATTERN = /^\s*[-*]\s+(.*)$/;
/** The level of the first heading that the preview draws: the page has its own `h1` and `h2`. */
export const HEADING_BASE = 3;
/** The deepest heading the preview draws, and the start of the name of its element. */
export const HEADING_MAX = 6;
export const HEADING_TAG = "h";

/** The id of the head of the conflict dialog. */
export const CONFLICT_TITLE_ID = "instructions-conflict-title";

/** The ways a save can end. */
export const SAVE = { saved: "saved", conflict: "conflict", failed: "failed" } as const;

/** The keys that choose the row that has the focus. */
export const CHOOSE_KEYS: readonly string[] = ["Enter", " "];
/** `tabindex` of a row of the table: every row is reached with the `Tab` key. */
export const TAB_STOP = 0;
