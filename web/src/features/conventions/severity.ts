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

/** How many of `findings` have each severity. */
export function severityCounts(
  findings: readonly { severity: Severity }[],
): Record<Severity, number> {
  const counts: Record<Severity, number> = { error: 0, warning: 0, info: 0 };
  for (const finding of findings) counts[finding.severity] += 1;
  return counts;
}
