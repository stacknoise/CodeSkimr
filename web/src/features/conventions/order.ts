import type { Finding } from "./types";

/** The number a finding measures, whatever its rule: lines, complexity or parameters, literals, or
 * the share of a duplicate. */
export function measureOf(finding: Finding): number {
  return finding.lines ?? finding.value ?? finding.literals ?? finding.similarity_percent ?? 0;
}

/** What the filter above the findings asks for: a text that the function or the path contains
 * (ignoring case) and a rule code; an empty text and `RULE_ALL` let everything pass. */
export interface FindingFilter {
  text: string;
  rule: string;
  /** The severity word a finding must have, `SEVERITY_ALL` for every one. */
  severity: string;
  /** The language the findings are cut to; `null` for all. */
  language: string | null;
}
