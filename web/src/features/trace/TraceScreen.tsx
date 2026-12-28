import { createEffect, on, onCleanup, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { ChoiceSelect, type ChoiceOption } from "../../shared/ui/ChoiceSelect";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { stamp } from "../projects/format";
import {
  LANGUAGE,
  LANGUAGE_TEXT,
  MILLISECONDS,
  NEWEST,
  VIEW,
  type TraceLanguage,
  type TraceView,
} from "./consts";
import { foundCount, originOf } from "./frames";
import { FieldError } from "./FieldError";
import { Diagram } from "./Diagram";
import { setTraceView, traceView } from "./diagramState";
import { FrameList } from "./FrameList";
import { FramePanel } from "./FramePanel";
import {
  currentFrame,
  forgetTrace,
  loadSnapshots,
  runTrace,
  selectedFrame,
  selectFrame,
  setTraceLanguage,
  setTraceSnapshot,
  setTraceText,
  showInput,
  traceFailure,
  traceLanguage,
  traceReport,
  traceSnapshot,
  traceSnapshots,
  traceText,
  tracing,
} from "./trace";
import type { TraceReport } from "./types";
import styles from "./TraceScreen.module.css";

const LANGUAGE_CHOICES = (): ChoiceOption<TraceLanguage>[] => [
  { id: LANGUAGE.auto, text: t(I18N_KEYS.TRACE_LANGUAGE_AUTO) },
  { id: LANGUAGE.csharp, text: t(I18N_KEYS.TRACE_LANGUAGE_CSHARP) },
  { id: LANGUAGE.java, text: t(I18N_KEYS.TRACE_LANGUAGE_JAVA) },
];

/** The version choice: the newest scan, or one of the stored snapshots. */
function snapshotChoices(): ChoiceOption<string>[] {
  const language = currentLanguage();
  return [
    { id: NEWEST, text: t(I18N_KEYS.TRACE_SCAN_NEWEST) },
    ...traceSnapshots().map((entry) => {
      const date = stamp(entry.created * MILLISECONDS, language);
      return {
        id: String(entry.snapshot),
        text:
          entry.tag === null
            ? t(I18N_KEYS.TRACE_SCAN_OPTION, { scan: entry.scan, date })
            : t(I18N_KEYS.TRACE_SCAN_OPTION_TAG, { scan: entry.scan, date, tag: entry.tag }),
      };
    }),
  ];
}

/** The language and the version of the scan to map onto. */
function Options() {
  return (
    <div class={styles.side}>
      <section class={styles.card}>
        <ChoiceSelect
          label={t(I18N_KEYS.TRACE_LANGUAGE_LABEL)}
          options={LANGUAGE_CHOICES()}
          value={traceLanguage()}
          ordered
          onChange={setTraceLanguage}
        />
        <ChoiceSelect
          label={t(I18N_KEYS.TRACE_SCAN_LABEL)}
          options={snapshotChoices()}
          value={traceSnapshot() === null ? NEWEST : String(traceSnapshot())}
          ordered
          onChange={(id) => setTraceSnapshot(id === NEWEST ? null : Number(id))}
        />
        <p class={styles.note}>{t(I18N_KEYS.TRACE_SCAN_HINT)}</p>
      </section>
    </div>
  );
}

/** The input view (mock 154): the text field, the language and the version. */
function Input(props: { project: number }) {
  const ready = () => traceText().trim() !== "" && !tracing();
  return (
    <div class={styles.input}>
      <section class={styles.card}>
        <h2>{t(I18N_KEYS.TRACE_INPUT_LABEL)}</h2>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_INPUT_HINT)}</p>
        <textarea
          class={styles.paste}
          spellcheck={false}
          autocomplete="off"
          autocorrect="off"
          autocapitalize="off"
          aria-label={t(I18N_KEYS.TRACE_TEXT_LABEL)}
          value={traceText()}
          onInput={(event) => setTraceText(event.currentTarget.value)}
        />
        <div class={styles.actions}>
          <PrimaryButton disabled={!ready()} onClick={() => void runTrace(props.project)}>
            {t(I18N_KEYS.TRACE_RUN)}
          </PrimaryButton>
          <Button disabled={traceText() === ""} onClick={() => setTraceText("")}>
            {t(I18N_KEYS.TRACE_CLEAR)}
          </Button>
          <Show when={tracing()}>
            <span class={styles.note}>{t(I18N_KEYS.TRACE_RUNNING)}</span>
          </Show>
        </div>
        <FieldError failure={traceFailure()} />
        <p class={styles.note}>{t(I18N_KEYS.TRACE_PRIVACY)}</p>
      </section>
      <Options />
    </div>
  );
}

