import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ProjectRow } from "../projects/types";
import { FoldSection } from "./FoldSection";
import { Languages } from "./Languages";

/** The folded section "Performance" at the end of the tab "Scan" (ADR 0155, item 6): the languages
 * with their parse times. The pipeline has its own section under the percentage (ADR 0173). It
 * opens by itself while a scan runs and stays folded otherwise. */
export function ScanPerformance(props: { row: ProjectRow; running: boolean }) {
  return (
    <FoldSection
      title={t(I18N_KEYS.SCAN_PERFORMANCE_TITLE)}
      hint={t(I18N_KEYS.SCAN_PERFORMANCE_HINT)}
      wanted={props.running}
    >
      <Show when={props.row.languages.length > 0}>
        <Languages languages={props.row.languages} />
      </Show>
    </FoldSection>
  );
}
