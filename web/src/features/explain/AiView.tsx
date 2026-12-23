import {
  createEffect,
  createMemo,
  createSignal,
  type JSX,
  onCleanup,
  Show,
  untrack,
} from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import {
  aiAnswer,
  aiBusy,
  aiFailure,
  aiLevel,
  aiOutput,
  aiPartialText,
  aiWaitingSince,
  markedPseudo,
  markPseudo,
  previewAi,
  sendAi,
  setAiLevel,
  setAiOutput,
  stopAiPolling,
  type AiAnswer,
} from "./aiExplain";
import { aiStatus, type AiStatus } from "./aiSetup";
import {
  AI_LEVEL,
  AI_OUTPUT,
  AI_TICK_MS,
  CALLABLE_KINDS,
  TEXT_FORM_OUTLINE,
  TEXT_FORM_OVERVIEW,
  type AiLevel,
  type AiOutput,
} from "./consts";
import { CodeLines } from "./CodeLines";
import { InlineText } from "./InlineText";
import { SplitColumns } from "./SplitColumns";
import { inPseudo, pseudoAtLine } from "./link";
import { PseudoBlock } from "./PseudoBlock";
import type { ExplainAnswer } from "./types";
import styles from "./Explain.module.css";
import ai from "./Ai.module.css";

const LEVELS = [
  { id: AI_LEVEL.simple, key: I18N_KEYS.EXPLAIN_AI_LEVEL_SIMPLE },
  { id: AI_LEVEL.precise, key: I18N_KEYS.EXPLAIN_AI_LEVEL_PRECISE },
] as const;

/** The outputs; the pseudocode only for a symbol with a body (ADR 0228). */
function outputsOf(callable: boolean) {
  return [
    { id: AI_OUTPUT.explanation, text: t(I18N_KEYS.EXPLAIN_AI_OUTPUT_EXPLANATION) },
    {
      id: AI_OUTPUT.pseudocode,
      text: t(I18N_KEYS.EXPLAIN_AI_OUTPUT_PSEUDOCODE),
      off: callable ? undefined : t(I18N_KEYS.EXPLAIN_AI_OUTPUT_PSEUDOCODE_OFF),
    },
  ];
}

/** The hint beside the title: what is sent, or that the explanation was kept and nothing is. */
function SendHint(props: { answer: AiAnswer | null }) {
  return (
    <Show when={props.answer}>
      {(shown) => (
        <span class={cx(styles.badge, shown().text === null && ai.send)}>
          {shown().cached
            ? t(I18N_KEYS.EXPLAIN_AI_CHIP_CACHED)
            : t(I18N_KEYS.EXPLAIN_AI_CHIP_SENDS, { lines: shown().lines })}
        </span>
      )}
    </Show>
  );
}

/** The level of detail and the button that sends; once there is an explanation it asks the
 * provider again, whatever is kept. */
function Actions(props: {
  project: number;
  symbol: number;
  callable: boolean;
  answer: AiAnswer | null;
}) {
  const explained = () => props.answer?.text != null;
  return (
    <div class={ai.row}>
      <ChoiceSelect<AiOutput>
        label={t(I18N_KEYS.EXPLAIN_AI_OUTPUT)}
        options={outputsOf(props.callable)}
        value={aiOutput()}
        onChange={(next) => {
          setAiOutput(next);
          // What is sent and what comes back depend on the output, so the preview is read anew.
          void previewAi(props.project, props.symbol);
        }}
      />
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
      <Show when={aiOutput() === AI_OUTPUT.explanation ? aiPartialText() : null}>
        {(part) => (
          <p class={ai.text}>
            <InlineText text={part()} />
          </p>
        )}
      </Show>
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

/** The note that only an outline of a long type is sent (ADR 0228). */
function Outline(props: { answer: AiAnswer }) {
  return (
    <Show when={props.answer.text_form === TEXT_FORM_OUTLINE}>
      <p class={styles.note}>{t(I18N_KEYS.EXPLAIN_AI_OUTLINE)}</p>
    </Show>
  );
}

/** The notes for the overview of a module or a namespace (ADR 0259): how many children go out,
 * how many were left out for the name of their file, and that the count can be too small. */
function OverviewNotes(props: { answer: AiAnswer }) {
  return (
    <Show when={props.answer.text_form === TEXT_FORM_OVERVIEW ? props.answer.children : null}>
      {(children) => (
        <>
          <p class={styles.note}>
            {t(I18N_KEYS.EXPLAIN_AI_OVERVIEW, { shown: children().shown, total: children().total })}
          </p>
          <Show when={children().left_out > 0}>
            <p class={styles.note}>
              {t(I18N_KEYS.EXPLAIN_AI_OVERVIEW_LEFT_OUT, { count: children().left_out })}
            </p>
          </Show>
          <Show when={children().capped}>
            <p class={styles.note}>
              {t(I18N_KEYS.EXPLAIN_AI_OVERVIEW_CAPPED, { total: children().total })}
            </p>
          </Show>
        </>
      )}
    </Show>
  );
}

/** What goes out, before anything is sent, with the note for an outline. */
function Preview(props: { answer: AiAnswer }) {
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.EXPLAIN_AI_PREVIEW, { lines: props.answer.lines, chars: props.answer.chars })}
      </p>
      <Outline answer={props.answer} />
      <OverviewNotes answer={props.answer} />
    </>
  );
}

