import { createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Failure } from "../explorer/failure";
import { MarkdownView } from "./MarkdownView";
import { clearChoice } from "./state";
import { deleteInstruction } from "./store";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";

/** The button "Delete" with its question in the same place: deleting is final and asks first. */
export function DeleteButton(props: {
  project: number;
  row: Instruction;
  onFailed: (f: Failure) => void;
}) {
  const [asking, setAsking] = createSignal(false);
  const run = async () => {
    setAsking(false);
    const failure = await deleteInstruction(props.project, props.row.id);
    if (failure === null) {
      clearChoice();
    } else {
      props.onFailed(failure);
    }
  };
  return (
    <Show
      when={asking()}
      fallback={
        <button type="button" class={styles.danger} onClick={() => setAsking(true)}>
          {t(I18N_KEYS.INSTR_DELETE)}
        </button>
      }
    >
      <span role="alert" class={styles.ask}>
        {t(I18N_KEYS.INSTR_DELETE_ASK, { title: props.row.title })}
      </span>
      <button type="button" class={styles.dangerFilled} onClick={() => void run()}>
        {t(I18N_KEYS.INSTR_DELETE_YES)}
      </button>
      <button type="button" class={styles.secondary} onClick={() => setAsking(false)}>
        {t(I18N_KEYS.INSTR_DELETE_NO)}
      </button>
    </Show>
  );
}

/** The tab "Read" of the popup: the open proposals for the section, and its text drawn from its
 * Markdown. */
export function Reading(props: { row: Instruction }) {
  return (
    <>
      <Show when={props.row.proposals > 0}>
        <p class={styles.meta} role="status">
          {t(I18N_KEYS.INSTR_PROPOSALS_OPEN, { count: props.row.proposals })}
        </p>
      </Show>
      <MarkdownView text={props.row.text ?? ""} />
    </>
  );
}
