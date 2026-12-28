import { I18N_KEYS } from "../../shared/i18n/keys";

/** The commands of the Git history that the ticket screen calls. */
export const TICKET_COMMAND = {
  settings: "git_history.get",
  tickets: "git_history.tickets",
  ticket: "git_history.ticket",
  symbols: "git_history.ticket_symbols",
} as const;

/** How many tickets and how many commits of a ticket are asked for (the most the commands give). */
export const TICKET_READ_LIMIT = 500;

/** Where the widths and the order of the columns of the table are kept. */
export const TICKETS_TABLE_KEY = "tickets";
/** The part of the address that holds the sort of the table. */
export const TICKETS_SORT_KEY = "tickets-sort";

/** The ids of the columns of the table of tickets. */
export const TICKET_COLUMN = {
  ticket: "ticket",
  commits: "commits",
  files: "files",
  symbols: "symbols",
  last: "last",
  authors: "authors",
} as const;

/** The columns of the table of tickets. */
export const TICKET_COLUMNS = [
  { id: TICKET_COLUMN.ticket, label: I18N_KEYS.TICKETS_COL_TICKET },
  { id: TICKET_COLUMN.commits, label: I18N_KEYS.TICKETS_COL_COMMITS, number: true },
  { id: TICKET_COLUMN.files, label: I18N_KEYS.TICKETS_COL_FILES, number: true },
  { id: TICKET_COLUMN.symbols, label: I18N_KEYS.TICKETS_COL_SYMBOLS, number: true },
  { id: TICKET_COLUMN.last, label: I18N_KEYS.TICKETS_COL_LAST, number: true },
  { id: TICKET_COLUMN.authors, label: I18N_KEYS.TICKETS_COL_AUTHORS, number: true },
] as const;

/** The periods the list can be narrowed to, in months of 30 days; `null` is no limit. A ticket is
 * in a period if its newest commit is in it. */
export const TICKET_PERIODS: readonly (number | null)[] = [null, 1, 3, 12];
/** The key of the period that no limit stands for in the dropdown. */
export const TICKET_PERIOD_ALL = "all";
/** The key of "all patterns" in the dropdown of the patterns. */
export const TICKET_PATTERN_ALL = "all";
/** Seconds in a month of 30 days. */
export const TICKET_MONTH_SECONDS = 2_592_000;

/** The mark in front of a ticket number such as `#412`, which a link does not carry. */
export const TICKET_HASH = "#";
/** The place of the ticket in a link template. */
export const TICKET_LINK_PLACEHOLDER = "{id}";
/** The schemes a link may have; nothing else is ever opened from a ticket. */
export const TICKET_LINK_SCHEMES: readonly string[] = ["https:", "http:"];
/** A ticket of dots only would climb the path of the address (`..`): no link is made of it. */
export const TICKET_DOTS_ONLY = /^\.+$/;
/** The first characters of a commit hash that are shown. */
export const TICKET_HASH_SHOWN = 7;
/** Between the author and the time of a commit. */
export const TICKET_AUTHOR_SEPARATOR = " · ";
/** What stands where there is no value: no number of people (a project that shows no author) or
 * no files, last commit or people for the commits without a ticket. */
export const TICKET_NO_VALUE = "–";

/** What a ticket without a symbol count sorts as: before every count. */
export const TICKET_SYMBOLS_UNKNOWN_SORT = -1;

/** How many commits with a ticket the panel of a symbol lists. */
export const TICKET_PANEL_COMMITS = 10;

/** Between the tickets of one commit. */
export const TICKET_LIST_SEPARATOR = " ";
