import { createEffect, onCleanup } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { EMPTY_TEXT_PROPERTY } from "./consts";

/** The text of a table or list without rows, quoted for CSS. */
export function emptyTextValue(text: string): string {
  return JSON.stringify(text);
}

/** Keeps the custom property that `tableStyle.css` shows in an empty table in the language of the UI. */
export function useEmptyText(root: HTMLElement = document.documentElement): void {
  createEffect(() => {
    root.style.setProperty(EMPTY_TEXT_PROPERTY, emptyTextValue(t(I18N_KEYS.TABLE_EMPTY)));
  });
  onCleanup(() => root.style.removeProperty(EMPTY_TEXT_PROPERTY));
}
