import { createSignal } from "solid-js";
import { COMPARE_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { failed, type Failure } from "../explorer/failure";
import { openSearchToPick } from "../search/search";
import { COMMAND } from "./consts";
import type { CompareAnswer, SideRef } from "./types";

interface Sides {
  left: SideRef;
  right: SideRef;
}

const [sides, setSides] = createSignal<Sides | null>(null);
const [result, setResult] = createSignal<CompareAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [ignore, setIgnore] = createSignal(false);

/** Counts the comparisons started; the answer of an earlier one is dropped. */
let sequence = 0;

/** The two sides that are compared, `null` until a comparison was asked for. */
export const comparedSides = sides;
/** The answer of the last comparison, `null` while there is none. */
export const comparison = result;
/** Whether a comparison is being read. */
export const comparing = busy;
/** Why the last comparison failed, `null` if it did not. */
export const comparisonFailure = failure;
/** Whether lines that differ only in white space count as equal. */
export const ignoreWhiteSpace = ignore;

/** Reads the comparison of the two sides again. */
async function load(): Promise<void> {
  const project = activeProject();
  const wanted = sides();
  sequence += 1;
  const mine = sequence;
  if (project === null || wanted === null) {
    return;
  }
  setBusy(true);
  setFailure(null);
  try {
    const answer = await runCommand<CompareAnswer>(COMMAND.compare, {
      project,
      left: wanted.left,
      right: wanted.right,
      ignore_whitespace: ignore(),
    });
    if (mine === sequence) {
      setResult(answer);
    }
  } catch (error) {
    if (mine === sequence) {
      setResult(null);
      setFailure(failed(error));
    }
  } finally {
    if (mine === sequence) {
      setBusy(false);
    }
  }
}

/** Shows the comparison of two sides: two symbols, or a symbol and a place of a finding. */
export function showComparison(left: SideRef, right: SideRef): void {
  setSides({ left, right });
  setResult(null);
  void load();
  navigate(COMPARE_ROUTE.path);
}

/** Puts the left side on the right and the right side on the left. */
export function swapSides(): void {
  const current = sides();
  if (current !== null) {
    setSides({ left: current.right, right: current.left });
    void load();
  }
}

/** Turns the white space of the lines on or off for the comparison. */
export function setIgnoreWhiteSpace(on: boolean): void {
  setIgnore(on);
  void load();
}

/** Opens the search to pick the symbol that is compared with `symbol`, then shows the comparison. */
export function pickSecond(symbol: { id: number; name: string }): void {
  openSearchToPick({
    title: t(I18N_KEYS.SYMBOLCOMPARE_PICK_TITLE, { name: symbol.name }),
    onPick: (hit) => showComparison({ symbol: symbol.id }, { symbol: hit.id }),
  });
}

/** Opens the search to replace the right side of the shown comparison. */
export function chooseOther(): void {
  const current = sides();
  const shown = result();
  if (current !== null && shown !== null) {
    const { left } = current;
    openSearchToPick({
      title: t(I18N_KEYS.SYMBOLCOMPARE_PICK_TITLE, { name: shown.left.name ?? shown.left.path }),
      onPick: (hit) => showComparison(left, { symbol: hit.id }),
    });
  }
}
