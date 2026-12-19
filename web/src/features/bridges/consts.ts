import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";

/** Ids of the commands of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  show: "bridges.show",
  suggest: "bridges.suggest",
  set: "bridges.set",
  preview: "bridges.preview",
} as const;

/** The kinds of contract a rule can have, with the text the dropdown shows. */
export const KINDS: readonly { id: string; label: MessageKey }[] = [
  { id: "command", label: I18N_KEYS.BRIDGES_KIND_COMMAND },
  { id: "key", label: I18N_KEYS.BRIDGES_KIND_KEY },
  { id: "name", label: I18N_KEYS.BRIDGES_KIND_NAME },
  { id: "route", label: I18N_KEYS.BRIDGES_KIND_ROUTE },
];
/** The kind a new rule starts with. */
export const DEFAULT_KIND = "route";

/** The two tabs of the screen. */
export const TAB = { rules: "rules", links: "links" } as const;
/** One of the two tabs. */
export type Tab = (typeof TAB)[keyof typeof TAB];
/** Id prefix of the tab buttons. */
export const TAB_ID_PREFIX = "bridges-tab-";

/** The code of a rule that was too wide and so linked nothing. */
export const TOO_WIDE_CODE = "CFG-107";

/** How long after the last key the preview of a rule is asked for, in milliseconds. */
export const PREVIEW_DELAY_MS = 350;
/** Separates the lines of a list of globs in its field. */
export const LINE_BREAK = "\n";
/** Separates the parts of a side in its summary: the language and the globs. */
export const SIDE_JOIN = " · ";
/** Separates the globs of a side in its summary. */
export const GLOB_JOIN = ", ";
/** The mark in front of an empty choice of language. */
export const NO_LANGUAGE = "";
/** The name that stands for all sub projects in a rule of a main project. */
export const ALL_PROJECTS = "*";
/** The value of the project dropdown before a sub project is chosen. */
export const NO_PROJECT = "";
/** The id of the title of the dialog, for `aria-labelledby`. */
export const DIALOG_TITLE_ID = "bridge-dialog-title";
/** How many lines the fields for the globs of a side show. */
export const GLOB_ROWS = 2;

/** The table of the links: its name in the storage and its columns. */
export const LINKS_TABLE_KEY = "bridge-links";
export const LINK_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "rule", label: I18N_KEYS.BRIDGES_COL_RULE },
  { id: "kind", label: I18N_KEYS.BRIDGES_COL_KIND },
  { id: "consumer", label: I18N_KEYS.BRIDGES_COL_CONSUMER },
  { id: "consumerPath", label: I18N_KEYS.BRIDGES_COL_CONSUMER_PATH },
  { id: "provider", label: I18N_KEYS.BRIDGES_COL_PROVIDER },
  { id: "providerPath", label: I18N_KEYS.BRIDGES_COL_PROVIDER_PATH },
];
/** The table of the suggestions: its name in the storage and its columns. */
export const SUGGEST_TABLE_KEY = "bridge-suggestions";
export const SUGGEST_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "name", label: I18N_KEYS.BRIDGES_COL_RULE },
  { id: "contract", label: I18N_KEYS.BRIDGES_COL_CONTRACT },
  { id: "source", label: I18N_KEYS.BRIDGES_COL_SOURCE },
];

/** The part of the address that holds the sort of the table of links (ADR 0157). */
export const SORT_KEY = "sort";
/** The part of the address that holds the tab of the screen (ADR 0157). */
export const TAB_KEY = "tab";
