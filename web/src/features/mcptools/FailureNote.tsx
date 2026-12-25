import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Failure } from "../explorer/failure";
import settings from "../settings/SettingsScreen.module.css";

/** The note about the failure of the last read or change of the switches, if there was one. */
export function FailureNote(props: { failure: Failure | null }) {
  return (
    <Show when={props.failure}>
      {(failure) => (
        <p class={settings.note} role="alert">
          {failure().code === null
            ? t(I18N_KEYS.MCP_TOOLS_FAILED)
            : errorText(failure().code as ErrorCode)}
        </p>
      )}
    </Show>
  );
}
