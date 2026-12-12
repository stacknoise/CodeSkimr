// explorer-jump: a kept explanation opens its symbol in the explorer
import { Match, For, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { OUTPUT_PSEUDOCODE } from "./consts";
import { snippetParts } from "./parse";
import type { AnswerHit } from "./types";
import styles from "./QuickSearch.module.css";

/** The words of a snippet of the server as text, the words that were found marked. The snippet is
 * never put in as markup. */
export function Snippet(props: { text: string }) {
  return (
    <For each={snippetParts(props.text)}>
      {(part) => (
        <Show when={part.found} fallback={part.text}>
          <mark>{part.text}</mark>
        </Show>
      )}
    </For>
  );
}

/** Says whether the symbol changed since the answer: current, outdated, or not readable now. */
export function Currency(props: { outdated: boolean | null }) {
  return (
    <Switch>
      <Match when={props.outdated === null}>{t(I18N_KEYS.PALETTE_ANSWER_UNKNOWN)}</Match>
      <Match when={props.outdated}>{t(I18N_KEYS.PALETTE_ANSWER_OUTDATED)}</Match>
      <Match when={true}>{t(I18N_KEYS.PALETTE_ANSWER_CURRENT)}</Match>
    </Switch>
  );
}

/** What the answer is: explanation or pseudocode. */
export function outputLabel(answer: AnswerHit): string {
  return t(
    answer.output === OUTPUT_PSEUDOCODE
      ? I18N_KEYS.PALETTE_ANSWER_PSEUDOCODE
      : I18N_KEYS.PALETTE_ANSWER_EXPLANATION,
  );
}

/** The two chips of a line: the kind of the answer, and whether it is current. */
export function AnswerChips(props: { answer: AnswerHit }) {
  return (
    <>
      <Pill compact>{outputLabel(props.answer)}</Pill>
      <Pill compact tone={props.answer.outdated === true ? TONE.warn : TONE.neutral}>
        <Currency outdated={props.answer.outdated} />
      </Pill>
    </>
  );
}
