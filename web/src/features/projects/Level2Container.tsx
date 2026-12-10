import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { CopyCommand } from "./CopyCommand";
import {
  CONTAINER_ENGINE_COMMAND_PREFIX,
  CONTAINER_ENGINE_TEXT,
  CONTAINER_ROOT_COMMAND_PREFIX,
} from "./consts";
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
 * released. Both are shown only. The owner gives them in a terminal (ADR 0138), so instead of a
 * button that never works, each row copies its command, and a line says that the change is made
 * in the console only. */
export function Level2Container(props: { project: number; status: Level2Status }) {
  const id = () => String(props.project);
  return (
    <div class={styles.box} role="group" aria-label={t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_TITLE)}>
      <strong>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_TITLE)}</strong>
      <div class={styles.row}>
        <span class={styles.label}>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE)}</span>
        <span class={styles.value}>{t(engineText(props.status))}</span>
        <CopyCommand
          command={`${CONTAINER_ENGINE_COMMAND_PREFIX}${id()} `}
          label={I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_COPY}
          small
        />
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
        <CopyCommand
          command={`${CONTAINER_ROOT_COMMAND_PREFIX}${id()}`}
          label={I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_COPY}
          small
        />
      </div>
      <p class={styles.hint}>{t(I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_HINT)}</p>
    </div>
  );
}
