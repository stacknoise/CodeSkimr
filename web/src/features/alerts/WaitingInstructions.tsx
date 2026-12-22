import { Show } from "solid-js";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import styles from "./ReviewEntries.module.css";
import { hideDrawer } from "./store";
import { waitingInstructionCount } from "./waiting";

/** Opens the page of the instructions, where the proposals are decided, and closes the drawer. */
function openInstructions(): void {
  hideDrawer();
  navigate(INSTRUCTIONS_ROUTE.path);
}

/** The section of the message panel for instructions that wait for approval: one entry for the
 * project with the number, never the text of a proposal. Nothing is drawn without one. */
export function WaitingInstructions() {
  return (
    <Show when={waitingInstructionCount() > 0}>
      <section class={styles.section} aria-label={t(I18N_KEYS.WAITING_INSTRUCTIONS_SECTION)}>
        <h3 class={styles.heading}>{t(I18N_KEYS.WAITING_INSTRUCTIONS_SECTION)}</h3>
        <ul class={styles.list}>
          <li class={styles.entry} data-waiting-instructions="">
            <span class={cx(styles.dot, styles.running)} aria-hidden={true} />
            <div class={styles.text}>
              <b>{t(I18N_KEYS.WAITING_INSTRUCTIONS_SECTION)}</b>
              <p class={styles.line}>
                {t(I18N_KEYS.WAITING_INSTRUCTIONS_LINE, { count: waitingInstructionCount() })}
              </p>
            </div>
            <PrimaryButton small onClick={openInstructions}>
              {t(I18N_KEYS.WAITING_INSTRUCTIONS_OPEN)}
            </PrimaryButton>
          </li>
        </ul>
      </section>
    </Show>
  );
}
