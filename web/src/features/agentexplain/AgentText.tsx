import { createEffect, createSignal, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import { TEXT_STATE } from "./consts";
import { agentText, agentTextFailure, loadAgentText, removeAgentText } from "./store";
import type { AgentText as Text } from "./types";
import styles from "./AgentText.module.css";

/** The deletion with its question: one click asks, a second one deletes for good. */
function Delete(props: { project: number; symbol: number }) {
  const [asking, setAsking] = createSignal(false);
  return (
    <div class={styles.actions}>
      <Show
        when={asking()}
        fallback={
          <Button onClick={() => setAsking(true)}>{t(I18N_KEYS.AGENTEXPLAIN_DELETE)}</Button>
        }
      >
        <span role="alert">{t(I18N_KEYS.AGENTEXPLAIN_DELETE_ASK)}</span>
        <DangerFilledButton onClick={() => void removeAgentText(props.project, props.symbol)}>
          {t(I18N_KEYS.AGENTEXPLAIN_DELETE_SURE)}
        </DangerFilledButton>
        <Button onClick={() => setAsking(false)}>{t(I18N_KEYS.AGENTEXPLAIN_DELETE_CANCEL)}</Button>
      </Show>
    </div>
  );
}

/** What the text carries besides the words: the change note and the revision, as plain text. */
function Meta(props: { text: Text }) {
  return (
    <>
      <Show when={props.text.change_note}>
        {(note) => <p class={styles.meta}>{t(I18N_KEYS.AGENTEXPLAIN_NOTE, { note: note() })}</p>}
      </Show>
      <Show when={props.text.revision}>
        {(revision) => (
          <p class={styles.meta}>{t(I18N_KEYS.AGENTEXPLAIN_REVISION, { revision: revision() })}</p>
        )}
      </Show>
    </>
  );
}

/** The text an agent wrote for the symbol (ADR 0292), under its own heading and apart from "AI, may
 * contain errors". The words are set as text, so no markup in them is ever drawn. Shown only if
 * there is a text. */
export function AgentText(props: { project: number; symbol: number }) {
  createEffect(() => void loadAgentText(props.project, props.symbol));
  return (
    <>
      <Show when={agentTextFailure()}>
        {(failure) => (
          <p class={styles.warn} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.AGENTEXPLAIN_FAILED)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
      <Show when={agentText()}>
        {(shown) => (
          <section class={styles.box} aria-label={t(I18N_KEYS.AGENTEXPLAIN_TITLE)}>
            <div class={styles.head}>
              <h4 title={t(I18N_KEYS.AGENTEXPLAIN_HINT)}>
                {t(I18N_KEYS.AGENTEXPLAIN_FROM, {
                  name: shown().client_name,
                  day: shown().written,
                })}
              </h4>
              <Delete project={props.project} symbol={props.symbol} />
            </div>
            <Show when={shown().state === TEXT_STATE.outdated}>
              <p class={styles.warn} role="status">
                {t(I18N_KEYS.AGENTEXPLAIN_OUTDATED)}
              </p>
            </Show>
            <p class={styles.body}>{shown().text}</p>
            <Meta text={shown()} />
          </section>
        )}
      </Show>
    </>
  );
}
