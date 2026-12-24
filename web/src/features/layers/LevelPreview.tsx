import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PX } from "./consts";
import { levelRows } from "./draft";
import type { LayerEntry } from "./types";
import styles from "./LevelPreview.module.css";

/** The layers of the draft as the pictures will show them: one line per row, the layers of a row
 * side by side, the side lane as a column beside them (ADR 0280). */
export function LevelPreview(props: { layers: readonly LayerEntry[]; width: number }) {
  const grouped = () => levelRows(props.layers);
  return (
    <section
      class={styles.preview}
      style={{ width: `${props.width}${PX}` }}
      aria-label={t(I18N_KEYS.LAYERS_PREVIEW_TITLE)}
    >
      <h2>{t(I18N_KEYS.LAYERS_PREVIEW_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.LAYERS_PREVIEW_NOTE)}</p>
      <Show
        when={props.layers.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LAYERS_PREVIEW_EMPTY)}</p>}
      >
        <div class={styles.picture}>
          <ol class={styles.rows}>
            <For each={grouped().rows}>
              {(row) => (
                <li class={styles.row}>
                  <div class={styles.boxes}>
                    <For each={row.names}>{(name) => <span class={styles.box}>{name}</span>}</For>
                  </div>
                  <span class={styles.rowName}>
                    {t(I18N_KEYS.LAYERS_PREVIEW_ROW, { number: row.number })}
                  </span>
                </li>
              )}
            </For>
          </ol>
          <Show when={grouped().side.length > 0}>
            <div class={styles.lane}>
              <span class={styles.laneName}>{t(I18N_KEYS.LAYERS_PREVIEW_SIDE)}</span>
              <For each={grouped().side}>{(name) => <span class={styles.box}>{name}</span>}</For>
            </div>
          </Show>
        </div>
      </Show>
    </section>
  );
}
