import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import type { Severity } from "./types";

/** The severities in the order of their weight: the strip counts them in this order. */
export const SEVERITIES: readonly Severity[] = ["error", "warning", "info"];

/** The words of a severity. */
export const SEVERITY_LABEL: Readonly<Record<Severity, MessageKey>> = {
  error: I18N_KEYS.CONVENTIONS_SEVERITY_ERROR,
  warning: I18N_KEYS.CONVENTIONS_SEVERITY_WARNING,
  info: I18N_KEYS.CONVENTIONS_SEVERITY_INFO,
};

/** The tone of the pill of a severity (mock 71 variant A): red, orange, grey. */
export const SEVERITY_TONE: Readonly<Record<Severity, (typeof TONE)[keyof typeof TONE]>> = {
  error: TONE.bad,
  warning: TONE.warn,
  info: TONE.neutral,
};

/** How many new findings have each severity: the counts of the server, which cover the findings
 * that a short list leaves out. */
export function severityCounts(
  counts: Partial<Record<Severity, number>>,
): Record<Severity, number> {
  return { error: counts.error ?? 0, warning: counts.warning ?? 0, info: counts.info ?? 0 };
}
