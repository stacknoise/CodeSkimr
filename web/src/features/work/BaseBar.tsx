import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { BASE } from "./consts";
import { changesBase, markSeen, markedSeen, showBase } from "./page";
import styles from "./WorkScreen.module.css";

/** What the changes are held against (the fork point or the last look) and the button that marks
 * the newest state as seen. */
export function BaseBar() {
  return (
    <div class={styles.tabs}>
      <ToggleGroup
        label={t(I18N_KEYS.WORK_SINCE_LABEL)}
        options={[
          { id: BASE.fork, text: t(I18N_KEYS.WORK_SINCE_FORK) },
          { id: BASE.since, text: t(I18N_KEYS.WORK_SINCE_LAST) },
        ]}
        value={changesBase()}
        onChange={showBase}
      />
      <Button onClick={() => void markSeen()}>{t(I18N_KEYS.WORK_SINCE_MARK)}</Button>
      <Show when={markedSeen() !== null}>
        <p class={styles.sub} role="status">
          {t(
            markedSeen() === true ? I18N_KEYS.WORK_SINCE_MARKED : I18N_KEYS.WORK_SINCE_MARK_FAILED,
          )}
        </p>
      </Show>
    </div>
  );
}
