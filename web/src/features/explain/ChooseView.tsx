import { ESCAPE_KEY } from "../../shared/keys/consts";
import { For, onMount, Show } from "solid-js";
import { type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { cx } from "../../shared/ui/cx";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { BareButton, Button } from "../../shared/ui/Button";
import { MOVE_KEYS, RADIO_ROLE, RADIO_SELECTOR, TITLE_ID, type View, VIEW } from "./consts";
import { aiStatus, loadAiStatus } from "./aiSetup";
import { chooseView, explainView, flowOff, setChoosingView } from "./explain";
import { openAiSettings } from "./setup";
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
    text: I18N_KEYS.EXPLAIN_OPTION_AI,
    off: null,
    badge: I18N_KEYS.EXPLAIN_OPTION_AI_BADGE,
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

/** Why an option cannot be chosen now, `null` if it can. The AI explanation needs its setup. */
function offOf(option: Option): MessageKey | null {
  if (option.id === VIEW.flow && flowOff()) {
    return I18N_KEYS.EXPLAIN_FLOW_OFF;
  }
  if (option.id === VIEW.ai && aiStatus()?.ready !== true) {
    return I18N_KEYS.EXPLAIN_OPTION_AI_OFF_SETUP;
  }
  return option.off;
}

/** One radio button of the dialog. */
function OptionButton(props: { option: (typeof OPTIONS)[number]; onDone: () => void }) {
  const option = props.option;
  const off = () => offOf(option);
  return (
    <BareButton
      role={RADIO_ROLE}
      aria-checked={explainView() === option.id}
      aria-disabled={off() !== null ? true : undefined}
      title={off() === null ? undefined : t(off() as MessageKey)}
      class={cx(
        styles.option,
        explainView() === option.id && styles.optionOn,
        off() !== null && styles.optionOff,
      )}
      onClick={() => {
        if (off() === null) {
          chooseView(option.id);
          props.onDone();
        }
      }}
    >
      <span class={styles.optionName}>
        {t(option.name)}
        {option.badge === null ? null : <span class={styles.badge}>{t(option.badge)}</span>}
      </span>
      <span class={styles.dim}>{t(option.text ?? off() ?? option.name)}</span>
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

/** The buttons under the options: the way to the setup of the AI, and "Close". */
function Foot(props: { onDone: () => void; closeRef: (element: HTMLButtonElement) => void }) {
  return (
    <div class={styles.dialogFoot}>
      <Show when={aiStatus()?.ready !== true}>
        <Button
          onClick={() => {
            props.onDone();
            openAiSettings();
          }}
        >
          {t(I18N_KEYS.EXPLAIN_OPTION_AI_SETUP)}
        </Button>
      </Show>
      <Button ref={props.closeRef} onClick={props.onDone}>
        {t(I18N_KEYS.EXPLAIN_DIALOG_CLOSE)}
      </Button>
    </div>
  );
}

/** The dialog "Choose view" (mock 53d): the views as radio buttons; one that cannot be used yet is
 * greyed out and its tooltip says why. */
export function ChooseView() {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  const done = () => setChoosingView(false);
  onMount(() => void loadAiStatus());
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === ESCAPE_KEY) {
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
      <Foot onDone={done} closeRef={(el) => (close = el)} />
    </Modal>
  );
}
