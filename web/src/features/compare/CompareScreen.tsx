import { createEffect, createSignal, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { useLiveRefresh } from "../../shared/live/refresh";
import { activeProject } from "../../shared/project/active";
import { refreshProjects } from "../projects/projects";
import { EXPLORER_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Button } from "../../shared/ui/Button";
import { readCompareAddress, writeCompareAddress } from "./address";
import {
  applyAddress,
  chooseOther,
  comparedSides,
  comparing,
  comparison,
  comparisonFailure,
  ignoreWhiteSpace,
  marksShown,
  liveMarks,
  newestSnapshot,
  refreshComparison,
  sidesSnapshotId,
  setMarksShown,
  swapSides,
} from "./compare";
import { CodeSplit } from "./CodeSplit";
import { FigureTable } from "./FigureTable";
import { PLACE_SEPARATOR, SCROLL_TO, TITLE_SEPARATOR } from "./consts";
import { groupsOf, rowSelector, stepGroup, viewRows } from "./rows";
import { Summary } from "./Summary";
import type { CompareAnswer } from "./types";
import styles from "./CompareScreen.module.css";

/** The names of the two sides over the screen, or the places for lines of a file. */
function titleOf(answer: CompareAnswer): string {
  const own = (side: CompareAnswer["left"]) =>
    side.name ?? `${side.path}${PLACE_SEPARATOR}${side.first_line}`;
  return [own(answer.left), own(answer.right)].join(TITLE_SEPARATOR);
}

/** The title: the screen's name until there is an answer, then the two sides. */
function Title() {
  return (
    <h1 class={styles.title}>
      <Show when={comparison()} fallback={t(I18N_KEYS.SYMBOLCOMPARE_TITLE)}>
        {(answer) => titleOf(answer())}
      </Show>
    </h1>
  );
}

/** The buttons of the head: swap the sides, pick another symbol, close. */
function Actions() {
  return (
    <div class={styles.actions}>
      <Button onClick={swapSides}>{t(I18N_KEYS.SYMBOLCOMPARE_SWAP)}</Button>
      <Button onClick={chooseOther}>{t(I18N_KEYS.SYMBOLCOMPARE_CHOOSE_OTHER)}</Button>
      <Button onClick={() => navigate(EXPLORER_ROUTE.path)}>
        {t(I18N_KEYS.SYMBOLCOMPARE_CLOSE)}
      </Button>
    </div>
  );
}

/** The similarity of two symbols, in percent (the measure of `CHK-102`). */
function Similarity(props: { percent: number | null }) {
  return (
    <div class={styles.card}>
      <span class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_SIMILARITY)}</span>
      <Show
        when={props.percent}
        fallback={<span class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_SIMILARITY_NONE)}</span>}
      >
        {(percent) => (
          <span class={styles.percent}>
            {t(I18N_KEYS.SYMBOLCOMPARE_SIMILARITY_VALUE, { percent: percent() })}
          </span>
        )}
      </Show>
    </div>
  );
}

/** Scrolls to the first row of a group of differing rows. */
function scrollToGroup(answer: CompareAnswer, group: number): void {
  const first = groupsOf(viewRows(answer))[group];
  if (first !== undefined) {
    document.querySelector(rowSelector(first.start))?.scrollIntoView(SCROLL_TO);
  }
}

function Body(props: { answer: CompareAnswer }) {
  const [current, setCurrent] = createSignal<number | null>(null);
  const jump = (group: number) => {
    setCurrent(group);
    scrollToGroup(props.answer, group);
  };
  const step = (back: boolean) => {
    const next = stepGroup(groupsOf(viewRows(props.answer)).length, current(), back);
    if (next !== null) {
      jump(next);
    }
  };
  return (
    <>
      <Show when={props.answer.left.stale === true || props.answer.right.stale === true}>
        <NoticeBox alert text={t(I18N_KEYS.SOURCE_STALE)} />
      </Show>
      <div class={styles.top}>
        <FigureTable answer={props.answer} />
        <Similarity percent={props.answer.similarity_percent} />
      </div>
      <Summary answer={props.answer} marks={marksShown()} onMarks={setMarksShown} onStep={step} />
      <CodeSplit answer={props.answer} marks={marksShown()} onJump={jump} />
    </>
  );
}

function Failed() {
  const code = () => comparisonFailure()?.code ?? null;
  return (
    <Show when={code()} fallback={<NoticeBox alert text={t(I18N_KEYS.SYMBOLCOMPARE_FAILED)} />}>
      {(known) => <ErrorNote message={errorText(known())} code={known()} />}
    </Show>
  );
}

/** Takes the question from the address when the screen opens, and keeps the address up to date
 * from then on (ADR 0157). The address waits for the first part so that the start does not wipe
 * it before the symbols of the address are checked against the newest snapshot. */
function keepAddress(): void {
  const started = readCompareAddress();
  const [settled, setSettled] = createSignal(false);
  createEffect(() => {
    if (!settled() && applyAddress(started, newestSnapshot())) {
      setSettled(true);
    }
  });
  createEffect(() => {
    const sides = comparedSides();
    if (settled()) {
      writeCompareAddress({
        left: sides?.left ?? null,
        right: sides?.right ?? null,
        snapshot: sidesSnapshotId(),
        ignoreWhiteSpace: ignoreWhiteSpace(),
        marks: marksShown(),
      });
    }
  });
}

/** The comparison of two symbols (ADR 0154, mock 66): key figures, similarity and the code side
 * by side with the differences marked. It is reached from the explorer and from the convention
 * check. */
export function CompareScreen() {
  onMount(() => void refreshProjects());
  keepAddress();
  // A scan that ends while the screen is open: symbols are followed by name, what differs is
  // marked, and leaving forgets the marks (ADR 0275).
  useLiveRefresh(activeProject, refreshComparison);
  onCleanup(liveMarks.clear);
  return (
    <div class={styles.screen}>
      <header class={styles.header}>
        <div>
          <Title />
          <p class={styles.sub}>{t(I18N_KEYS.SYMBOLCOMPARE_SUB)}</p>
        </div>
        <Actions />
      </header>
      <Switch>
        <Match when={comparisonFailure() !== null}>
          <Failed />
        </Match>
        <Match when={comparison()}>{(answer) => <Body answer={answer()} />}</Match>
        <Match when={comparing()}>
          <p class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_LOADING)}</p>
        </Match>
        <Match when={comparedSides() === null}>
          <p class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_EMPTY)}</p>
        </Match>
      </Switch>
    </div>
  );
}
