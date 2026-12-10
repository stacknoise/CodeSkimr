import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { canGoBack, goBack } from "./sequence";

/**
 * The way back over the jumps made from the sequence: always there, greyed while there is no jump
 * to return to (unavailable functions stay visible with the reason).
 */
export function BackButton() {
  return (
    <Button
      disabled={!canGoBack()}
      title={canGoBack() ? t(I18N_KEYS.SEQUENCE_BACK_TIP) : t(I18N_KEYS.SEQUENCE_BACK_OFF)}
      onClick={goBack}
    >
      {t(I18N_KEYS.SEQUENCE_BACK)}
    </Button>
  );
}
