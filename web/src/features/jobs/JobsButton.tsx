import { ARIA_POPUP } from "../../shared/ui/consts";
import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { Icon } from "../../shared/ui/Icon";
import { ICON_BUSY, ICON_CLOCK, ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { BareButton } from "../../shared/ui/Button";
import { BADGE_FAILED, BADGE_MAX, BADGE_OVER, JOBS_BUTTON_ID, JOBS_PANEL_ID } from "./consts";
import { hideJobs, jobsShown, openJobs, showJobs, unseenFailure } from "./store";
import styles from "./JobsButton.module.css";

function toggle(): void {
  if (jobsShown()) {
    hideJobs();
  } else {
    showJobs();
  }
}

/** What the badge says: the number of open jobs, `!` when only a failure is to be seen, and
 * nothing when all is quiet. */
function badge(count: number, failed: boolean): string | null {
  if (count > 0) {
    return count > BADGE_MAX ? BADGE_OVER : String(count);
  }
  return failed ? BADGE_FAILED : null;
}

/** The button of the top bar that opens the panel of the background processes (mock
 * `hintergrund-kopfzeile`): the symbol turns while something runs and shows how many things do; a
 * failure colours the number red until the panel was opened. All quiet, it has no number. */
export function JobsButton() {
  const count = () => openJobs().length;
  const label = () => {
    if (count() === 0 && !unseenFailure()) {
      return t(I18N_KEYS.JOBS_BUTTON_NONE);
    }
    return t(unseenFailure() ? I18N_KEYS.JOBS_BUTTON_FAILED : I18N_KEYS.JOBS_BUTTON_LABEL, {
      count: count(),
    });
  };
  return (
    <BareButton
      id={JOBS_BUTTON_ID}
      class={cx(styles.button, jobsShown() && styles.on)}
      aria-label={label()}
      title={t(I18N_KEYS.JOBS_TITLE)}
      aria-haspopup={ARIA_POPUP.dialog}
      aria-expanded={jobsShown()}
      aria-controls={JOBS_PANEL_ID}
      onClick={toggle}
    >
      <span class={cx(styles.symbol, count() > 0 && styles.turning)}>
        <Icon name={count() > 0 ? ICON_BUSY : ICON_CLOCK} size={ICON_SIZE_MEDIUM} />
      </span>
      <Show when={badge(count(), unseenFailure())}>
        {(text) => <b class={cx(styles.count, unseenFailure() && styles.failed)}>{text()}</b>}
      </Show>
    </BareButton>
  );
}
