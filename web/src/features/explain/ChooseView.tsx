import { For } from "solid-js";
import { type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { cx } from "../../shared/ui/cx";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { BareButton, Button } from "../../shared/ui/Button";
import {
  CLOSE_KEY,
  MOVE_KEYS,
  RADIO_ROLE,
  RADIO_SELECTOR,
  TITLE_ID,
  type View,
  VIEW,
} from "./consts";
import { chooseView, explainView, setChoosingView } from "./explain";
import styles from "./Explain.module.css";

/** One view the dialog offers: its name, what it is, and why it cannot be chosen yet. */
interface Option {
  id: View;
  name: MessageKey;
  text: MessageKey | null;
  off: MessageKey | null;
  badge: MessageKey | null;
}

const OPTIONS: readonly Option[] = [
  {
    id: VIEW.flow,
    name: I18N_KEYS.EXPLAIN_VIEW_FLOW,
    text: I18N_KEYS.EXPLAIN_OPTION_FLOW,
    off: null,
    badge: I18N_KEYS.EXPLAIN_OPTION_FLOW_BADGE,
  },
  {
    id: VIEW.pseudo,
    name: I18N_KEYS.EXPLAIN_VIEW_PSEUDO,
    text: null,
    off: I18N_KEYS.EXPLAIN_OPTION_PSEUDO_OFF,
    badge: null,
  },
  {
    id: VIEW.ai,
    name: I18N_KEYS.EXPLAIN_VIEW_AI,
    text: null,
    off: I18N_KEYS.EXPLAIN_OPTION_AI_OFF,
    badge: null,
  },
];

/** The arrow keys move the focus to the next or previous option that can be chosen. */
function moveAmongOptions(event: KeyboardEvent & { currentTarget: HTMLElement }): void {
  const step = MOVE_KEYS[event.key];
  if (step === undefined) {
    return;
  }
  event.preventDefault();
  const radios = [...event.currentTarget.querySelectorAll<HTMLElement>(RADIO_SELECTOR)];
  const at = radios.findIndex((radio) => radio === document.activeElement);
  radios[(at + step + radios.length) % radios.length]?.focus();
}

/** One radio button of the dialog. */
function OptionButton(props: { option: (typeof OPTIONS)[number]; onDone: () => void }) {
  const option = props.option;
  return (
    <BareButton
      role={RADIO_ROLE}
      aria-checked={explainView() === option.id}
      aria-disabled={option.off !== null ? true : undefined}
      title={option.off === null ? undefined : t(option.off)}
      class={cx(
        styles.option,
        explainView() === option.id && styles.optionOn,
        option.off !== null && styles.optionOff,
      )}
      onClick={() => {
        if (option.off === null) {
          chooseView(option.id);
          props.onDone();
        }
      }}
    >
      <span class={styles.optionName}>
        {t(option.name)}
        {option.badge === null ? null : <span class={styles.badge}>{t(option.badge)}</span>}
      </span>
      <span class={styles.dim}>{t(option.text ?? option.off ?? option.name)}</span>
    </BareButton>
  );
}

/** The radio group of the views. */
function Options(props: { onDone: () => void }) {
  return (
    <div
      role="radiogroup"
      aria-labelledby={TITLE_ID}
      class={styles.options}
      onKeyDown={moveAmongOptions}
    >
      <For each={OPTIONS}>{(option) => <OptionButton option={option} onDone={props.onDone} />}</For>
    </div>
  );
}

/** The dialog "Choose view" (mock 53d): the views as radio buttons; one that cannot be used yet is
 * greyed out and its tooltip says why. */
export function ChooseView() {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  const done = () => setChoosingView(false);
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CLOSE_KEY) {
      done();
    }
  });
  useDialogFocus(
    () => dialog,
    () => close,
  );
  return (
    <Modal
      labelledBy={TITLE_ID}
      onClose={done}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <h2 id={TITLE_ID} class={styles.dialogTitle}>
        {t(I18N_KEYS.EXPLAIN_DIALOG_TITLE)}
      </h2>
      <p class={styles.dim}>{t(I18N_KEYS.EXPLAIN_DIALOG_SUB)}</p>
      <Options onDone={done} />
      <div class={styles.dialogFoot}>
        <Button ref={(el) => (close = el)} onClick={done}>
          {t(I18N_KEYS.EXPLAIN_DIALOG_CLOSE)}
        </Button>
      </div>
    </Modal>
  );
}
