import { createSignal, Show } from "solid-js";
import { CHIP_SEPARATOR } from "../../app/consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Failure } from "../explorer/failure";
import { STATUS } from "./consts";
import { whenLong } from "./format";
import { Author, StatusPill } from "./Marks";
import { MarkdownView } from "./MarkdownView";
import { Problem } from "./Problem";
import { ScopeLink } from "./Scope";
import { clearChoice, showOrigin, startEditing } from "./state";
import { deleteInstruction } from "./store";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";

/** The button "Delete" with its question in the same place: deleting is final and asks first. */
function DeleteButton(props: {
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

/** The buttons of the panel: edit, origin and delete. A proposal cannot be edited here: it is
 * reviewed first, and the review comes later, so the button is off and says why. */
function Actions(props: { project: number; row: Instruction; onFailed: (f: Failure) => void }) {
  const proposed = () => props.row.status === STATUS.proposed;
  return (
    <div class={styles.actions}>
      <button
        type="button"
        class={styles.secondary}
        disabled={proposed()}
        title={proposed() ? t(I18N_KEYS.INSTR_EDIT_PROPOSED_HINT) : undefined}
        onClick={startEditing}
      >
        {t(I18N_KEYS.INSTR_EDIT)}
      </button>
      <button type="button" class={styles.secondary} onClick={showOrigin}>
        {t(I18N_KEYS.INSTR_ORIGIN)}
      </button>
      <DeleteButton project={props.project} row={props.row} onFailed={props.onFailed} />
    </div>
  );
}

/** The panel for reading one instruction (mock 56 a): title, what it applies to, status, author,
 * time, and the text drawn from its Markdown. */
export function Detail(props: { project: number; row: Instruction }) {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  return (
    <aside class={styles.detail} aria-label={props.row.title}>
      <div class={styles.detailHead}>
        <h2>{props.row.title}</h2>
        <Actions project={props.project} row={props.row} onFailed={setFailure} />
      </div>
      <p class={styles.meta}>
        {t(I18N_KEYS.INSTR_APPLIES_TO)} <ScopeLink scope={props.row.scope} />
        {CHIP_SEPARATOR}
        <StatusPill row={props.row} />
        {CHIP_SEPARATOR}
        <Author row={props.row} />
      </p>
      <p class={styles.meta}>
        {t(I18N_KEYS.INSTR_CHANGED_AT, { when: whenLong(props.row.updated, currentLanguage()) })}
      </p>
      <Show when={props.row.proposals > 0}>
        <p class={styles.meta} role="status">
          {t(I18N_KEYS.INSTR_PROPOSALS_OPEN, { count: props.row.proposals })}
        </p>
      </Show>
      <Show when={failure()}>{(failed) => <Problem failure={failed()} />}</Show>
      <MarkdownView text={props.row.text ?? ""} />
    </aside>
  );
}
