import { createSignal } from "solid-js";
import { readSetting, writeSetting } from "../settings/storage";
import { HEX_COLOR_PATTERN, LANGUAGE_COLORS_STORAGE_KEY } from "./consts";

/** Whether `value` is a colour as `#rrggbb`. */
export function isHexColor(value: unknown): value is string {
  return typeof value === "string" && HEX_COLOR_PATTERN.test(value);
}

/** Reads the stored colours; anything that is not a language id with a hex colour is dropped. */
export function parseLanguageColors(raw: string | null): Record<string, string> {
  if (raw === null) {
    return {};
  }
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== "object" || parsed === null) {
      return {};
    }
    return Object.fromEntries(Object.entries(parsed).filter(([, value]) => isHexColor(value)));
  } catch {
    return {};
  }
}

const [colors, setColors] = createSignal<Record<string, string>>(
  parseLanguageColors(readSetting(LANGUAGE_COLORS_STORAGE_KEY)),
);

/** The colours the user chose for languages, by language id. */
export const languageColors = colors;

/** The colour the user chose for a language, or `undefined` while the theme decides. */
export function languageColor(id: string): string | undefined {
  return colors()[id];
}

function store(next: Record<string, string>): void {
  setColors(next);
  writeSetting(
    LANGUAGE_COLORS_STORAGE_KEY,
    Object.keys(next).length === 0 ? null : JSON.stringify(next),
  );
}

/** Chooses the colour of a language; a value that is no `#rrggbb` is ignored. */
export function setLanguageColor(id: string, color: string): void {
  if (isHexColor(color)) {
    store({ ...colors(), [id]: color });
  }
}

/** Forgets the colour of a language: the theme decides again. */
export function resetLanguageColor(id: string): void {
  const { [id]: _removed, ...rest } = colors();
  store(rest);
}

/** Forgets the colours of all languages. */
export function resetLanguageColors(): void {
  store({});
}
