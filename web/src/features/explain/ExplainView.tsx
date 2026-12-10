import { createEffect, createMemo, For, type JSX, onMount, Show } from "solid-js";
import syntax from "../../shared/code/Syntax.module.css";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { projectBusy } from "../projects/busy";
import { languageName } from "../projects/format";
import type { Segment } from "../explorer/segments";
import { Button } from "../../shared/ui/Button";
import { AiView } from "./AiView";
import { SplitColumns } from "./SplitColumns";
import { aiStatus, loadAiStatus } from "./aiSetup";
import { ChooseView } from "./ChooseView";
import {
  ATTRIBUTE,
  CALLABLE_KINDS,
  PANE_WIDTH_VAR,
  PART,
  PART_ID_PREFIX,
  PIXEL_UNIT,
  type Part,
  VIEW,
} from "./consts";
import { explainWidth } from "./panes";
import {
  choosingView,
  explainFailure,
  explainView,
  flowOff,
  explaining,
  explanation,
  loadExplanation,
  markedNode,
  markNode,
  setChoosingView,
  shownPart,
  showPart,
} from "./explain";
import { FlowDiagram } from "./FlowDiagram";
import { SequenceView } from "../sequence/SequenceView";
import { inHead, inNode, linePieces, nodeAtLine } from "./link";
import type { ExplainAnswer } from "./types";
import styles from "./Explain.module.css";

/** The colour class of a piece; plain code has none. */
const colourOf = (piece: Segment): string | undefined =>
  piece.tokenClass === null ? undefined : syntax[piece.tokenClass];

/** The text of one line in the colours of its tokens. */
function Pieces(props: { line: Segment[] }) {
  return (
    <span class={styles.text}>
      <For each={props.line}>{(piece) => <span class={colourOf(piece)}>{piece.text}</span>}</For>
    </span>
  );
}

/** The code of the symbol, line by line; the lines of the marked node are marked, a click on a line
 * marks its node. */
function Code(props: { answer: ExplainAnswer }) {
  const pieces = createMemo(() => linePieces(props.answer.lines, props.answer.tokens));
  return (
    <div class={styles.code}>
      <For each={pieces()}>
        {(line, index) => {
          const number = () => props.answer.first_line + index();
          return (
            <div
              class={cx(
                styles.line,
                inNode(props.answer.flow.nodes, markedNode(), number()) && styles.lineOn,
                inHead(props.answer.flow.nodes, markedNode(), number()) && styles.lineHead,
              )}
              {...{ [ATTRIBUTE.line]: number() }}
              onClick={() => markNode(nodeAtLine(props.answer.flow.nodes, number()))}
            >
              <span class={styles.number}>{number()}</span>
              <Pieces line={line} />
            </div>
          );
        }}
      </For>
    </div>
  );
}

/** The notes under the head: a changed file, a diagram larger than the limit, a cut code. */
function Notes(props: { answer: ExplainAnswer }) {
  const count = () => props.answer.flow.nodes.length;
  return (
    <>
      <Show when={props.answer.stale === true}>
        <div class={styles.warn} role="alert">
          {t(I18N_KEYS.EXPLAIN_STALE)}
        </div>
      </Show>
      <Show when={count() > props.answer.flow.max_nodes}>
        <div class={styles.warn}>
          {t(I18N_KEYS.EXPLAIN_TOO_BIG, { count: count(), max: props.answer.flow.max_nodes })}
        </div>
      </Show>
      <Show when={props.answer.truncated}>
        <div class={styles.warn}>{t(I18N_KEYS.EXPLAIN_TRUNCATED)}</div>
      </Show>
    </>
  );
}

function Columns(props: { answer: ExplainAnswer }) {
  return (
    <SplitColumns
      language={props.answer.language}
      source={
        <>
          <Code answer={props.answer} />
          <p class={styles.note}>{t(I18N_KEYS.EXPLAIN_FLOW_NOTE)}</p>
        </>
      }
    >
      <section class={styles.column}>
        <h4>
          {t(I18N_KEYS.EXPLAIN_FLOW_HEADING)}
          <span class={styles.badge}>
            {t(I18N_KEYS.EXPLAIN_FLOW_BADGE, { count: props.answer.flow.nodes.length })}
          </span>
        </h4>
        <div class={styles.canvas}>
          <FlowDiagram answer={props.answer} marked={markedNode()} onPick={markNode} />
        </div>
      </section>
    </SplitColumns>
  );
}

