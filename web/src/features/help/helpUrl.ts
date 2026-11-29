import type { Language } from "../../shared/i18n/i18n";
import { MANUAL_LANGUAGE_PARAM, MANUAL_PATH } from "./consts";

/** The address of the manual in the language of the UI. */
export function manualUrl(language: Language): string {
  return `${MANUAL_PATH}?${MANUAL_LANGUAGE_PARAM}=${language}`;
}
