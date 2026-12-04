import { I18N_KEYS } from "../i18n/keys";

/** The certainty filter of a list of usages (ADR 0171): every place, only those that level 2
 * verified, or only those it did not (unchecked or presumed). */
export const CERTAINTY = { all: "all", verified: "verified", unverified: "unverified" } as const;
export type Certainty = (typeof CERTAINTY)[keyof typeof CERTAINTY];

/** The choices of the filter in the order they are shown. */
export const CERTAINTIES = [
  { id: CERTAINTY.all, label: I18N_KEYS.CERTAINTY_ALL },
  { id: CERTAINTY.verified, label: I18N_KEYS.CERTAINTY_VERIFIED },
  { id: CERTAINTY.unverified, label: I18N_KEYS.CERTAINTY_UNVERIFIED },
] as const;

/** The command whose answer counts the certain and the presumed references of a scan. */
export const JUDGED_COMMAND = "stats.overview";
/** The most a share can be, in percent. */
export const PERCENT_MAX = 100;
