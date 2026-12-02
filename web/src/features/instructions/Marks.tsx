import { Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { MARK_LENGTH, ORIGIN, STATUS, STATUS_LABELS } from "./consts";
import { when } from "./format";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";

/** The round mark with the first letter of a name and the name; a person's mark is blue, the mark
 * of an agent violet. The name of an agent is what its client says, so it carries that note. */
export function AuthorMark(props: { name: string; agent: boolean }) {
  const letter = () => props.name.slice(0, MARK_LENGTH).toUpperCase();
  return (
    <span class={styles.author} title={props.agent ? t(I18N_KEYS.INSTR_CLAIMED) : undefined}>
      <span class={props.agent ? styles.markAgent : styles.markPerson} aria-hidden="true">
        {letter()}
      </span>
      {props.name}
    </span>
  );
}

/** The author of the last change of an instruction. */
export function Author(props: { row: Instruction }) {
  return <AuthorMark name={props.row.author_name} agent={props.row.origin !== ORIGIN.person} />;
}

/** The state of an instruction as a pill: approved is green, a proposal amber. */
export function StatusPill(props: { row: Instruction }) {
  const label = () => STATUS_LABELS[props.row.status];
  return (
    <Show when={label()} fallback={props.row.status}>
      {(key) => (
        <Pill tone={props.row.status === STATUS.approved ? TONE.good : TONE.warn} compact>
          {t(key())}
        </Pill>
      )}
    </Show>
  );
}

/** The time of the last change in the language of the UI. */
export function Changed(props: { row: Instruction }) {
  return <>{when(props.row.updated, currentLanguage())}</>;
}
