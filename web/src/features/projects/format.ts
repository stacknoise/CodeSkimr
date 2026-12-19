import {
  LANGUAGE_NAMES,
  LANGUAGE_TONE,
  LANGUAGE_TONE_OTHER,
  MS_PER_SECOND,
  PERCENT,
  RELATIVE_OPTIONS,
  SECOND_UNIT,
  MICROS_PER_SECOND,
  PARSE_TIME_DECIMALS,
  SECONDS_DECIMALS,
  DURATION_SECONDS_UNIT,
  DURATION_MS_UNIT,
  TIME_UNITS,
  CLOCK_OPTIONS,
  STAMP_OPTIONS,
  MEGABYTE_UNIT,
  SIZE_DECIMALS,
  SIZE_STEP,
  SIZE_UNITS,
  SHARE_OPTIONS,
  LANGUAGE_SHARE_DECIMALS,
  LANGUAGE_SHARE_SCALE,
} from "./consts";
import type { LanguageInfo } from "./types";

/** A language with its share of the lines of the project. */
export interface LanguageShare {
  language: string;
  name: string;
  tone: string;
  percent: number;
}

/** The display name of a language; an unknown id is shown as it is. */
export function languageName(id: string): string {
  return LANGUAGE_NAMES[id] ?? id;
}

/** Shares of the languages in percent, rounded to two decimals. The shares add up to 100: the rounding
 * error goes to the largest language, so the bar never has a gap. */
export function languageShares(languages: readonly LanguageInfo[]): LanguageShare[] {
  const total = languages.reduce((sum, item) => sum + item.loc, 0);
  if (total === 0) {
    return [];
  }
  const shares = languages.map((item) => ({
    language: item.language,
    name: languageName(item.language),
    tone: LANGUAGE_TONE[item.language] ?? LANGUAGE_TONE_OTHER,
    percent: Math.round((item.loc / total) * PERCENT * LANGUAGE_SHARE_SCALE) / LANGUAGE_SHARE_SCALE,
  }));
  const gap = PERCENT - shares.reduce((sum, item) => sum + item.percent, 0);
  const largest = shares[0];
  if (largest) {
    largest.percent =
      Math.round((largest.percent + gap) * LANGUAGE_SHARE_SCALE) / LANGUAGE_SHARE_SCALE;
  }
  return shares.filter((item) => item.percent > 0);
}

/** A language share in percent with two decimals, in the notation of the language ("63,41"). */
export function sharePercent(percent: number, language: string): string {
  return new Intl.NumberFormat(language, {
    minimumFractionDigits: LANGUAGE_SHARE_DECIMALS,
    maximumFractionDigits: LANGUAGE_SHARE_DECIMALS,
  }).format(percent);
}

/** "3 min ago" or "yesterday", in the given language. `created` is in seconds since 1970. */
export function ago(created: number, nowMs: number, language: string): string {
  const seconds = Math.max(0, Math.round(nowMs / MS_PER_SECOND - created));
  const format = new Intl.RelativeTimeFormat(language, RELATIVE_OPTIONS);
  for (const [unit, size] of TIME_UNITS) {
    if (seconds >= size) {
      return format.format(-Math.floor(seconds / size), unit);
    }
  }
  return format.format(-seconds, SECOND_UNIT);
}

/** A whole number with the thousands separators of the language. */
export function count(value: number, language: string): string {
  return new Intl.NumberFormat(language).format(value);
}

/** Seconds with one decimal, in the notation of the language. */
export function seconds(value: number, language: string): string {
  return new Intl.NumberFormat(language, {
    minimumFractionDigits: SECONDS_DECIMALS,
    maximumFractionDigits: SECONDS_DECIMALS,
  }).format(value);
}

/** The parse time in seconds with two decimals and the unit, in the notation of the language. */
export function parseTime(micros: number, language: string): string {
  const value = new Intl.NumberFormat(language, {
    minimumFractionDigits: PARSE_TIME_DECIMALS,
    maximumFractionDigits: PARSE_TIME_DECIMALS,
  }).format(micros / MICROS_PER_SECOND);
  return `${value} s`;
}

/** The share of each language in the total parse time, in percent with one decimal, in the
 * notation of the language; a total of zero gives no share. */
export function parseShare(micros: number, total: number, language: string): string {
  if (total <= 0) {
    return "";
  }
  return new Intl.NumberFormat(language, SHARE_OPTIONS).format(micros / total);
}

/** The time of day of a moment (milliseconds since the epoch) in the language of the screen. */
export function clock(moment: number, language: string): string {
  return new Date(moment).toLocaleTimeString(language, CLOCK_OPTIONS);
}

/** The date and the time of a moment (milliseconds since the epoch) in the language of the screen. */
export function stamp(moment: number, language: string): string {
  return new Date(moment).toLocaleString(language, STAMP_OPTIONS);
}

/** A size in bytes as "412 MB": the largest unit that leaves at least 1. */
export function size(bytes: number, language: string): string {
  let value = bytes;
  let unit = 0;
  while (value >= SIZE_STEP && unit < SIZE_UNITS.length - 1) {
    value /= SIZE_STEP;
    unit += 1;
  }
  const decimals = unit >= MEGABYTE_UNIT ? SIZE_DECIMALS : 0;
  const text = new Intl.NumberFormat(language, {
    minimumFractionDigits: 0,
    maximumFractionDigits: decimals,
  }).format(value);
  return `${text} ${SIZE_UNITS[unit]}`;
}

/** A duration: below a second in whole milliseconds ("37 ms"), from a second on in seconds with one
 * decimal ("1,4 s"), so a short time never reads as "0,0 s". */
export function duration(ms: number, language: string): string {
  const whole = Math.round(ms);
  if (whole < MS_PER_SECOND) {
    return `${count(whole, language)}${DURATION_MS_UNIT}`;
  }
  return `${seconds(ms / MS_PER_SECOND, language)}${DURATION_SECONDS_UNIT}`;
}
