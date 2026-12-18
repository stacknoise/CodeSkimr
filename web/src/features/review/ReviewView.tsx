import { createEffect, type JSX, on, Show, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { aiStatus } from "../explain/aiSetup";
import { ReviewResultView } from "./ReviewResult";
import { ReviewRunning } from "./ReviewRunning";
import { ReviewStart } from "./ReviewStart";
import {
  cancelReview,
  loadReviewCode,
  loadReviewPreview,
  reviewAgain,
  reviewBack,
  reviewEntry,
  startReview,
} from "./review";
import styles from "./Review.module.css";

/** What the tab shows: the running view, the result or the start page. */
const SHOWN = { running: "running", result: "result", start: "start" } as const;

/** The three views of one symbol of one project. */
function Views(props: { project: number; symbol: number; unit?: JSX.Element }) {
  const entry = () => reviewEntry(props.project, props.symbol);
  const shown = () => {
    if (entry().running) {
      return SHOWN.running;
    }
    return entry().result !== null && !entry().again ? SHOWN.result : SHOWN.start;
  };
  return (
    <>
      <LoadFailure failure={entry().failure} fallback={I18N_KEYS.REVIEW_FAILED} />
      <Show when={shown() === SHOWN.running}>
        <ReviewRunning
          since={entry().since ?? Date.now()}
          canCancel={entry().id !== null}
          onCancel={() => void cancelReview(props.project, props.symbol)}
        />
      </Show>
      <Show when={shown() === SHOWN.result ? entry().result : null}>
        {(result) => (
          <ReviewResultView
            result={result()}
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

/** The tab "AI code review" of a symbol (ADR 0257, mocks 111 A, 112 and 113 B): the start page that
 * shows exactly what is sent, the running view and the result. Opening it sends nothing. The result
 * is held in memory until the program ends and never stored. `unit` is the choice of files of a
 * module or a namespace (ADR 0257 point 3), shown on the start page. */
export function ReviewView(props: { symbol: number; unit?: JSX.Element }): JSX.Element {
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
  return (
    <Show when={ready() ? activeProject() : null}>
      {(project) => (
        <div class={styles.view}>
          <Views project={project()} symbol={props.symbol} unit={props.unit} />
        </div>
      )}
    </Show>
  );
}

/** The tooltip of the tab while no AI is set up (mock 110); `undefined` once the review can be used. */
export function reviewTabOff(): string | undefined {
  return aiStatus()?.ready === true ? undefined : t(I18N_KEYS.REVIEW_TAB_OFF);
}
