import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { CYCLE_JOIN } from "./consts";
import { shortLabel } from "./QualifiedName";
import type { ModuleEdge } from "./types";
import styles from "./ModulesPanel.module.css";

/** One dependency of a ring with its number of places; `lead` is a word in front of it. */
export function CycleEdgeLine(props: { edge: ModuleEdge; lead?: string | undefined }) {
  return (
    <div class={styles.detail}>
      <Show when={props.lead}>
        <span class={styles.lead}>{props.lead}</span>
      </Show>
      {t(I18N_KEYS.GRAPH_MODULES_CYCLE_EDGE, {
        from: shortLabel(props.edge.from),
        to: shortLabel(props.edge.to),
        count: props.edge.count,
      })}
    </div>
  );
}

/** The modules of a ring in a line and the listed dependencies of it, with `lead` in front of each
 * (a ring of the list of possible cycles leads with the word that says how it arises). */
export function RingLines(props: {
  modules: string[];
  edges: ModuleEdge[];
  lead?: string | undefined;
}) {
  return (
    <>
      <div class={styles.mono}>{props.modules.map(shortLabel).join(CYCLE_JOIN)}</div>
      <For each={props.edges}>{(edge) => <CycleEdgeLine edge={edge} lead={props.lead} />}</For>
    </>
  );
}
