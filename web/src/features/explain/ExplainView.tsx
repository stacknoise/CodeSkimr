import { createEffect, type JSX, Match, onMount, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { onExportPage } from "../../shared/ui/exportPage";
import { ExportExplanationView } from "./ExportExplanation";
import { explainOffered, reviewableKind, reviewOffered, sequenceOffered } from "./offered";
import { projectBusy } from "../projects/busy";
import { languageName } from "../projects/format";
import { Button } from "../../shared/ui/Button";
import { AgentText } from "../agentexplain/AgentText";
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
  UNIT_KINDS,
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
import type { Target } from "../annotations/types";
import { ReviewView, reviewTabOff } from "../review/ReviewView";
import { ReviewUnit } from "../review/ReviewUnit";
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
      <Show when={activeProject()}>
        {(project) => <AgentText project={project()} symbol={props.symbol} />}
      </Show>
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

/** Reads how the AI is set up, which decides whether the tab "AI code review" is on; an export has
 * no server to ask. */
function loadStatusForReview(): void {
  if (reviewOffered()) {
    void loadAiStatus();
  }
}

/** The content of the part that is chosen; `fallback` is the source or the overview. */
function PartBody(props: {
  part: Part;
  symbol: number;
  kind: string;
  target?: Target | undefined;
  fallback: JSX.Element;
}) {
  const project = activeProject;
  return (
    <Switch fallback={props.fallback}>
      <Match when={props.part === PART.explain}>
        <ExplainPart symbol={props.symbol} kind={props.kind} />
      </Match>
      <Match when={props.part === PART.review}>
        <ReviewView
          symbol={props.symbol}
          target={props.target}
          unit={
            UNIT_KINDS.includes(props.kind) && project() !== null ? (
              <ReviewUnit project={project() ?? 0} symbol={props.symbol} />
            ) : undefined
          }
        />
      </Match>
      <Match when={props.part === PART.sequence}>
        <SequenceView symbol={props.symbol} />
      </Match>
    </Switch>
  );
}

/** The tab bar and the part that is chosen; `children` is the source or the overview. */
function Parts(props: {
  tabs: TabItem<Part>[];
  part: Part;
  symbol: number;
  kind: string;
  target?: Target | undefined;
  children: JSX.Element;
}) {
  return (
    <>
      <PartBar tabs={props.tabs} current={props.part} />
      <PartBody
        part={props.part}
        symbol={props.symbol}
        kind={props.kind}
        target={props.target}
        fallback={props.children}
      />
    </>
  );
}

/** The tab "AI code review" (ADR 0257): greyed with its reason while no AI is set up or the kind
 * has no code of its own. */
function reviewTab(reviewable: boolean): TabItem<Part> {
  return {
    id: PART.review,
    label: t(I18N_KEYS.REVIEW_TAB),
    off: reviewable ? reviewTabOff() : t(I18N_KEYS.REVIEW_TAB_OFF_KIND),
  };
}

/** The part of a symbol's pane that is shown: the chosen one if its kind has it, else the source. */
function codePartOf(kind: string): Part {
  const chosen = shownPart();
  const explainable = EXPLAINABLE_KINDS.includes(kind);
  const fits =
    (chosen === PART.explain && explainable) ||
    (chosen === PART.sequence && CALLABLE_KINDS.includes(kind)) ||
    (chosen === PART.review && reviewableKind(kind) && reviewTabOff() === undefined);
  return fits ? chosen : PART.source;
}

/** The switch "Source | Explanation | Sequence | AI code review" of a selected symbol: the source as given, the
 * explanation (every type, function and declaration, ADR 0228) or the sequence of the calls (a
 * function, method or constructor only, ADR 0158). Namespaces and modules show the source alone. */
export function CodeParts(props: {
  symbol: number;
  kind: string;
  /** The symbol as the annotations name it, for a task made of a finding of the review. */
  target?: Target | undefined;
  source: JSX.Element;
}) {
  onMount(loadStatusForReview);
  const callable = () => CALLABLE_KINDS.includes(props.kind);
  const explainable = () => EXPLAINABLE_KINDS.includes(props.kind);
  const why = () => (callable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF));
  const whyNot = () => (explainable() ? undefined : t(I18N_KEYS.EXPLAIN_TAB_OFF_KIND));
  const part = (): Part => codePartOf(props.kind);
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
    ...(reviewOffered() ? [reviewTab(reviewableKind(props.kind))] : []),
  ];
  return (
    <Parts
      tabs={tabs()}
      part={part()}
      symbol={props.symbol}
      kind={props.kind}
      target={props.target}
    >
      {props.source}
    </Parts>
  );
}

/** The part of a type's pane that is shown: the explanation or the review if chosen and possible. */
function typePartOf(kind: string): Part {
  const chosen = shownPart();
  if (chosen === PART.explain && EXPLAINABLE_KINDS.includes(kind)) {
    return chosen;
  }
  const review = chosen === PART.review && reviewableKind(kind) && reviewTabOff() === undefined;
  return review ? chosen : PART.source;
}

/** The switch "Overview | Explanation" of a type chosen in the tree: the overview (documentation,
 * metrics and member table, given as `overview`) or the explanation of the whole type (ADR 0228). */
export function TypeParts(props: {
  symbol: number;
  kind: string;
  target?: Target | undefined;
  overview: JSX.Element;
}) {
  onMount(loadStatusForReview);
  const explainable = () => EXPLAINABLE_KINDS.includes(props.kind);
  const part = (): Part => typePartOf(props.kind);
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
    ...(reviewOffered() ? [reviewTab(reviewableKind(props.kind))] : []),
  ];
  return (
    <Parts
      tabs={tabs()}
      part={part()}
      symbol={props.symbol}
      kind={props.kind}
      target={props.target}
    >
      {props.overview}
    </Parts>
  );
}
