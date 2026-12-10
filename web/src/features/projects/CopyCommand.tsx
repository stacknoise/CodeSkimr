import { createSignal } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { COPIED_MS } from "./consts";

/** A button that puts a console command on the clipboard and says "Copied" for a moment. The page
 * never runs such a command itself (ADR 0071, ADR 0138). */
export function CopyCommand(props: { command: string; label: MessageKey; small?: boolean }) {
  const [copied, setCopied] = createSignal(false);
  const copy = () => {
    void navigator.clipboard
      .writeText(props.command)
      .then(() => {
        setCopied(true);
        setTimeout(() => setCopied(false), COPIED_MS);
      })
      .catch(() => undefined);
  };
  return (
    <Button small={props.small ?? false} onClick={copy}>
      {copied() ? t(I18N_KEYS.PROJECTS_LEVEL2_COPIED) : t(props.label)}
    </Button>
  );
}
