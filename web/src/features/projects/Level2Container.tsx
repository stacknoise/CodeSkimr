import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { CONTAINER_ENGINE_TEXT } from "./consts";
import type { Level2Status } from "./types";
import styles from "./Level2Container.module.css";

/** The words of the engine the owner chose, or that none is chosen. */
function engineText(status: Level2Status) {
  const engine = status.container_engine;
  return engine === null
    ? I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE_NONE
    : CONTAINER_ENGINE_TEXT[engine];
}

/** The container choice of a project: which engine runs level 2, and whether a root daemon is
 * released. Both are shown only. The owner gives them in a terminal (ADR 0138), so the controls are
 * greyed out and their tooltip names the command (the rule of Anton, 27.11.: what the console can,
 * the page shows, and what concerns security stays greyed out). */
export function Level2Container(props: { project: number; status: Level2Status }) {
  const id = () => String(props.project);
  return (
    <div class={styles.box} role="group" aria-label={t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_TITLE)}>
      <strong>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_TITLE)}</strong>
      <div class={styles.row}>
        <span class={styles.label}>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE)}</span>
        <span class={styles.value}>{t(engineText(props.status))}</span>
        <Button
          small
          disabled
          title={t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE_TIP, { id: id() })}
        >
          {t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_CHANGE)}
        </Button>
      </div>
      <div class={styles.row}>
        <span class={styles.label}>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ROOT)}</span>
        <span class={styles.value}>
          {t(
            props.status.root_release
              ? I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ROOT_RELEASED
              : I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ROOT_REFUSED,
          )}
        </span>
        <Button
          small
          disabled
          title={t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ROOT_TIP, { id: id() })}
        >
          {t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_CHANGE)}
        </Button>
      </div>
    </div>
  );
}
