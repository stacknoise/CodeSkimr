import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { RISK_PILL } from "./consts";

/** The text of a level of attention; an unknown level reads as routine. */
export function levelLabel(level: string): MessageKey {
  return RISK_PILL[level]?.label ?? I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE;
}

/** The pill of a level of attention, or nothing where the level is not known (yet). */
export function LevelPill(props: { level: string | undefined; hint?: string | undefined }) {
  return (
    <Show when={props.level}>
      {(level) => (
        <span title={props.hint}>
          <Pill tone={RISK_PILL[level()]?.tone ?? TONE.neutral}>{t(levelLabel(level()))}</Pill>
        </span>
      )}
    </Show>
  );
}
