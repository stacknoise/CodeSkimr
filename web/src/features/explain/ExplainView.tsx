import { createEffect, type JSX, onMount, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { onExportPage } from "../../shared/ui/exportPage";
import { ExportExplanationView } from "./ExportExplanation";
import { explainOffered, sequenceOffered } from "./offered";
import { projectBusy } from "../projects/busy";
import { languageName } from "../projects/format";
import { Button } from "../../shared/ui/Button";
import { AiView } from "./AiView";
import { CodeLines } from "./CodeLines";
import { SplitColumns } from "./SplitColumns";
import { aiStatus, loadAiStatus } from "./aiSetup";
import { ChooseView } from "./ChooseView";
import {
  CALLABLE_KINDS,
  EXPLAINABLE_KINDS,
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
import { inHead, inNode, nodeAtLine } from "./link";
import type { ExplainAnswer } from "./types";
import styles from "./Explain.module.css";

/** The code of the symbol; the lines of the marked node are marked, a click on a line marks its
 * node. */
function Code(props: { answer: ExplainAnswer }) {
  return (
    <CodeLines
      answer={props.answer}
      links={{
        on: (line) => inNode(props.answer.flow.nodes, markedNode(), line),
        head: (line) => inHead(props.answer.flow.nodes, markedNode(), line),
        pick: (line) => markNode(nodeAtLine(props.answer.flow.nodes, line)),
      }}
    />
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
                <div class={styles.warn}>
                  {t(
                    CALLABLE_KINDS.includes(props.answer.kind)
                      ? I18N_KEYS.EXPLAIN_FLOW_OFF
                      : I18N_KEYS.EXPLAIN_FLOW_OFF_KIND,
                  )}
                </div>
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
export function ExplainView(props: { symbol: number; kind: string }) {
  onMount(() => void loadAiStatus());
  createEffect(() => {
    const project = activeProject();
    // Reads again when a scan starts or ends: it may have changed the code and the lines.
    projectBusy(project);
    if (project !== null) {
      void loadExplanation(project, props.symbol, CALLABLE_KINDS.includes(props.kind));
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

/** The part "Explanation": the live view in the app, the kept text in an export. */
function ExplainPart(props: { symbol: number; kind: string }) {
  return (
    <Show when={onExportPage()} fallback={<ExplainView symbol={props.symbol} kind={props.kind} />}>
      <ExportExplanationView symbol={props.symbol} />
    </Show>
  );
}

/** The tab bar of the parts; with a single part there is nothing to switch, so it is left out. */
function PartBar(props: { tabs: TabItem<Part>[]; current: Part }) {
  return (
    <Show when={props.tabs.length > 1}>
      <TabBar
        tabs={props.tabs}
        current={props.current}
        idPrefix={PART_ID_PREFIX}
        label={t(I18N_KEYS.EXPLAIN_TABS_LABEL)}
        onSelect={showPart}
      />
    </Show>
  );
}

/** The switch "Source | Explanation | Sequence" of a selected symbol: the source as given, the
 * explanation (every type, function and declaration, ADR 0228) or the sequence of the calls (a
 * function, method or constructor only, ADR 0158). Namespaces and modules show the source alone. */
export function CodeParts(props: { symbol: number; kind: string; source: JSX.Element }) {
  const callable = () => CALLABLE_KINDS.includes(props.kind);
  const explainable = () => EXPLAINABLE_KINDS.includes(props.kind);
  const why = () => (callable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF));
  const whyNot = () => (explainable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF_KIND));
  const part = (): Part => {
    const chosen = shownPart();
    const fits =
      (chosen === PART.explain && explainable()) || (chosen === PART.sequence && callable());
    return fits ? chosen : PART.source;
  };
  const tabs = (): TabItem<Part>[] => [
    {
      id: PART.source,
      label: t(onExportPage() ? I18N_KEYS.EXPLAIN_TAB_OVERVIEW : I18N_KEYS.EXPLAIN_TAB_SOURCE),
    },
    ...(explainOffered(props.symbol)
      ? [{ id: PART.explain, label: t(I18N_KEYS.EXPLAIN_TAB_EXPLAIN), off: whyNot() }]
      : []),
    ...(sequenceOffered()
      ? [{ id: PART.sequence, label: t(I18N_KEYS.SEQUENCE_TAB), off: why() }]
      : []),
  ];
  return (
    <>
      <PartBar tabs={tabs()} current={part()} />
      <Show
        when={part() === PART.explain}
        fallback={
          <Show when={part() === PART.sequence} fallback={props.source}>
            <SequenceView symbol={props.symbol} />
          </Show>
        }
      >
        <ExplainPart symbol={props.symbol} kind={props.kind} />
      </Show>
    </>
  );
}

/** The switch "Overview | Explanation" of a type chosen in the tree: the overview (documentation,
 * metrics and member table, given as `overview`) or the explanation of the whole type (ADR 0228). */
export function TypeParts(props: { symbol: number; kind: string; overview: JSX.Element }) {
  const explainable = () => EXPLAINABLE_KINDS.includes(props.kind);
  const part = (): Part =>
    shownPart() === PART.explain && explainable() ? PART.explain : PART.source;
  const tabs = (): TabItem<Part>[] => [
    { id: PART.source, label: t(I18N_KEYS.EXPLAIN_TAB_OVERVIEW) },
    ...(explainOffered(props.symbol)
      ? [
          {
            id: PART.explain,
            label: t(I18N_KEYS.EXPLAIN_TAB_EXPLAIN),
            off: explainable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF_KIND),
          },
        ]
      : []),
  ];
  return (
    <>
      <PartBar tabs={tabs()} current={part()} />
      <Show when={part() === PART.explain} fallback={props.overview}>
        <ExplainPart symbol={props.symbol} kind={props.kind} />
      </Show>
    </>
  );
}
