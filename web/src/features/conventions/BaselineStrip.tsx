import { createSignal, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { BaselineDialog } from "./BaselineDialog";
import { BaselineEntriesDialog } from "./BaselineEntriesDialog";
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

/** The button that opens the entries of the baseline; off, with the reason, for a project without a
 * folder, while a check runs and while the baseline has no entries. */
function EntriesButton(props: { reason: MessageKey | null; empty: boolean; onClick: () => void }) {
  const why = (): MessageKey =>
    props.reason ??
    (props.empty ? I18N_KEYS.CONVENTIONS_BASELINE_NONE : I18N_KEYS.CONVENTIONS_ENTRIES_OPEN_HINT);
  return (
    <Button
      small
      disabled={props.reason !== null || props.empty}
      title={t(why())}
      onClick={props.onClick}
    >
      {t(I18N_KEYS.CONVENTIONS_ENTRIES_OPEN)}
    </Button>
  );
}

/** A flag and the way to set it. */
type Flag = readonly [boolean, (open: boolean) => void];

/** The two dialogs of the strip: the entries of the baseline and the update. */
function Dialogs(props: { project: number; answer: ConventionsOut; update: Flag; entries: Flag }) {
  return (
    <>
      <Show when={props.entries[0]}>
        <BaselineEntriesDialog
          project={props.project}
          answer={props.answer}
          onClose={() => props.entries[1](false)}
        />
      </Show>
      <Show when={props.update[0]}>
        <BaselineDialog
          project={props.project}
          answer={props.answer}
          onClose={() => props.update[1](false)}
        />
      </Show>
    </>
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
  const [entries, setEntries] = createSignal(false);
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
      <EntriesButton
        reason={reason()}
        empty={props.answer.baseline_entries === 0}
        onClick={() => setEntries(true)}
      />
      <Button
        small
        disabled={reason() !== null}
        title={t(reason() ?? I18N_KEYS.CONVENTIONS_BASELINE_UPDATE_HINT)}
        onClick={() => setOpen(true)}
      >
        {t(I18N_KEYS.CONVENTIONS_BASELINE_UPDATE)}
      </Button>
      <Dialogs
        project={props.project}
        answer={props.answer}
        update={[open(), setOpen]}
        entries={[entries(), setEntries]}
      />
    </div>
  );
}