/** The preview or the explanation, when nothing is waited for. */
function ContentOf(props: { answer: AiAnswer | null }) {
  return (
    <Show when={props.answer}>
      {(shown) => (
        <Show when={shown().text} fallback={<Preview answer={shown()} />}>
          {(text) => (
            <>
              <Show
                when={shown().pseudocode}
                fallback={
                  <p
                    class={ai.text}
                    aria-label={t(I18N_KEYS.EXPLAIN_AI_LABEL, { name: shown().name })}
                  >
                    <InlineText text={text()} />
                  </p>
                }
              >
                {(entries) => <PseudoBlock entries={entries()} name={shown().name} />}
              </Show>
              <Outline answer={shown()} />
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
function AiColumn(props: {
  project: number;
  symbol: number;
  callable: boolean;
  stale: boolean;
  status: AiStatus;
}) {
  return (
    <section class={styles.column}>
      <h4>
        {t(I18N_KEYS.EXPLAIN_AI_HEADING)}
        <span class={styles.badge}>{t(I18N_KEYS.EXPLAIN_AI_BADGE)}</span>
        <SendHint answer={aiAnswer()} />
      </h4>
      <div class={ai.body}>
        <Show when={props.stale}>
          <div class={styles.warn} role="alert">
            {t(I18N_KEYS.EXPLAIN_AI_STALE)}
          </div>
        </Show>
        <LoadFailure failure={aiFailure()} fallback={I18N_KEYS.EXPLAIN_AI_FAILED} />
        <Actions
          project={props.project}
          symbol={props.symbol}
          callable={props.callable}
          answer={aiAnswer()}
        />
        <Content answer={aiAnswer()} max={props.status.timeout_seconds} />
      </div>
    </section>
  );
}

/** The code next to the AI. For the pseudocode its lines are linked with the lines of the
 * pseudocode (a click on one marks the other); for the explanation the given source is shown. */
function sourceOf(props: { answer: ExplainAnswer; source: JSX.Element }): JSX.Element {
  const entries = () => aiAnswer()?.pseudocode ?? [];
  return (
    <Show when={aiOutput() === AI_OUTPUT.pseudocode} fallback={props.source}>
      <CodeLines
        answer={props.answer}
        links={{
          on: (line) => inPseudo(entries(), markedPseudo(), line),
          head: () => false,
          pick: (line) => markPseudo(pseudoAtLine(entries(), line)),
        }}
      />
    </Show>
  );
}

/** The view "AI explanation" (mock 53b): the source next to the explanation of the AI. Opening it
 * sends nothing; the button "Send" does, after the preview told what goes out. */
export function AiView(props: { answer: ExplainAnswer; source: JSX.Element }): JSX.Element {
  onCleanup(stopAiPolling);
  const callable = () => CALLABLE_KINDS.includes(props.answer.kind);
  // Only a change of "ready" asks again: a status that is read anew (the tab mounts it) must not
  // throw away the answer of a send that is under way.
  const ready = createMemo(() => aiStatus()?.ready === true);
  createEffect(() => {
    const project = activeProject();
    if (project !== null && ready()) {
      const symbol = props.answer.symbol;
      if (!callable()) {
        // A type or a declaration has no pseudocode: the explanation is the only output.
        setAiOutput(AI_OUTPUT.explanation);
      }
      // The level and the language are read when it is sent, not when the preview is asked for.
      untrack(() => void previewAi(project, symbol));
    }
  });
  return (
    <Show when={aiStatus()?.ready === true ? aiStatus() : null}>
      {(status) => (
        <SplitColumns language={props.answer.language} source={sourceOf(props)}>
          <Show when={activeProject()}>
            {(project) => (
              <AiColumn
                project={project()}
                symbol={props.answer.symbol}
                callable={callable()}
                stale={props.answer.stale === true}
                status={status()}
              />
            )}
          </Show>
        </SplitColumns>
      )}
    </Show>
  );
}
