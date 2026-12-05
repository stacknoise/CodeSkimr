import { createEffect, type JSX, Show, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { activeProject } from "../../shared/project/active";
import { PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { languageName } from "../projects/format";
import {
  aiAnswer,
  aiBusy,
  aiFailure,
  aiLevel,
  previewAi,
  sendAi,
  setAiLevel,
  type AiAnswer,
} from "./aiExplain";
import { aiStatus, type AiStatus } from "./aiSetup";
import { AI_LEVEL, AI_PROVIDER, type AiLevel, PANE_WIDTH_VAR, PIXEL_UNIT } from "./consts";
import { explainWidth } from "./panes";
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
          <span class={cx(ai.chip, !shown().sent && ai.send)}>
            {t(I18N_KEYS.EXPLAIN_AI_CHIP_SENDS, { lines: shown().lines })}
          </span>
        )}
      </Show>
    </div>
  );
}

/** The level of detail, the button that sends and the one that sends again. */
function Actions(props: { project: number; symbol: number; answer: AiAnswer | null }) {
  const sent = () => props.answer?.sent === true;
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
        <PrimaryButton disabled={aiBusy()} onClick={() => void sendAi(props.project, props.symbol)}>
          {sent() ? t(I18N_KEYS.EXPLAIN_AI_AGAIN) : t(I18N_KEYS.EXPLAIN_AI_SEND)}
        </PrimaryButton>
      </Show>
    </div>
  );
}

/** What stands in the column: the preview before sending, the explanation after it. */
function Content(props: { answer: AiAnswer | null }) {
  return (
    <Show when={!aiBusy()} fallback={<p class={styles.dim}>{t(I18N_KEYS.EXPLAIN_AI_SENDING)}</p>}>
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
                <p
                  class={ai.text}
                  aria-label={t(I18N_KEYS.EXPLAIN_AI_LABEL, { name: shown().name })}
                >
                  {text()}
                </p>
                <div class={styles.warn}>
                  {t(I18N_KEYS.EXPLAIN_AI_WARN, { model: shown().model ?? "" })}
                </div>
              </>
            )}
          </Show>
        )}
      </Show>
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
        <Content answer={aiAnswer()} />
      </div>
    </section>
  );
}

/** The view "AI explanation" (mock 53b): the source next to the explanation of the AI. Opening it
 * sends nothing; the button "Send" does, after the preview told what goes out. */
export function AiView(props: { answer: ExplainAnswer; source: JSX.Element }): JSX.Element {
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
        <div
          class={styles.columns}
          style={{ [PANE_WIDTH_VAR]: `${explainWidth.size()}${PIXEL_UNIT}` }}
        >
          <section class={cx(styles.column, styles.first)}>
            <h4>
              {t(I18N_KEYS.EXPLAIN_SOURCE_HEADING, {
                language: languageName(props.answer.language),
              })}
            </h4>
            {props.source}
          </section>
          <div class={styles.handle}>
            <Splitter pane={explainWidth} orientation={ORIENTATION.vertical} side={SIDE.before} />
          </div>
          <Show when={activeProject()}>
            {(project) => (
              <AiColumn project={project()} symbol={props.answer.symbol} status={status()} />
            )}
          </Show>
        </div>
      )}
    </Show>
  );
}
