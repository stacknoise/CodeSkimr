import { useLiveRefresh } from "../../shared/live/refresh";
import { createEffect, type JSX, Match, on, Switch } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { sortedBy } from "../../shared/table/sort";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import type { Failure } from "../explorer/failure";
import { GraphView } from "./GraphView";
import type { Card } from "./graph";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { CERTAINTY } from "../../shared/certainty/consts";
import { HitList } from "./HitList";
import { filterBridges, filterHits, hitValue } from "./hitText";
import { hitsHeight } from "./layout";
import { byCertainty, certaintyCounts } from "../../shared/certainty/filter";
import { listedBridges, listedHits, listedPlace } from "./hits";
import { nextHit, useUsagesKeys } from "./keys";
import { moveUsages, originPlace, originSymbol } from "../../shared/navigation/navigation";
import { SidePanel } from "./SidePanel";
import { Toolbar } from "./Toolbar";
import type { Hit, UsagesAnswer } from "./types";
import {
  certaintyChoice,
  setCertaintyChoice,
  clearPreview,
  clearUsages,
  direction,
  focusSymbol,
  focusProject,
  hitCode,
  hitFilter,
  hitSort,
  loadPreview,
  refreshUsages,
  loadUsages,
  followingScan,
  endFollowing,
  openInExplorer,
  openOriginInExplorer,
  openPlaceInExplorer,
  previewAnswer,
  selectedHit,
  setSelectedHit,
  testsShown,
  usagesAnswer,
  usagesFailure,
  usagesLoading,
  walkDepth,
} from "./usages";
import { codelessText } from "../../shared/api/failure";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import styles from "./UsagesScreen.module.css";

function Message(props: {
  title?: string;
  text: string;
  alert?: boolean;
  code?: ErrorCode | null;
}) {
  return (
    <div class={styles.centered}>
      <NoticeBox class={styles.message} {...props} />
    </div>
  );
}

function failureText(failure: Failure): string {
  return failure.code === null
    ? codelessText(failure, I18N_KEYS.USAGES_LOAD_FAILED)
    : errorText(failure.code as ErrorCode);
}

/** Reads the usages again whenever the project, the symbol or a setting of the toolbar changes. */
function useReading(): void {
  createEffect(on(activeProject, () => clearUsages(), { defer: true }));
  useLiveRefresh(activeProject, refreshUsages);
  // The certainty choice is a way to look at one answer (ADR 0171): a new symbol starts at "all".
  // The effects run in the order they are written: this one reads `followingScan`, the reading
  // effect below ends it. Do not swap them.
  createEffect(
    on(
      focusSymbol,
      () => {
        if (!followingScan()) {
          setCertaintyChoice(CERTAINTY.all);
        }
      },
      { defer: true },
    ),
  );
  createEffect(() => {
    const project = activeProject();
    const symbol = focusSymbol();
    direction();
    walkDepth();
    testsShown();
    if (symbol !== null && focusProject() !== project) {
      // The symbol was chosen in another project while this screen was closed.
      clearUsages();
    } else if (project !== null && symbol !== null) {
      const quiet = followingScan();
      endFollowing();
      void loadUsages(project, symbol, quiet);
    }
  });
}

/** Opens a symbol in the explorer. */
function useOpener(): (place: Hit["from"]) => void {
  return (place) => {
    const id = activeProject();
    if (id !== null) {
      void openInExplorer(id, place);
    }
  };
}

/** A click on a card: the side panel shows its symbol; a click on the focus shows the focus. */
function usePicker(): (card: Card) => void {
  return (card) => {
    const id = activeProject();
    if (card.focus || id === null) {
      clearPreview();
    } else {
      void loadPreview(id, card.place.id);
    }
  };
}

/** The way back: to the symbol the user came from, or to the focus if that is not known. */
function useBack(otherwise: () => void): () => void {
  return () => {
    const project = activeProject();
    const origin = originSymbol();
    const place = originPlace();
    if (place !== null) {
      openPlaceInExplorer(place);
    } else if (project !== null && origin !== null) {
      void openOriginInExplorer(project, origin);
    } else {
      otherwise();
    }
  };
}

/** The hits narrowed to the symbol picked and to the text filter, before the certainty filter;
 * the counts of the certainty choices are taken from them. */
