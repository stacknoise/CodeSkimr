import { JUDGED_COMMAND, PERCENT_MAX } from "./consts";
import { runCommand } from "../api/commands";

/** The references of a scan as the rules judge them: the certain ones are judged, the presumed
 * ones are not (ADR 0181). */
export interface Judged {
  certain: number;
  presumed: number;
}

/** The references to the symbols of one language. */
export interface LanguageJudged extends Judged {
  language: string;
}

/** The references of a scan, as a whole and per language (ADR 0184). */
export interface JudgedScan extends Judged {
  languages: LanguageJudged[];
}

/** What the answer of `stats.overview` holds that the card needs. */
interface OverviewReferences {
  snapshot: number | null;
  references: { certain: number; probable: number };
  /** Absent in the answer of an older server and empty for a scan counted before ADR 0184. */
  languages?: { language: string; certain: number; probable: number }[];
}

/** Reads the references of the newest scan of a project; `null` if it has no scan or the answer
 * is not available (the card then says nothing instead of a wrong number). */
export async function readJudged(
  project: number,
  signal?: AbortSignal,
): Promise<JudgedScan | null> {
  try {
    const answer = await runCommand<OverviewReferences>(
      JUDGED_COMMAND,
      { project, include_tests: true },
      signal,
    );
    if (answer.snapshot === null) {
      return null;
    }
    return {
      certain: answer.references.certain,
      presumed: answer.references.probable,
      languages: (answer.languages ?? []).map((share) => ({
        language: share.language,
        certain: share.certain,
        presumed: share.probable,
      })),
    };
  } catch {
    return null;
  }
}

/** All references of a scan. */
export function totalOf(judged: Judged): number {
  return judged.certain + judged.presumed;
}

/** The share of the certain references in whole percent; 100 if there are none. */
export function certainPercent(judged: Judged): number {
  const total = totalOf(judged);
  return total === 0 ? PERCENT_MAX : Math.round((judged.certain / total) * PERCENT_MAX);
}
