import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { COPY } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { COMMAND, LINK_TAG, SARIF_FILE, SARIF_TYPE } from "./consts";
import { conventionsAnswer } from "./conventions";
import type { ExportAnswer } from "./types";
import styles from "./ConventionsScreen.module.css";

/** Why there is nothing to export: the buttons are off before the first result. */
const unavailable = (): string | undefined =>
  conventionsAnswer() === null ? t(I18N_KEYS.CONVENTIONS_COPY_NONE) : undefined;

/** Asks the server for the text of the result in the language of the screen; the server makes it,
 * so the screen and `codeskimr check --format …` give the same. */
function ask(command: string, project: number): Promise<ExportAnswer> {
  return runCommand<ExportAnswer>(command, { project, language: currentLanguage() });
}

/** The button that copies the result as Markdown. */
export function CopyMarkdownButton(props: { project: number }) {
  const [refused, setRefused] = createSignal(false);
  const { state, copy } = createCopier();
  const run = async () => {
    try {
      const answer = await ask(COMMAND.markdown, props.project);
      setRefused(false);
      copy(answer.text);
    } catch {
      setRefused(true);
    }
  };
  const label = (): MessageKey =>
    state() === COPY.copied && !refused()
      ? I18N_KEYS.CONVENTIONS_COPIED
      : refused() || state() === COPY.failed
        ? I18N_KEYS.CONVENTIONS_COPY_FAILED
        : I18N_KEYS.CONVENTIONS_COPY;
  return (
    <button
      type="button"
      class={styles.secondary}
      disabled={unavailable() !== undefined}
      title={unavailable()}
      onClick={() => void run()}
    >
      {t(label())}
    </button>
  );
}

/** Hands `text` to the browser as a file. */
function save(text: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: SARIF_TYPE }));
  const link = document.createElement(LINK_TAG);
  link.href = url;
  link.download = SARIF_FILE;
  link.click();
  URL.revokeObjectURL(url);
}

/** The button that saves the result as a SARIF file, for the code scanning of a code host. */
export function SaveSarifButton(props: { project: number }) {
  const [refused, setRefused] = createSignal(false);
  const run = async () => {
    try {
      save((await ask(COMMAND.sarif, props.project)).text);
      setRefused(false);
    } catch {
      setRefused(true);
    }
  };
  return (
    <button
      type="button"
      class={styles.secondary}
      disabled={unavailable() !== undefined}
      title={unavailable()}
      onClick={() => void run()}
    >
      {t(refused() ? I18N_KEYS.CONVENTIONS_SARIF_FAILED : I18N_KEYS.CONVENTIONS_SARIF)}
    </button>
  );
}