/** The view that is shown: the AI explanation while it is set up and chosen, or the only one that
 * works for a language without a flow diagram; else the flow diagram. */
function shownView() {
  const aiReady = aiStatus()?.ready === true;
  return aiReady && (explainView() === VIEW.ai || flowOff()) ? VIEW.ai : VIEW.flow;
}

/** The bar with the shown view and the button that opens the dialog. */
function ViewBar() {
  return (
    <div class={styles.bar}>
      <span class={styles.dim}>{t(I18N_KEYS.EXPLAIN_VIEW_LABEL)}</span>
      <span class={styles.current}>
        {t(shownView() === VIEW.ai ? I18N_KEYS.EXPLAIN_VIEW_AI : I18N_KEYS.EXPLAIN_VIEW_FLOW)}
      </span>
      <Button title={t(I18N_KEYS.EXPLAIN_CHOOSE_TIP)} onClick={() => setChoosingView(true)}>
        {t(I18N_KEYS.EXPLAIN_CHOOSE)}
      </Button>
    </div>
  );
}

/** The notes and the view that is chosen: the flow diagram or the AI explanation. */
function Shown(props: { answer: ExplainAnswer }) {
  return (
    <>
      <Notes answer={props.answer} />
      <Show
        when={shownView() === VIEW.ai}
        fallback={
          <Show
            when={!flowOff()}
            fallback={
              <>
                <div class={styles.warn}>{t(I18N_KEYS.EXPLAIN_FLOW_OFF)}</div>
                <Code answer={props.answer} />
              </>
            }
          >
            <Columns answer={props.answer} />
          </Show>
        }
      >
        <AiView answer={props.answer} source={<Code answer={props.answer} />} />
      </Show>
    </>
  );
}

/** The tab "Explanation" of a function, method or constructor (ADR 0158, mock 53): the view
 * chosen in the dialog (the flow diagram so far) next to the code, linked line by line. */
export function ExplainView(props: { symbol: number }) {
  onMount(() => void loadAiStatus());
  createEffect(() => {
    const project = activeProject();
    // Reads again when a scan starts or ends: it may have changed the code and the lines.
    projectBusy(project);
    if (project !== null) {
      void loadExplanation(project, props.symbol);
    }
  });
  const shown = () => {
    const answer = explanation();
    return answer !== null && answer.symbol === props.symbol ? answer : null;
  };
  return (
    <div class={styles.view}>
      <ViewBar />
      <LoadFailure failure={explainFailure()} fallback={I18N_KEYS.EXPLAIN_FAILED} />
      <Show
        when={shown()}
        fallback={
          <Show when={explaining()}>
            <p class={styles.dim}>{t(I18N_KEYS.EXPLAIN_LOADING)}</p>
          </Show>
        }
      >
        {(answer) => <Shown answer={answer()} />}
      </Show>
      <Show when={choosingView()}>
        <ChooseView />
      </Show>
    </div>
  );
}

/** The source, or the sequence of the calls if that tab is chosen. */
function Other(props: { symbol: number; source: JSX.Element }) {
  return (
    <Show when={shownPart() === PART.sequence} fallback={props.source}>
      <SequenceView symbol={props.symbol} />
    </Show>
  );
}

/** The switch "Source | Explanation | Sequence" of a selected function, method or constructor: the source
 * as given or the explanation (ADR 0158). Other symbols show the source alone. */
export function CodeParts(props: { symbol: number; kind: string; source: JSX.Element }) {
  const callable = () => CALLABLE_KINDS.includes(props.kind);
  const why = () => (callable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF));
  const tabs = (): TabItem<Part>[] => [
    { id: PART.source, label: t(I18N_KEYS.EXPLAIN_TAB_SOURCE) },
    { id: PART.explain, label: t(I18N_KEYS.EXPLAIN_TAB_EXPLAIN), off: why() },
    { id: PART.sequence, label: t(I18N_KEYS.SEQUENCE_TAB), off: why() },
  ];
  return (
    <>
      <TabBar
        tabs={tabs()}
        current={callable() ? shownPart() : PART.source}
        idPrefix={PART_ID_PREFIX}
        label={t(I18N_KEYS.EXPLAIN_TABS_LABEL)}
        onSelect={showPart}
      />
      <Show
        when={callable() && shownPart() === PART.explain}
        fallback={
          <Show when={callable()} fallback={props.source}>
            <Other symbol={props.symbol} source={props.source} />
          </Show>
        }
      >
        <ExplainView symbol={props.symbol} />
      </Show>
    </>
  );
}
