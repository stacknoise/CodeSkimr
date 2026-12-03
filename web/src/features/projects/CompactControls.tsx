import { Show } from "solid-js";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Button } from "../../shared/ui/Button";
import { type Compact, type CompactState, worthShrinking } from "./compact";
import { COMPACT_PHASE } from "./consts";
import { size } from "./format";
import type { DatabaseSizesAnswer } from "./types";
import styles from "./DatabaseSizesDialog.module.css";

/** The button that shrinks the file; it says why it is off when it is. */
export function CompactButton(props: {
  sizes: DatabaseSizesAnswer | undefined;
  running: boolean;
  compact: Compact;
}) {
  /** Why shrinking is off, or `undefined` if it is possible. */
  const reason = () => {
    if (props.running) return t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACT_RUNNING);
    if (props.compact.state().phase === COMPACT_PHASE.running || props.sizes === undefined) {
      return "";
    }
    return worthShrinking(props.sizes) ? undefined : t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACT_LITTLE);
  };
  return (
    <Button
      disabled={reason() !== undefined}
      title={reason() ?? t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACT_HINT)}
      onClick={props.compact.run}
    >
      {t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACT)}
    </Button>
  );
}

/** The sizes after shrinking or the failure with its code; nothing before or while it runs. */
function outcome(current: CompactState) {
  if (current.phase === COMPACT_PHASE.done) {
    return (
      <p class={styles.note} role="status">
        {t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACTED, {
          before: size(current.answer.before_bytes, currentLanguage()),
          after: size(current.answer.after_bytes, currentLanguage()),
        })}
      </p>
    );
  }
  if (current.phase !== COMPACT_PHASE.failed) return null;
  const { code } = current.failure;
  return (
    <NoticeBox
      alert
      text={code === null ? t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACT_FAILED) : errorText(code)}
      code={code}
    />
  );
}

/** What came of shrinking the file: the bar while it runs, the sizes or the failure with its code. */
export function CompactStatus(props: { state: CompactState }) {
  return (
    <>
      <Show when={props.state.phase === COMPACT_PHASE.running}>
        <div class={styles.busy} role="status">
          <span class={styles.indeterminate} aria-hidden="true" />
          {t(I18N_KEYS.PROJECTS_DB_SIZES_COMPACTING)}
        </div>
      </Show>
      {outcome(props.state)}
    </>
  );
}
