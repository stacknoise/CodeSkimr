import type { SymbolRef } from "../rules/types";

/** A place of a function: file below the project, name, first and last line (counted from 1). */
export interface Place {
  path: string;
  symbol: string;
  line: number;
  end_line: number;
}

/** The function a copy copies: its place and the symbol of the newest scan to show it in the
 * explorer. */
export interface CopiedPlace extends Place {
  symbol_ref?: SymbolRef | null;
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
  /** CHK-102: the function it copies, with its symbol of the newest scan (`null` if the scan
   * has none). */
  duplicate_of: CopiedPlace | null;
  similarity_percent: number | null;
  /** The symbol of the newest scan with this qualified name, `null` if the scan has none (a file
   * written after it). */
  symbol_ref: SymbolRef | null;
  /** What the finding counts as, as the configuration sets it for its rule (ADR 0161). */
  severity: Severity;
  /** The baseline of the project lists the finding (ADR 0142); only set for the known ones. */
  known?: boolean;
}

/** What a finding of a rule counts as (ADR 0161): the words of the configuration. */
export type Severity = "error" | "warning" | "info";

/** A file that could not be analysed, with the code of the reason. */
export interface Skipped {
  path: string;
  code: string;
}

/** What `conventions.check` answers. */
export interface ConventionsOut {
  files_checked: number;
  /** All findings, the known ones of the baseline included (the screen asks for them). */
  total: number;
  /** How many of the findings the baseline of the project knows. */
  known: number;
  /** How many entries the baseline file lists, whether a finding matches them or not. */
  baseline_entries: number;
  /** The new findings per severity word, all of them and not only the listed ones; a word that
   * does not occur is missing. */
  by_severity: Partial<Record<Severity, number>>;
  unchecked: Skipped[];
  unmatched: string[];
  not_checked: string[];
  /** For the rules of `not_checked` that a language pack does not report: the language and how
   * many checked files of it stay unjudged (#1852). */
  not_checked_languages: NotCheckedLanguage[];
}

/** One language whose pack does not report a rule, with the files it leaves unjudged. */
export interface NotCheckedLanguage {
  code: string;
  language: string;
  files: number;
}

/** What `conventions.findings` answers: one window of the findings, cut on the server after the
 * filter and the sort (ADR 0244). */
export interface FindingsWindow {
  findings: Finding[];
  /** How many findings pass the filter, in all windows. */
  shown: number;
  /** How many findings the check lists: the known ones only while they are shown. */
  listed: number;
  /** The codes of the rules of the listed findings, alphabetical. */
  rules: string[];
  /** The severity words of the listed findings, alphabetical. */
  severities: Severity[];
  offset: number;
  /** Where the next window starts, `null` on the last one. */
  next_offset: number | null;
}

/** What `conventions.baseline` answers: how many findings the baseline lists now, how many of them
 * were new and how many entries dropped out. */
export interface BaselineWritten {
  written: number;
  added: number;
  dropped: number;
}

/** One rule of the table (`conventions.rules`). */
export interface RuleSetting {
  /** The id of the row: the code of the rule, or the code with a suffix for a second limit. */
  id: string;
  /** The code of the rule, such as `CHK-106`. */
  code: string;
  enabled: boolean;
  unit: string;
  value: number | null;
  default: number | null;
  max: number;
  /** The rule follows the layers and cannot be changed here. */
  fixed: boolean;
  /** What a finding of the rule counts as; the rows of one code share it. */
  severity: Severity;
}

/** What `conventions.rules` answers. */
export interface RuleSettingsOut {
  rules: RuleSetting[];
  /** The numbers `CHK-101` allows (ADR 0246); the list replaces the standard one. */
  allowed_numbers: string[];
  /** The texts `CHK-101` allows (ADR 0246); the list replaces the standard one. */
  allowed_strings: string[];
  /** The standard numbers (0 and 1) that the list replaces when a project changes it. */
  default_allowed_numbers: string[];
  /** The standard texts (the empty text) that the list replaces when a project changes it. */
  default_allowed_strings: string[];
  file_version: string;
}

/** One change that `conventions.set` writes: whether the rule is on, and what happens to its limit. */
export interface RuleChange {
  id: string;
  enabled: boolean;
  value?: number;
  reset?: boolean;
  /** The new severity of the rule; left out, it stays. */
  severity?: Severity;
  /** The numbers `CHK-101` allows; an empty list is the default. Only for that rule. */
  allowed_numbers?: string[];
  /** The texts `CHK-101` allows; an empty list is the default. Only for that rule. */
  allowed_strings?: string[];
}

/** What `conventions.preview` answers: the findings of the rule now and with the other limit. */
export interface LimitPreview {
  now: number;
  then: number;
}

/** The answer of `conventions.markdown` and `conventions.sarif`: the text `codeskimr check --format` prints. */
export interface ExportAnswer {
  text: string;
}

/** One entry of the baseline (`conventions.baseline_entries`, ADR 0176). */
export interface BaselineEntry {
  rule: string;
  path: string;
  symbol: string;
  /** Why the finding is known; empty if nobody said. */
  note: string;
  /** No finding of the last check matches the entry any more: the debt is paid. */
  done: boolean;
  /** The symbol of the newest scan for the function of the finding, `null` if there is none. */
  symbol_ref: SymbolRef | null;
}

/** What `conventions.baseline_entries` answers. */
export interface BaselineEntries {
  entries: BaselineEntry[];
}

/** What `conventions.baseline_edit` answers. */
export interface BaselineEdited {
  entries: number;
  removed: number;
}

/** One held violation of the architecture rules (`rules.baseline_entries`, ADR 0176). */
export interface HeldEntry {
  rule: string;
  from: string;
  to: string;
  /** The newest scan has no such violation any more. */
  done: boolean;
  from_symbol: SymbolRef | null;
  to_symbol: SymbolRef | null;
}

/** What `rules.baseline_entries` answers. */
export interface HeldEntries {
  held_on: string | null;
  scanned: boolean;
  entries: HeldEntry[];
}

/** What `rules.baseline_edit` answers. */
export interface HeldEdited {
  entries: number;
  removed: number;
}
