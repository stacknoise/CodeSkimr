import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { VISIBLE_POSSIBLE_CYCLES } from "./consts";
import { graphData, graphDepth } from "./graph";
import { createPossibleCycles, possibleCyclesShown } from "./possibleCyclesState";
import { RingLines } from "./CycleEdgeLine";
import type { ModulesInfo, PossibleCycle } from "./types";
import styles from "./ModulesPanel.module.css";

/** One possible ring and the dependencies that only probable references show. */
function PossibleRing(props: { cycle: PossibleCycle }) {
  return (
    <div class={styles.possibleItem}>
      <RingLines
        modules={props.cycle.modules}
        edges={props.cycle.unsure}
        lead={t(I18N_KEYS.GRAPH_POSSIBLE_VIA)}
      />
      <span class={styles.possibleMark}>{t(I18N_KEYS.GRAPH_POSSIBLE_MARK)}</span>
    </div>
  );
}

/** The list under the cycles of the level "Modules": the rings that exist only if probable
 * references count (mock 161 A). A dashed box and the mark "not counted" set it apart; the switch
 * of the toolbar hides it, and without possible cycles there is no box. */
export function PossibleCycles(props: { project: number; info: ModulesInfo }) {
  const [found] = createPossibleCycles(() => ({
    project: props.project,
    depth: graphDepth(),
    snapshot: graphData()?.snapshot ?? null,
  }));
  return (
    <Show when={possibleCyclesShown() && (found() ?? []).length > 0}>
      <section class={styles.possible} aria-label={t(I18N_KEYS.GRAPH_POSSIBLE_TITLE)}>
        <div class={styles.possibleHead}>
          <h3>{t(I18N_KEYS.GRAPH_POSSIBLE_TITLE)}</h3>
          <span class={styles.possibleBadge}>{t(I18N_KEYS.GRAPH_POSSIBLE_BADGE)}</span>
        </div>
        <p class={styles.detail}>{t(I18N_KEYS.GRAPH_POSSIBLE_NOTE)}</p>
        <For each={(found() ?? []).slice(0, VISIBLE_POSSIBLE_CYCLES)}>
          {(cycle) => <PossibleRing cycle={cycle} />}
        </For>
        <Show when={(found() ?? []).length > VISIBLE_POSSIBLE_CYCLES}>
          <p class={styles.detail}>
            {t(I18N_KEYS.GRAPH_POSSIBLE_MORE, {
              count: (found() ?? []).length - VISIBLE_POSSIBLE_CYCLES,
            })}
          </p>
        </Show>
      </section>
    </Show>
  );
}
