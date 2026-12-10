import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { SHIELD } from "../annotations/consts";
import { Shield } from "../annotations/Marks";
import { Show } from "solid-js";
import type { HiddenLines } from "../../shared/legend/hiddenLines";
import { LegendKey } from "../../shared/legend/LegendKey";
import { EDGE, PROBABLE_KIND } from "./consts";
import styles from "./Legend.module.css";

/** An entry of the legend: the sample and the text switch the line type on and off (ADR 0172). */
function Key(props: {
  lines: HiddenLines;
  kind: string;
  look: string | undefined;
  title?: string;
  children: string;
}) {
  return (
    <LegendKey
      hidden={props.lines.isHidden(props.kind)}
      onToggle={() => props.lines.toggle(props.kind)}
      title={props.title}
      sample={<i class={cx(styles.swatch, props.look)} />}
    >
      {props.children}
    </LegendKey>
  );
}

/** The line of the legend for dashed lines: only if some dependency is probable only (mock 68 A). */
function ProbableKey(props: { count: number | undefined; lines: HiddenLines }) {
  return (
    <Show when={(props.count ?? 0) > 0}>
      <Key lines={props.lines} kind={PROBABLE_KIND} look={styles.probable}>
        {t(I18N_KEYS.GRAPH_LEGEND_PROBABLE)}
      </Key>
    </Show>
  );
}

/** The entries that switch a line type: the directions, the violations, the other and the probable lines and the cycles. */
function EdgeKeys(props: {
  lines: HiddenLines;
  violations: number;
  probable: number | undefined;
  cycles: boolean | undefined;
}) {
  return (
    <>
      <Key lines={props.lines} kind={EDGE.out} look={styles.out}>
        {t(I18N_KEYS.GRAPH_LEGEND_USES)}
      </Key>
      <Key lines={props.lines} kind={EDGE.in} look={styles.in}>
        {t(I18N_KEYS.GRAPH_LEGEND_USED_BY)}
      </Key>
      <Key lines={props.lines} kind={EDGE.violation} look={styles.violation}>
        {t(I18N_KEYS.GRAPH_LEGEND_VIOLATION, { count: props.violations })}
      </Key>
      <Key
        lines={props.lines}
        kind={EDGE.weak}
        look={styles.weak}
        title={t(I18N_KEYS.GRAPH_LEGEND_WEAK_HINT)}
      >
        {t(I18N_KEYS.GRAPH_LEGEND_WEAK)}
      </Key>
      <ProbableKey count={props.probable} lines={props.lines} />
      <Show when={props.cycles}>
        <Key
          lines={props.lines}
          kind={EDGE.cycle}
          look={styles.cycle}
          title={t(I18N_KEYS.GRAPH_MODULES_BADGE_CYCLE_HINT)}
        >
          {t(I18N_KEYS.GRAPH_MODULES_LEGEND_CYCLE)}
        </Key>
      </Show>
    </>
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
  /** The line types that are hidden; the entries of the legend switch them. */
  lines: HiddenLines;
}) {
  return (
    <div class={styles.legend}>
      <EdgeKeys
        lines={props.lines}
        violations={props.violations}
        probable={props.probable}
        cycles={props.cycles}
      />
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
