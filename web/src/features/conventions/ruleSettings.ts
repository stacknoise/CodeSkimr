import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { COMMAND } from "./consts";
import type { LimitPreview, RuleChange, RuleSettingsOut } from "./types";

/** The rules of one project as `conventions.rules` last answered. */
interface Loaded {
  project: number;
  out: RuleSettingsOut;
}

const [loaded, setLoaded] = createSignal<Loaded | null>(null);
const [loadFailure, setLoadFailure] = createSignal<ErrorCode | null | undefined>(undefined);
const [saveFailure, setSaveFailure] = createSignal<ErrorCode | null | undefined>(undefined);

/** The rules of `project`; `null` until they are read, and for another project's rules. */
export function ruleSettingsOf(project: number): RuleSettingsOut | null {
  const current = loaded();
  return current !== null && current.project === project ? current.out : null;
}
/** The code of the failed read; `null` for a failure without a code, `undefined` if it worked. */
export const ruleLoadFailed = loadFailure;
/** The code of the failed save; `null` for a failure without a code, `undefined` if it worked. */
export const ruleSaveFailed = saveFailure;
/** Forgets the failure of the last save. */
export const clearRuleSaveFailure = (): void => setSaveFailure(undefined);

const codeOf = (error: unknown): ErrorCode | null =>
  error instanceof ApiError ? error.code : null;

/** Reads the rules of the project from the server. */
export async function loadRuleSettings(project: number): Promise<void> {
  try {
    const out = await runCommand<RuleSettingsOut>(COMMAND.rules, { project });
    setLoaded({ project, out });
    setLoadFailure(undefined);
  } catch (error) {
    setLoaded(null);
    setLoadFailure(codeOf(error));
  }
}

/** Writes the changes into the project file and reads the rules again. Returns whether it worked;
 * a file that changed since it was read is refused (`CFG-106`) and the rules are read again. */
export async function saveRuleChanges(
  project: number,
  changes: readonly RuleChange[],
): Promise<boolean> {
  setSaveFailure(undefined);
  try {
    await runCommand(COMMAND.set, {
      project,
      changes,
      file_version: ruleSettingsOf(project)?.file_version,
    });
  } catch (error) {
    setSaveFailure(codeOf(error));
    await loadRuleSettings(project);
    return false;
  }
  await loadRuleSettings(project);
  return true;
}

/** Counts the findings of a rule now and with `value` as its limit; `null` if that failed. */
export async function previewLimit(
  project: number,
  id: string,
  value: number,
): Promise<LimitPreview | { failure: ErrorCode | null }> {
  try {
    return await runCommand<LimitPreview>(COMMAND.preview, { project, id, value });
  } catch (error) {
    return { failure: codeOf(error) };
  }
}

/** Forgets the rules of all projects. */
export function resetRuleSettings(): void {
  setLoaded(null);
  setLoadFailure(undefined);
  setSaveFailure(undefined);
}
