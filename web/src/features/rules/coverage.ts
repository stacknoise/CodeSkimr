import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { Judged } from "../../shared/certainty/judged";
import { COMMAND } from "./consts";
import type { CoverageOut } from "./types";

const [shares, setShares] = createSignal<Record<string, Judged>>({});
/** Counts the reads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** What each rule is about by the id of the rule: the certain references it judges and the presumed
 * ones it leaves out. Empty until the server has counted them. */
export const ruleShares = shares;

/** Reads the shares of the rules of a project. They come after the rules themselves, because the
 * count walks the references a second time; a failure only leaves the bars out. */
export async function loadCoverage(project: number, quiet = false): Promise<void> {
  const mine = ++latest;
  if (!quiet) {
    setShares({});
  }
  try {
    const read = await runCommand<CoverageOut>(COMMAND.coverage, { project });
    if (mine === latest) {
      setShares(
        Object.fromEntries(
          read.rules.map((rule) => [rule.id, { certain: rule.checked, presumed: rule.uncertain }]),
        ),
      );
    }
  } catch {
    // Without the numbers a rule shows no bar; the rules themselves are already on the screen.
  }
}

/** Forgets what was read, when the screen is left. */
export function resetCoverage(): void {
  latest += 1;
  setShares({});
}
