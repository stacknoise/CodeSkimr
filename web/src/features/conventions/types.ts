import type { SymbolRef } from "../rules/types";

/** A place of a function: file below the project, name, first and last line (counted from 1). */
export interface Place {
  path: string;
  symbol: string;
  line: number;
  end_line: number;
}

/** One finding of the check (the answer of the MCP tool `check_conventions`). Only the measure
 * that belongs to the rule of the finding is set. */
export interface Finding extends Place {
  code: string;
  description: string;
  lines: number | null;
  max_lines: number | null;
  value: number | null;
  max_value: number | null;
  literals: number | null;
  /** CHK-101 and CHK-103: the lines (counted from 1) of the single literals or references behind
   * the finding, in ascending order; a line repeats for each of them. Absent if there are none. */
  site_lines?: number[];
  duplicate_of: Place | null;
  similarity_percent: number | null;
  /** The symbol of the newest scan with this qualified name, `null` if the scan has none (a file
   * written after it). */
  symbol_ref: SymbolRef | null;
}

/** A file that could not be analysed, with the code of the reason. */
export interface Skipped {
  path: string;
  code: string;
}

/** What `conventions.check` answers. */
export interface ConventionsOut {
  files_checked: number;
  total: number;
  findings: Finding[];
  unchecked: Skipped[];
  unmatched: string[];
  not_checked: string[];
}

/** One rule of the table (`conventions.rules`). */
export interface RuleSetting {
  id: string;
  enabled: boolean;
  unit: string;
  value: number | null;
  default: number | null;
  max: number;
  /** The rule follows the layers and cannot be changed here. */
  fixed: boolean;
}

/** What `conventions.rules` answers. */
export interface RuleSettingsOut {
  rules: RuleSetting[];
  file_version: string;
}

/** One change that `conventions.set` writes: whether the rule is on, and what happens to its limit. */
export interface RuleChange {
  id: string;
  enabled: boolean;
  value?: number;
  reset?: boolean;
}

/** What `conventions.preview` answers: the findings of the rule now and with the other limit. */
export interface LimitPreview {
  now: number;
  then: number;
}
