import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PROBLEM_MISSING } from "../scan/consts";
import type { SyntaxProblem } from "../scan/types";

/** What the parser expected or met at a problem, in the language of the screen. */
export function problemText(problem: SyntaxProblem): string {
  const key =
    problem.kind === PROBLEM_MISSING
      ? I18N_KEYS.SCAN_SYNTAX_PROBLEM_MISSING
      : I18N_KEYS.SCAN_SYNTAX_PROBLEM_UNEXPECTED;
  return t(key, { detail: problem.detail });
}
