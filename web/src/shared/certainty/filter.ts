import type { MessageKey } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { CERTAINTY, type Certainty } from "./consts";

/** Anything that level 2 may have verified. */
export interface Verifiable {
  verified: boolean;
}

/** How many places there are, how many level 2 verified and how many it did not. */
export type CertaintyCounts = { all: number; verified: number; unverified: number };

/** The counts of `places`. */
export function certaintyCounts(places: Verifiable[]): CertaintyCounts {
  const verified = places.filter((place) => place.verified).length;
  return { all: places.length, verified, unverified: places.length - verified };
}

/** The places that the certainty filter lets through. */
export function byCertainty<T extends Verifiable>(places: T[], choice: Certainty): T[] {
  return choice === CERTAINTY.all
    ? places
    : places.filter((place) => place.verified === (choice === CERTAINTY.verified));
}

/** The text of an empty list under the filter: if the filter alone hides every place (there are
 * places, but none of the chosen certainty), it says so and does not claim that nothing uses the
 * symbol; `null` if the filter is not the reason, for instance because another filter hid them. */
export function hiddenByFilter(counts: CertaintyCounts, choice: Certainty): MessageKey | null {
  if (choice === CERTAINTY.all || counts.all === 0 || counts[choice] > 0) {
    return null;
  }
  return choice === CERTAINTY.verified
    ? I18N_KEYS.CERTAINTY_EMPTY_VERIFIED
    : I18N_KEYS.CERTAINTY_EMPTY_UNVERIFIED;
}
