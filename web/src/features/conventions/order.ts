import { compareValues, type SortState } from "../../shared/table/sort";
import { COLUMN, RULE_ALL, SEVERITY_ALL } from "./consts";
import { splitName } from "../change/names";
import type { Finding, Severity } from "./types";

/** The number a finding measures, whatever its rule: lines, complexity or parameters, literals, or
 * the share of a duplicate. */
export function measureOf(finding: Finding): number {
  return finding.lines ?? finding.value ?? finding.literals ?? finding.similarity_percent ?? 0;
}

/** The value of a finding in a column. */
function valueOf(finding: Finding, column: string): string | number {
  switch (column) {
    case COLUMN.path:
      return finding.path;
    case COLUMN.line:
      return finding.line;
    case COLUMN.symbol:
      return splitName(finding.symbol).short;
    case COLUMN.owner:
      return splitName(finding.symbol).owner;
    case COLUMN.measure:
      return measureOf(finding);
    default:
      return finding.code;
  }
}

/** The findings in the order of a column; two that are equal keep the order of the server (the sort
 * of the browser is stable). Without a sort the order of the server stays. */
export function sortFindings(
  findings: readonly Finding[],
  language: string,
  sort: SortState | null,
): Finding[] {
  if (sort === null) {
    return [...findings];
  }
  return [...findings].sort((a, b) =>
    compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language),
  );
}

/** What the filter above the findings asks for: a text that the function or the path contains
 * (ignoring case) and a rule code; an empty text and `RULE_ALL` let everything pass. */
export interface FindingFilter {
  text: string;
  rule: string;
  /** The severity word a finding must have, `SEVERITY_ALL` for every one. */
  severity: string;
}

/** Whether a filter lets a finding pass. */
function passes(finding: Finding, filter: FindingFilter): boolean {
  const text = filter.text.trim().toLowerCase();
  const inRule = filter.rule === RULE_ALL || finding.code === filter.rule;
  const inSeverity = filter.severity === SEVERITY_ALL || finding.severity === filter.severity;
  return (
    inRule &&
    inSeverity &&
    (text === "" ||
      finding.symbol.toLowerCase().includes(text) ||
      finding.path.toLowerCase().includes(text))
  );
}

/** The findings that pass the filter, in the order they came. */
export function filterFindings(findings: readonly Finding[], filter: FindingFilter): Finding[] {
  return findings.filter((finding) => passes(finding, filter));
}

/** The severities that the findings hold, each once. */
export function severitiesOf(findings: readonly Finding[]): Severity[] {
  return [...new Set(findings.map((finding) => finding.severity))];
}

/** The codes of the rules that the findings hold, each once. */
export function rulesOf(findings: readonly Finding[]): string[] {
  return [...new Set(findings.map((finding) => finding.code))];
}
