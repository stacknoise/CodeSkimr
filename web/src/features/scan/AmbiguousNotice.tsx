import { createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { busyReason } from "../projects/busy";
import type { ProjectRow } from "../projects/types";
import { AmbiguousDialog } from "./AmbiguousDialog";
import { AMBIGUOUS_WARNING } from "./consts";
import styles from "./SyntaxNotice.module.css";

/** How many places the newest scan counted as ambiguous (`RES-301`). */
function ambiguousCount(row: ProjectRow): number {
  return row.warnings?.find((warning) => warning.code === AMBIGUOUS_WARNING)?.count ?? 0;
}

/** Why the list cannot be opened now: a scan of the project runs. */
function offReason(row: ProjectRow): string | undefined {
  return row.running ? t(I18N_KEYS.SCAN_BUSY_REASON) : busyReason(row.id);
}

/** One line under the result of a scan that counted places which match several symbols (`RES-301`,
 * issue #1916), with the button that opens the list of them. Nothing if there is none. */
export function AmbiguousNotice(props: { row: ProjectRow }) {
  const [open, setOpen] = createSignal(false);
  const count = () => ambiguousCount(props.row);
  return (
    <Show when={count() > 0}>
      <div class={styles.notice} role="status">
        <span class={styles.mark} aria-hidden="true">
          !
        </span>
        <span>{t(I18N_KEYS.SCAN_AMBIGUOUS_NOTICE, { count: count() })}</span>
        <Button
          onClick={() => setOpen(true)}
          disabled={props.row.running}
          title={offReason(props.row)}
        >
          {t(I18N_KEYS.SCAN_AMBIGUOUS_LINK)}
        </Button>
      </div>
      <Show when={open()}>
        <AmbiguousDialog project={props.row.id} onClose={() => setOpen(false)} />
      </Show>
    </Show>
  );
}