function useNarrowed(answer: () => UsagesAnswer): () => Hit[] {
  return () =>
    filterHits(
      answer(),
      listedHits(answer(), previewAnswer()?.symbol.id ?? null),
      hitFilter(),
      hitCode(),
    );
}

/** The bridge links the list shows, narrowed to the symbol picked and to the filter. */
function useBridges(answer: () => UsagesAnswer) {
  return () =>
    filterBridges(listedBridges(answer(), previewAnswer()?.symbol.id ?? null), hitFilter());
}

/** The hits of the list: narrowed, cut to the certainty choice and in the order of the sort. */
function useListed(answer: () => UsagesAnswer, narrowed: () => Hit[]): () => Hit[] {
  return () =>
    sortedBy(
      byCertainty(narrowed(), certaintyChoice()),
      hitSort(),
      hitValue(answer(), hitCode()),
      currentLanguage(),
    );
}

function Body(props: { answer: UsagesAnswer }) {
  const narrowed = useNarrowed(() => props.answer);
  const counts = () => certaintyCounts(narrowed());
  const hits = useListed(() => props.answer, narrowed);
  const bridges = useBridges(() => props.answer);
  const selectedPlace = () => {
    const hit = hits()[selectedHit()];
    return hit ? listedPlace(props.answer, hit) : undefined;
  };
  const open = useOpener();
  const pick = usePicker();
  const back = useBack(() => open(props.answer.symbol));
  useUsagesKeys({
    step: (step) => setSelectedHit(nextHit(selectedHit(), step, hits().length)),
    open: () => open(selectedPlace() ?? props.answer.symbol),
  });
  return (
    <div class={styles.screen}>
      <section class={styles.main}>
        <Toolbar onBack={back} counts={counts()} />
        <GraphView
          answer={props.answer}
          picked={previewAnswer()?.symbol.id ?? null}
          marked={selectedPlace()?.id ?? null}
          onPick={pick}
          onOpen={(card) => !card.focus && moveUsages(card.place.id)}
        />
        <Splitter pane={hitsHeight} orientation={ORIENTATION.horizontal} side={SIDE.after} />
        <HitList answer={props.answer} hits={hits()} bridges={bridges()} counts={counts()} />
      </section>
      <SidePanel
        answer={previewAnswer() ?? props.answer}
        onOpen={() => open((previewAnswer() ?? props.answer).symbol)}
      />
    </div>
  );
}

/** What the screen shows while the answer is awaited or after a failure: the toolbar, so the way
 * back stays, above the message. Without an answer the way back leads to the symbol in focus. */
function Waiting(props: { children: JSX.Element }) {
  const back = useBack(() => {
    const project = activeProject();
    const symbol = focusSymbol();
    if (project !== null && symbol !== null) {
      void openOriginInExplorer(project, symbol);
    }
  });
  return (
    <div class={styles.screen}>
      <section class={styles.main}>
        <Toolbar onBack={back} counts={certaintyCounts([])} />
        {props.children}
      </section>
    </div>
  );
}

/** Screen 6, the usages of one symbol: graph, hit list and side panel (blueprint B.6, mock
 * `Usages.dc.html`). */
export function UsagesScreen() {
  useReading();
  return (
    <Switch>
      <Match when={activeProject() === null}>
        <Message
          title={t(I18N_KEYS.USAGES_NO_PROJECT_TITLE)}
          text={t(I18N_KEYS.USAGES_NO_PROJECT_TEXT)}
        />
      </Match>
      <Match when={focusSymbol() === null}>
        <Message
          title={t(I18N_KEYS.USAGES_NO_SYMBOL_TITLE)}
          text={t(I18N_KEYS.USAGES_NO_SYMBOL_TEXT)}
        />
      </Match>
      <Match when={usagesFailure()}>
        {(failure) => (
          <Waiting>
            <Message text={failureText(failure())} code={failure().code} alert />
          </Waiting>
        )}
      </Match>
      <Match when={usagesAnswer()}>{(answer) => <Body answer={answer()} />}</Match>
      <Match when={usagesLoading()}>
        <Waiting>
          <Message text={t(I18N_KEYS.USAGES_LOADING)} />
        </Waiting>
      </Match>
    </Switch>
  );
}
