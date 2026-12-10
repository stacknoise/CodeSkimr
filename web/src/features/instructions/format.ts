import { MS_PER_SECOND, WHEN_FORMAT, WHEN_FORMAT_LONG } from "./consts";

/** A moment (seconds since the epoch) as day, month and time in the language of the UI. */
export function when(seconds: number, language: string): string {
  return new Intl.DateTimeFormat(language, WHEN_FORMAT).format(new Date(seconds * MS_PER_SECOND));
}

/** The same with the year. */
export function whenLong(seconds: number, language: string): string {
  return new Intl.DateTimeFormat(language, WHEN_FORMAT_LONG).format(
    new Date(seconds * MS_PER_SECOND),
  );
}
