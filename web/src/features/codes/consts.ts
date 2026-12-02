import type { ErrorCodeInfo } from "../../shared/api/error-codes.generated";
import { I18N_KEYS } from "../../shared/i18n/keys";

/** The severity filter: all codes, or the codes of one severity. */
export const SEVERITY_ALL = "all";
/** The group filter: all groups. */
export const GROUP_ALL = "all";

/** The severities in the order of the filter buttons. */
export const SEVERITIES: ReadonlyArray<ErrorCodeInfo["severity"]> = ["error", "warning", "info"];

/** The tone of the pill of each severity. */
export const SEVERITY_TONE = { error: "bad", warning: "warn", info: "neutral" } as const;

/** Id of the group filter, so that the label finds it. */
export const GROUP_FIELD_ID = "codes-group";
/** Id of the search field, so that the label finds it. */
export const SEARCH_FIELD_ID = "codes-search";

/** Separates the lines of the details that are copied. */
export const LINE_BREAK = "\n";
/** Separates a code from its message in the copied details. */
export const CODE_SEPARATOR = ": ";

/** The text of each severity. */
export const SEVERITY_KEY = {
  error: I18N_KEYS.CODES_SEVERITY_ERROR,
  warning: I18N_KEYS.CODES_SEVERITY_WARNING,
  info: I18N_KEYS.CODES_SEVERITY_INFO,
} as const;

/** The key the widths of the columns of the table of codes are kept under. */
export const CODES_TABLE_KEY = "codes";
/** The columns of the table of codes by id. */
export const CODES_COLUMN = {
  code: "code",
  message: "message",
  group: "group",
  severity: "severity",
  retry: "retry",
  since: "since",
} as const;
/** The columns of the table of codes with their head texts. */
export const CODES_COLUMNS = [
  { id: CODES_COLUMN.code, label: I18N_KEYS.CODES_COL_CODE },
  { id: CODES_COLUMN.message, label: I18N_KEYS.CODES_COL_MESSAGE },
  { id: CODES_COLUMN.group, label: I18N_KEYS.CODES_COL_GROUP },
  { id: CODES_COLUMN.severity, label: I18N_KEYS.CODES_COL_SEVERITY },
  { id: CODES_COLUMN.retry, label: I18N_KEYS.CODES_COL_RETRY },
  { id: CODES_COLUMN.since, label: I18N_KEYS.CODES_COL_SINCE },
] as const;

/** The part of the address that holds the sort of the table (ADR 0157). */
export const SORT_KEY = "sort";
