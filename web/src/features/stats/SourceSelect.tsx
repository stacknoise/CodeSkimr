import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { HOT_SOURCE_OPTIONS } from "./consts";
import type { HotSource } from "./types";

/** The choice between the Git history and the scans, shown only while `offered` (the project reads
 * its Git history). */
export function SourceSelect(props: {
  offered: boolean;
  value: HotSource;
  onChange: (source: HotSource) => void;
}) {
  return (
    <Show when={props.offered}>
      <ChoiceSelect
        label={t(I18N_KEYS.STATS_HOT_SOURCE_LABEL)}
        options={HOT_SOURCE_OPTIONS.map((option) => ({ id: option.id, text: t(option.label) }))}
        value={props.value}
        onChange={(id) => props.onChange(id as HotSource)}
      />
    </Show>
  );
}
