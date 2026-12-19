import { createEffect, type JSX, on, onCleanup, Show, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { setReviewOpener, setReviewTabSymbol } from "../alerts/review";
import type { Target } from "../annotations/types";
import { aiStatus } from "../explain/aiSetup";
import { openReviewTab } from "./open";
import { ReviewResultView } from "./ReviewResult";
import { ReviewRunning } from "./ReviewRunning";
import { ReviewStart } from "./ReviewStart";
import {
  cancelReview,
  loadReviewCode,
  loadReviewPreview,
  reviewAgain,
  reviewBack,
  type ReviewEntry,
  reviewEntry,
  startReview,
} from "./review";
import styles from "./Review.module.css";

/** The jump of the message panel opens the result through this tab. */
setReviewOpener(openReviewTab);

/** What the tab shows: the running view, the result or the start page. */
const SHOWN = { running: "running", result: "result", start: "start" } as const;

/** Which of the three views an entry shows. */
function shownOf(entry: ReviewEntry): (typeof SHOWN)[keyof typeof SHOWN] {
  if (entry.running) {
    return SHOWN.running;
  }
  return entry.result !== null && !entry.again ? SHOWN.result : SHOWN.start;
}

/** The running view with its facts from the entry. */
function RunningPage(props: { project: number; symbol: number }) {
  const entry = () => reviewEntry(props.project, props.symbol);
  return (
    <ReviewRunning
      since={entry().since ?? Date.now()}
      canCancel={entry().id !== null}
      onCancel={() => void cancelReview(props.project, props.symbol)}
    />
  );
}

/** The three views of one symbol of one project. */
function Views(props: {
  project: number;
  symbol: number;
  target?: Target | undefined;
  unit?: JSX.Element;
}) {
  const entry = () => reviewEntry(props.project, props.symbol);
  const shown = () => shownOf(entry());
  return (
    <>
      <LoadFailure failure={entry().failure} fallback={I18N_KEYS.REVIEW_FAILED} />
      <Show when={shown() === SHOWN.running}>
        <RunningPage project={props.project} symbol={props.symbol} />
      </Show>
      <Show when={shown() === SHOWN.result ? entry().result : null}>
        {(result) => (
          <ReviewResultView
            result={result()}
            target={props.target}
            onAgain={() => reviewAgain(props.project, props.symbol)}
          />
        )}
      </Show>
      <Show when={shown() === SHOWN.start}>
        <ReviewStart
          project={props.project}
          symbol={props.symbol}
          hasResult={entry().result !== null}
          starting={entry().running}
          unit={props.unit}
          onStart={() => void startReview(props.project, props.symbol)}
          onBack={() => reviewBack(props.project, props.symbol)}
        />
      </Show>
    </>
  );
}

/** Tells the message panel which symbol shows its tab, so that a review that finishes under the
 * eyes of the person gets no entry (ADR 0257 point 9). */
function useShownSymbol(name: () => string | undefined): void {
  createEffect(() => {
    const open = activeProject();
    const shown = name();
    if (open !== null && shown !== undefined) {
      setReviewTabSymbol(open, shown);
      onCleanup(() => setReviewTabSymbol(open, null));
    }
  });
}

/** The tab "AI code review" of a symbol (ADR 0257, mocks 111 A, 112 and 113 B): the start page that
 * shows exactly what is sent, the running view and the result. Opening it sends nothing. The result
 * is held in memory until the program ends and never stored. `unit` is the choice of files of a
 * module or a namespace (ADR 0257 point 3), shown on the start page. */
export function ReviewView(props: {
  symbol: number;
  /** The symbol as the annotations name it; a finding can become a task of it. */
  target?: Target | undefined;
  unit?: JSX.Element;
}): JSX.Element {
  const ready = () => aiStatus()?.ready === true;
  // The code with its colours is read once per symbol, for the result and the running view.
  createEffect(
    on(
      () => [activeProject(), props.symbol] as const,
      ([open, symbol]) => {
        if (open !== null) {
          void loadReviewCode(open, symbol);
        }
      },
    ),
  );
  // The preview serves the start page and the running view; it also finds a review that runs from
  // before (started in another window).
  createEffect(() => {
    const open = activeProject();
    const symbol = props.symbol;
    if (open !== null && ready()) {
      untrack(() => void loadReviewPreview(open, symbol));
    }
  });
  useShownSymbol(() => props.target?.name);
  return (
    <Show when={ready() ? activeProject() : null}>
      {(project) => (
        <div class={styles.view}>
          <Views
            project={project()}
            symbol={props.symbol}
            target={props.target}
            unit={props.unit}
          />
        </div>
      )}
    </Show>
  );
}

/** The tooltip of the tab while no AI is set up (mock 110); `undefined` once the review can be used. */
export function reviewTabOff(): string | undefined {
  return aiStatus()?.ready === true ? undefined : t(I18N_KEYS.REVIEW_TAB_OFF);
}
