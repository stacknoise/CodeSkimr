import { LINE_BREAK, NO_LANGUAGE, NO_PROJECT } from "./consts";
import type { RuleInput, RuleOut, SideOut } from "./types";

/** The lines of a field as a list: trimmed, without the empty ones. */
export function linesOf(text: string): string[] {
  return text
    .split(LINE_BREAK)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

/** A list as the lines of a field. */
export function textOf(lines: readonly string[] | undefined): string {
  return (lines ?? []).join(LINE_BREAK);
}

/** What a side has: its sub project, or `NO_PROJECT`. */
export function projectOf(side: SideOut): string {
  return side.project ?? NO_PROJECT;
}

/** What a side has: its language, or `NO_LANGUAGE`. */
export function languageOf(side: SideOut): string {
  return side.language ?? NO_LANGUAGE;
}

/** What the fields of one side hold while it is typed. */
export interface SideTyped {
  language: string;
  project: string;
  paths: string;
  symbols: string;
}

/** The side as the file holds it: a list that is empty is left out. */
export function sideOf(typed: SideTyped): SideOut {
  const side: SideOut = {};
  if (typed.project !== NO_PROJECT) {
    side.project = typed.project;
  }
  if (typed.language !== NO_LANGUAGE) {
    side.language = typed.language;
  }
  const pathList = linesOf(typed.paths);
  const symbolList = linesOf(typed.symbols);
  if (pathList.length > 0) {
    side.paths = pathList;
  }
  if (symbolList.length > 0) {
    side.symbols = symbolList;
  }
  return side;
}

/** Whether a side has a condition, as the project file demands. */
export function sideValid(side: SideOut): boolean {
  return (
    (side.language ?? NO_LANGUAGE) !== NO_LANGUAGE ||
    (side.paths?.length ?? 0) > 0 ||
    (side.symbols?.length ?? 0) > 0
  );
}

/** Whether a rule would be accepted by the project file: a name, a contract, two sides with a
 * condition, and a name no other rule has. In a main project every side also names its sub
 * project. */
export function ruleValid(rule: RuleInput, others: readonly RuleInput[], main: boolean): boolean {
  const named = (side: SideOut) => !main || projectOf(side) !== NO_PROJECT;
  return (
    rule.name.trim().length > 0 &&
    rule.contract.trim().length > 0 &&
    sideValid(rule.provider) &&
    sideValid(rule.consumer) &&
    named(rule.provider) &&
    named(rule.consumer) &&
    !others.some((other) => other.name === rule.name)
  );
}

/** The rule as `bridges.set` takes it: without what the screen added (links, sample). */
export function inputOf(rule: RuleOut | RuleInput): RuleInput {
  const input: RuleInput = {
    name: rule.name,
    kind: rule.kind,
    contract: rule.contract,
    provider: rule.provider,
    consumer: rule.consumer,
  };
  if (rule.reason !== undefined && rule.reason !== null) {
    input.reason = rule.reason;
  }
  return input;
}

/** The rules with the one at `index` replaced by `next` (appended when `index` is `null`) or,
 * with `next` `null`, removed. */
export function changed(
  rules: readonly RuleInput[],
  index: number | null,
  next: RuleInput | null,
): RuleInput[] {
  const kept = rules.map((rule, at) => (at === index ? next : rule));
  const list = kept.filter((rule): rule is RuleInput => rule !== null);
  return index === null && next !== null ? [...list, next] : list;
}
