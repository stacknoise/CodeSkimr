import { createSignal, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { BaselineDialog } from "./BaselineDialog";
import { conventionsRunning, setShowKnown, showKnown } from "./conventions";
import type { ConventionsOut } from "./types";
import styles from "./BaselineStrip.module.css";

/** The switch that lists the known findings in the table; off while there are none. */
function KnownSwitch(props: { known: number }) {
  return (
    <label class={styles.switchLabel}>
      <input
        type="checkbox"
        role="switch"
        class={styles.switch}
        checked={showKnown()}
        disabled={props.known === 0}
        onChange={(event) => setShowKnown(event.currentTarget.checked)}
      />
      {t(I18N_KEYS.CONVENTIONS_BASELINE_SHOW_KNOWN)}
    </label>
  );
}

/** The strip above the findings (mock 65, variant A, ADR 0142): how many known findings the
 * baseline hides, the switch that lists them, and the button that writes the baseline. The button
 * is off, with the reason as tooltip, for a project without a folder and while a check runs. */
export function BaselineStrip(props: {
  project: number;
  answer: ConventionsOut;
  blocked: MessageKey | null;
}) {
  const [open, setOpen] = createSignal(false);
  const reason = (): MessageKey | null =>
    props.blocked ?? (conventionsRunning() ? I18N_KEYS.CONVENTIONS_RUNNING : null);
  return (
    <div class={styles.strip}>
      <span class={styles.text}>
        {props.answer.known > 0
          ? t(I18N_KEYS.CONVENTIONS_BASELINE_KNOWN, { count: props.answer.known })
          : t(I18N_KEYS.CONVENTIONS_BASELINE_NONE)}
      </span>
      <span class={styles.spacer} />
      <KnownSwitch known={props.answer.known} />
      <Button
        small
        disabled={reason() !== null}
        title={t(reason() ?? I18N_KEYS.CONVENTIONS_BASELINE_UPDATE_HINT)}
        onClick={() => setOpen(true)}
      >
        {t(I18N_KEYS.CONVENTIONS_BASELINE_UPDATE)}
      </Button>
      <Show when={open()}>
        <BaselineDialog
          project={props.project}
          answer={props.answer}
          onClose={() => setOpen(false)}
        />
      </Show>
    </div>
  );
}
