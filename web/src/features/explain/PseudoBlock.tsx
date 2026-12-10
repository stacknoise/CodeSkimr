import { For } from "solid-js";
import syntax from "../../shared/code/Syntax.module.css";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { markedPseudo, markPseudo } from "./aiExplain";
import { PSEUDO_KEYWORDS } from "./consts";
import { pseudoRange } from "./link";
import type { PseudoLine } from "./types";
import styles from "./Explain.module.css";
import ai from "./Ai.module.css";

/** The leading blanks, the keyword the sentence starts with (if any) and the rest. The text comes
 * from the AI and is only ever shown as text, never as markup. */
export function splitKeyword(text: string): { indent: string; keyword: string; rest: string } {
  const indent = text.length - text.trimStart().length;
  const body = text.slice(indent);
  const lower = body.toLowerCase();
  const word = [...PSEUDO_KEYWORDS]
    .sort((a, b) => b.length - a.length)
    .find((known) => lower.startsWith(known) && !/\p{L}/u.test(body.charAt(known.length)));
  const end = word === undefined ? 0 : word.length;
  return { indent: text.slice(0, indent), keyword: body.slice(0, end), rest: body.slice(end) };
}

/** One line of the pseudocode. A line without a link says why in its tooltip. */
function Line(props: { entry: PseudoLine; index: number }) {
  const parts = () => splitKeyword(props.entry.text);
  const linked = () => pseudoRange(props.entry) !== null;
  return (
    <div
      class={cx(
        styles.line,
        markedPseudo() === props.index && styles.lineOn,
        !linked() && ai.unlinked,
      )}
      title={linked() ? undefined : t(I18N_KEYS.EXPLAIN_AI_PSEUDO_UNLINKED)}
      onClick={() => markPseudo(linked() ? props.index : null)}
    >
      <span class={styles.text}>
        {parts().indent}
        <span class={syntax.keyword}>{parts().keyword}</span>
        {parts().rest}
      </span>
    </div>
  );
}

/** The pseudocode of the AI as a block of code, linked with the lines of the code. */
export function PseudoBlock(props: { entries: readonly PseudoLine[]; name: string }) {
  return (
    <>
      <div
        class={cx(styles.code, ai.pseudo)}
        role="group"
        aria-label={t(I18N_KEYS.EXPLAIN_AI_PSEUDO_LABEL, { name: props.name })}
      >
        <For each={props.entries}>{(entry, index) => <Line entry={entry} index={index()} />}</For>
      </div>
      <p class={styles.note}>{t(I18N_KEYS.EXPLAIN_AI_PSEUDO_NOTE)}</p>
    </>
  );
}
