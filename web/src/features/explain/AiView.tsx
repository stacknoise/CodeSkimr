import { createEffect, createSignal, type JSX, onCleanup, Show, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import {
  aiAnswer,
  aiBusy,
  aiFailure,
  aiLevel,
  aiPartialText,
  aiWaitingSince,
  previewAi,
  sendAi,
  setAiLevel,
  stopAiPolling,
  type AiAnswer,
} from "./aiExplain";
import { aiStatus, type AiStatus } from "./aiSetup";
import { AI_LEVEL, AI_PROVIDER, AI_TICK_MS, type AiLevel } from "./consts";
import { SplitColumns } from "./SplitColumns";
import type { ExplainAnswer } from "./types";
import styles from "./Explain.module.css";
import ai from "./Ai.module.css";

const LEVELS = [
  { id: AI_LEVEL.simple, key: I18N_KEYS.EXPLAIN_AI_LEVEL_SIMPLE },
  { id: AI_LEVEL.precise, key: I18N_KEYS.EXPLAIN_AI_LEVEL_PRECISE },
] as const;

/** The name of the provider and its model, as the chip shows them. */
function providerChip(status: AiStatus): string {
  const local = status.provider === AI_PROVIDER.local;
  return t(I18N_KEYS.EXPLAIN_AI_CHIP_PROVIDER, {
    provider: t(
      local ? I18N_KEYS.EXPLAIN_AI_PROVIDER_LOCAL : I18N_KEYS.EXPLAIN_AI_PROVIDER_ANTHROPIC,
    ),
    model: local ? status.local_model : status.anthropic_model,
  });
}

/** The chips over the explanation: who is asked, and what is sent. */
function Chips(props: { status: AiStatus; answer: AiAnswer | null }) {
  return (
    <div class={ai.chips}>
      <span class={ai.chip}>{providerChip(props.status)}</span>
      <Show when={props.answer}>
        {(shown) => (
          <span class={cx(ai.chip, shown().text === null && ai.send)}>
            {shown().cached
              ? t(I18N_KEYS.EXPLAIN_AI_CHIP_CACHED)
              : t(I18N_KEYS.EXPLAIN_AI_CHIP_SENDS, { lines: shown().lines })}
          </span>
        )}
      </Show>
    </div>
  );
}

/** The level of detail and the button that sends; once there is an explanation it asks the
 * provider again, whatever is kept. */
function Actions(props: { project: number; symbol: number; answer: AiAnswer | null }) {
  const explained = () => props.answer?.text != null;
  return (
    <div class={ai.row}>
      <span class={styles.dim}>{t(I18N_KEYS.EXPLAIN_AI_LEVEL)}</span>
      <ToggleGroup<AiLevel>
        label={t(I18N_KEYS.EXPLAIN_AI_LEVEL)}
        options={LEVELS.map((level) => ({ id: level.id, text: t(level.key) }))}
        value={aiLevel()}
        onChange={setAiLevel}
      />
      <Show when={props.answer}>
        <PrimaryButton
          disabled={aiBusy() || aiWaitingSince() !== null}
          onClick={() => void sendAi(props.project, props.symbol, explained())}
        >
          {explained() ? t(I18N_KEYS.EXPLAIN_AI_AGAIN) : t(I18N_KEYS.EXPLAIN_AI_SEND)}
        </PrimaryButton>
      </Show>
    </div>
  );
}

/** How long the AI has been at work, counted up every second, and the longest the server waits. */
function Waiting(props: { since: number; max: number }) {
  const [now, setNow] = createSignal(Date.now());
  const timer = setInterval(() => setNow(Date.now()), AI_TICK_MS);
  onCleanup(() => clearInterval(timer));
  const seconds = () => Math.max(0, Math.floor((now() - props.since) / AI_TICK_MS));
  return (
    <>
      <p class={styles.dim} role="timer">
        {t(I18N_KEYS.EXPLAIN_AI_WAITING, { seconds: seconds(), max: props.max })}
      </p>
      <Show when={aiPartialText()}>{(part) => <p class={ai.text}>{part()}</p>}</Show>
    </>
  );
}

/** What stands in the column: the preview before sending, the explanation after it. */
function Content(props: { answer: AiAnswer | null; max: number }) {
  return (
    <Show when={aiWaitingSince()} keyed fallback={<ContentOf answer={props.answer} />}>
      {(since) => <Waiting since={since} max={props.max} />}
    </Show>
  );
}

/** The preview or the explanation, when nothing is waited for. */
function ContentOf(props: { answer: AiAnswer | null }) {
  return (
    <Show when={props.answer}>
      {(shown) => (
        <Show
          when={shown().text}
          fallback={
            <p class={styles.note}>
              {t(I18N_KEYS.EXPLAIN_AI_PREVIEW, { lines: shown().lines, chars: shown().chars })}
            </p>
          }
        >
          {(text) => (
            <>
              <p class={ai.text} aria-label={t(I18N_KEYS.EXPLAIN_AI_LABEL, { name: shown().name })}>
                {text()}
              </p>
              <Show when={shown().cut_off}>
                <div class={styles.warn}>{t(I18N_KEYS.EXPLAIN_AI_CUT_OFF)}</div>
              </Show>
              <div class={styles.warn}>
                {t(I18N_KEYS.EXPLAIN_AI_WARN, { model: shown().model ?? "" })}
              </div>
            </>
          )}
        </Show>
      )}
    </Show>
  );
}

/** The column with the explanation of the AI. */
function AiColumn(props: { project: number; symbol: number; status: AiStatus }) {
  return (
    <section class={styles.column}>
      <h4>
        {t(I18N_KEYS.EXPLAIN_AI_HEADING)}
        <span class={styles.badge}>{t(I18N_KEYS.EXPLAIN_AI_BADGE)}</span>
      </h4>
      <div class={ai.body}>
        <Chips status={props.status} answer={aiAnswer()} />
        <LoadFailure failure={aiFailure()} fallback={I18N_KEYS.EXPLAIN_AI_FAILED} />
        <Actions project={props.project} symbol={props.symbol} answer={aiAnswer()} />
        <Content answer={aiAnswer()} max={props.status.timeout_seconds} />
      </div>
    </section>
  );
}

/** The view "AI explanation" (mock 53b): the source next to the explanation of the AI. Opening it
 * sends nothing; the button "Send" does, after the preview told what goes out. */
export function AiView(props: { answer: ExplainAnswer; source: JSX.Element }): JSX.Element {
  onCleanup(stopAiPolling);
  createEffect(() => {
    const project = activeProject();
    if (project !== null && aiStatus()?.ready === true) {
      const symbol = props.answer.symbol;
      // The level and the language are read when it is sent, not when the preview is asked for.
      untrack(() => void previewAi(project, symbol));
    }
  });
  return (
    <Show when={aiStatus()?.ready === true ? aiStatus() : null}>
      {(status) => (
        <SplitColumns language={props.answer.language} source={props.source}>
          <Show when={activeProject()}>
            {(project) => (
              <AiColumn project={project()} symbol={props.answer.symbol} status={status()} />
            )}
          </Show>
        </SplitColumns>
      )}
    </Show>
  );
}
