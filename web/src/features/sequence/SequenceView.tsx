import { createEffect, createMemo, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { Button } from "../../shared/ui/Button";
import { createCopier } from "../../shared/ui/copier";
import { COPY } from "../../shared/ui/consts";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Select } from "../../shared/ui/Select";
import { projectBusy } from "../projects/busy";
import { CallCount } from "./CallCount";
import { CallPanel } from "./CallPanel";
import { DEPTHS, SHOW_OPTIONS, type Show as ShowChoice } from "./consts";
import { place, shownCalls } from "./layout";
import { mermaidOf } from "./mermaid";
import {
  canGoBack,
  goBack,
  loadSequence,
  pickCall,
  pickedCall,
  sequenceAnswer,
  sequenceBusy,
  sequenceDepth,
  sequenceFailure,
  sequenceFrames,
  sequenceShow,
  setSequenceDepth,
  setSequenceShow,
} from "./sequence";
import { SequenceSvg } from "./SequenceSvg";
import type { SequenceAnswer } from "./types";
import styles from "./Sequence.module.css";

/** Reads the calls again for the symbol of the answer, after the depth changed. */
function reload(answer: SequenceAnswer | null): void {
  const project = activeProject();
  if (project !== null && answer !== null) {
    void loadSequence(project, answer.start.id);
  }
}

/** The button that copies the diagram as text, and the one that is off. */
function Buttons(props: { answer: SequenceAnswer | null }) {
  const copier = createCopier();
  return (
    <>
      <Button
        disabled={props.answer === null}
        onClick={() =>
          props.answer && copier.copy(mermaidOf(props.answer, sequenceShow(), sequenceFrames()))
        }
      >
        {copier.state() === COPY.copied ? t(I18N_KEYS.SEQUENCE_COPIED) : t(I18N_KEYS.SEQUENCE_COPY)}
      </Button>
      <Button disabled title={t(I18N_KEYS.SEQUENCE_RUNTIME_OFF)}>
        {t(I18N_KEYS.SEQUENCE_RUNTIME)}
      </Button>
    </>
  );
}

/** The button that goes back over the jumps made from the sequence. */
function BackButton() {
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

function Choices(props: { answer: SequenceAnswer | null }) {
  return (
    <div class={styles.bar}>
      <label class={styles.choose}>
        {t(I18N_KEYS.SEQUENCE_DEPTH)}
        <Select
          value={sequenceDepth()}
          onChange={(event) => {
            setSequenceDepth(Number(event.currentTarget.value));
            reload(props.answer);
          }}
        >
          {/* dropdown-order: the depths are numbers in ascending order */}
          <For each={DEPTHS}>
            {(depth) => (
              <option value={depth} selected={depth === sequenceDepth()}>
                {depth}
              </option>
            )}
          </For>
        </Select>
      </label>
      <label class={styles.choose}>
        {t(I18N_KEYS.SEQUENCE_SHOW_LABEL)}
        <Select
          value={sequenceShow()}
          onChange={(event) => setSequenceShow(event.currentTarget.value as ShowChoice)}
        >
          {/* dropdown-order: "all" first, as a choice such as "All" stays in front */}
          <For each={SHOW_OPTIONS}>
            {(one) => <option value={one.value}>{t(one.label)}</option>}
          </For>
        </Select>
      </label>
      <BackButton />
      <Buttons answer={props.answer} />
    </div>
  );
}

function Drawing(props: { answer: SequenceAnswer }) {
  const placed = createMemo(() => place(props.answer, sequenceShow(), sequenceFrames()));
  const shown = () => shownCalls(props.answer, sequenceShow());
  const picked = () => shown().find((call) => call.number === pickedCall()) ?? null;
  return (
    <>
      <CallCount
        answer={props.answer}
        shown={shown().length}
        classes={placed().participants.length}
      />
      <Show
        when={shown().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.SEQUENCE_EMPTY)}</p>}
      >
        <div class={styles.canvas}>
          <SequenceSvg state={{ placed: placed(), picked: pickedCall(), onPick: pickCall }} />
        </div>
      </Show>
      <CallPanel call={picked()} total={shown().length} />
    </>
  );
}

/** The view "Sequence" of a function, method or constructor (ADR 0197, mock 81). */
export function SequenceView(props: { symbol: number }) {
  createEffect(() => {
    const project = activeProject();
    // Reads again when a scan starts or ends: it may have changed the calls.
    projectBusy(project);
    if (project !== null) {
      void loadSequence(project, props.symbol);
    }
  });
  const shown = () => {
    const answer = sequenceAnswer();
    return answer !== null && answer.start.id === props.symbol ? answer : null;
  };
  return (
    <div class={styles.view}>
      <Choices answer={shown()} />
      <LoadFailure failure={sequenceFailure()} fallback={I18N_KEYS.SEQUENCE_FAILED} />
      <Show
        when={shown()}
        fallback={
          <Show when={sequenceBusy()}>
            <p class={styles.note}>{t(I18N_KEYS.SEQUENCE_LOADING)}</p>
          </Show>
        }
      >
        {(answer) => <Drawing answer={answer()} />}
      </Show>
    </div>
  );
}