/** The head of the result: how many frames were found, and the way back to the input. */
function ResultHead(props: { answer: TraceReport }) {
  return (
    <div class={styles.head}>
      <div>
        <h1 class={styles.title}>{t(I18N_KEYS.TRACE_RESULT_TITLE)}</h1>
        <p class={styles.sub}>
          {t(I18N_KEYS.TRACE_RESULT_SUB, {
            language: t(LANGUAGE_TEXT[props.answer.language] ?? I18N_KEYS.TRACE_LANGUAGE_AUTO),
            frames: props.answer.frames.length,
            found: foundCount(props.answer.frames),
          })}
        </p>
      </div>
      <ToggleGroup<TraceView>
        label={t(I18N_KEYS.TRACE_VIEW_LABEL)}
        options={[
          { id: VIEW.list, text: t(I18N_KEYS.TRACE_VIEW_LIST) },
          { id: VIEW.diagram, text: t(I18N_KEYS.TRACE_VIEW_DIAGRAM) },
        ]}
        value={traceView()}
        onChange={setTraceView}
      />
      <Button onClick={showInput}>{t(I18N_KEYS.TRACE_ANOTHER)}</Button>
    </div>
  );
}

/** The way of the error (mock 155a): the frames and the code of the selected one. */
function Result(props: { project: number; answer: TraceReport }) {
  return (
    <>
      <ResultHead answer={props.answer} />
      <Show when={props.answer.cut}>
        <NoticeBox text={t(I18N_KEYS.TRACE_CUT)} />
      </Show>
      <div class={cx(styles.result, traceView() === VIEW.diagram && styles.resultWide)}>
        <Show
          when={traceView() === VIEW.diagram}
          fallback={
            <FrameList
              frames={props.answer.frames}
              selected={selectedFrame()}
              onPick={(index) => selectFrame(props.project, index)}
            />
          }
        >
          <Diagram
            frames={props.answer.frames}
            selected={selectedFrame()}
            origin={originOf(props.answer.frames)?.index ?? null}
            onPick={(index) => selectFrame(props.project, index)}
          />
        </Show>
        <Show when={currentFrame()}>
          {(frame) => (
            <FramePanel
              project={props.project}
              frame={frame()}
              total={props.answer.frames.length}
            />
          )}
        </Show>
      </div>
    </>
  );
}

/** The screen "Stack trace" (ADR 0311, mocks 154 to 156): a pasted .NET or Java stack trace is
 * mapped onto the newest scan, and the way of the error is shown frame by frame. Nothing is built
 * or run, and the text is forgotten when the screen is left. */
export function TraceScreen() {
  createEffect(
    on(activeProject, (project) => {
      forgetTrace();
      if (project !== null) {
        void loadSnapshots(project);
      }
    }),
  );
  onCleanup(forgetTrace);
  return (
    <>
      <Show when={traceReport() === null}>
        <header>
          <h1>{t(I18N_KEYS.TRACE_TITLE)}</h1>
          <p class={styles.sub}>{t(I18N_KEYS.TRACE_SUBTITLE)}</p>
        </header>
      </Show>
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.TRACE_NO_PROJECT)}</p>}
      >
        {(project) => (
          <Show when={traceReport()} fallback={<Input project={project()} />}>
            {(answer) => <Result project={project()} answer={answer()} />}
          </Show>
        )}
      </Show>
    </>
  );
}
