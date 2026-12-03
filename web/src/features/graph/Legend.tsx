import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { SHIELD } from "../annotations/consts";
import { Shield } from "../annotations/Marks";
import { Show } from "solid-js";
import styles from "./Legend.module.css";

/** The line of the legend for dashed lines: only if some dependency is probable only (mock 68 A). */
function ProbableKey(props: { count: number | undefined }) {
  return (
    <Show when={(props.count ?? 0) > 0}>
      <span>
        <i class={cx(styles.swatch, styles.probable)} /> {t(I18N_KEYS.GRAPH_LEGEND_PROBABLE)}
      </span>
    </Show>
  );
}

/** The legend and the totals below the map (mock 3). */
export function Legend(props: {
  layers: number;
  links: number;
  violations: number;
  /** Whether the map is the level "Modules", where an edge in a cycle is red as well. */
  cycles?: boolean;
  /** How many dependencies only probable references show; 0 hides the line of the legend. */
  probable?: number | undefined;
  /** Whether critical boxes are marked, so that the mark is explained. */
  critical: boolean;
}) {
  return (
    <div class={styles.legend}>
      <span>
        <i class={cx(styles.swatch, styles.out)} /> {t(I18N_KEYS.GRAPH_LEGEND_USES)}
      </span>
      <span>
        <i class={cx(styles.swatch, styles.in)} /> {t(I18N_KEYS.GRAPH_LEGEND_USED_BY)}
      </span>
      <span>
        <i class={cx(styles.swatch, styles.violation)} />{" "}
        {t(I18N_KEYS.GRAPH_LEGEND_VIOLATION, { count: props.violations })}
      </span>
      <span title={t(I18N_KEYS.GRAPH_LEGEND_WEAK_HINT)}>
        <i class={cx(styles.swatch, styles.weak)} /> {t(I18N_KEYS.GRAPH_LEGEND_WEAK)}
      </span>
      <ProbableKey count={props.probable} />
      <Show when={props.cycles}>
        <span title={t(I18N_KEYS.GRAPH_MODULES_BADGE_CYCLE_HINT)}>
          <i class={cx(styles.swatch, styles.cycle)} /> {t(I18N_KEYS.GRAPH_MODULES_LEGEND_CYCLE)}
        </span>
      </Show>
      <Show when={props.critical}>
        <span class={styles.critical}>
          <Shield size={SHIELD.tree} /> {t(I18N_KEYS.GRAPH_LEGEND_CRITICAL)}
        </span>
      </Show>
      <span class={styles.total}>
        {t(I18N_KEYS.GRAPH_SUMMARY, { nodes: props.layers, edges: props.links })}
      </span>
    </div>
  );
}
