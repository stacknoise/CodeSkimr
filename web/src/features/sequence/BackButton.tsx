import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { backIsOffered, canGoBack, goBack } from "./sequence";

/**
 * The way back over the jumps made from the sequence: greyed while there is no jump to return to
 * (unavailable functions stay visible with the reason). An export page has no sequence and so no
 * jump: it does not offer the button at all.
 */
export function BackButton() {
  return (
    <Show when={backIsOffered()}>
      <Button
        disabled={!canGoBack()}
        title={canGoBack() ? t(I18N_KEYS.SEQUENCE_BACK_TIP) : t(I18N_KEYS.SEQUENCE_BACK_OFF)}
        onClick={goBack}
      >
        {t(I18N_KEYS.SEQUENCE_BACK)}
      </Button>
    </Show>
  );
}
