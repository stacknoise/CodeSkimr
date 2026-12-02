import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ProjectRow } from "../projects/types";
import { FoldSection } from "./FoldSection";
import { Languages } from "./Languages";
import { Pipeline } from "./Pipeline";
import type { Run } from "./types";

/** The folded section "Performance" at the end of the tab "Scan" (ADR 0155, item 6): the pipeline
 * of the newest scan, the languages and their parse times. It opens by itself while a scan runs, so
 * the steps can be followed, and stays folded otherwise. */
export function ScanPerformance(props: {
  row: ProjectRow;
  run: Run | undefined;
  running: boolean;
}) {
  return (
    <FoldSection
      title={t(I18N_KEYS.SCAN_PERFORMANCE_TITLE)}
      hint={t(I18N_KEYS.SCAN_PERFORMANCE_HINT)}
      wanted={props.running}
    >
      <Show when={props.run}>{(current) => <Pipeline run={current()} />}</Show>
      <Show when={props.row.languages.length > 0}>
        <Languages languages={props.row.languages} />
      </Show>
    </FoldSection>
  );
}
