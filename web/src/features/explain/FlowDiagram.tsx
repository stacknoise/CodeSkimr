import { createMemo, For, Show } from "solid-js";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import {
  ARROW,
  ARROW_HEAD,
  ARROW_ID,
  ARROW_URL,
  ATTRIBUTE,
  CORNER,
  GEOMETRY,
  HALF,
  NODE,
  PICK_KEYS,
  POINT_SEPARATOR,
  ROLE_BUTTON,
} from "./consts";
import { unfold, unfolded } from "./explain";
import { type ShownNode, analyse, foldFlow } from "./fold";
import { labelOf } from "./link";
import { type Arrow, type Box, layoutFlow } from "./layout";
import type { ExplainAnswer, FlowEdge } from "./types";
import styles from "./Explain.module.css";

/** The word on an edge; the edges that only go on carry none. */
const EDGE_WORD: Partial<Record<FlowEdge["kind"], MessageKey>> = {
  yes: I18N_KEYS.EXPLAIN_EDGE_YES,
  no: I18N_KEYS.EXPLAIN_EDGE_NO,
  case: I18N_KEYS.EXPLAIN_EDGE_CASE,
  handler: I18N_KEYS.EXPLAIN_EDGE_HANDLER,
};

/** The text of a box: Start and End are words, the others the first line of their code. */
function textOf(node: ShownNode, answer: ExplainAnswer): string {
  if (node.kind === NODE.folded) {
    return t(I18N_KEYS.EXPLAIN_NODE_FOLDED, { count: node.hidden ?? 0 });
  }
  if (node.kind === NODE.start) {
    return t(I18N_KEYS.EXPLAIN_NODE_START);
  }
  if (node.kind === NODE.end) {
    return t(I18N_KEYS.EXPLAIN_NODE_END);
  }
  const text = labelOf(node, answer.lines, answer.first_line);
  if (text !== "") {
    return text;
  }
  return node.kind === NODE.guard ? t(I18N_KEYS.EXPLAIN_NODE_TRY) : t(I18N_KEYS.EXPLAIN_NODE_EMPTY);
}

/** The outline of a box: a pill for the start and the end, a hexagon for a decision or a loop head,
 * a rectangle for the rest. */
function Shape(props: { box: Box }) {
  const b = () => props.box;
  const slant = GEOMETRY.boxHeight / HALF;
  const points = () =>
    [
      [b().x + slant, b().y],
      [b().x + b().width - slant, b().y],
      [b().x + b().width, b().y + b().height / HALF],
      [b().x + b().width - slant, b().y + b().height],
      [b().x + slant, b().y + b().height],
      [b().x, b().y + b().height / HALF],
    ]
      .map((point) => point.join(POINT_SEPARATOR))
      .join(TEXT_SPACE);
  return (
    <Show
      when={b().kind === NODE.decision || b().kind === NODE.loop}
      fallback={
        <rect
          x={b().x}
          y={b().y}
          width={b().width}
          height={b().height}
          rx={b().kind === NODE.start || b().kind === NODE.end ? slant : CORNER}
        />
      }
    >
      <polygon points={points()} />
    </Show>
  );
}

/** A click on a box marks its lines; a click on a folded one opens the branch it hides. */
function pickNode(node: ShownNode, mark: (index: number) => void): void {
  if (node.owner === undefined) {
    mark(node.id);
  } else {
    unfold(node.owner);
  }
}

/** One box with its text; a click or Enter marks it and its lines, and opens it if it is folded. */
function Node(props: {
  box: Box;
  node: ShownNode;
  answer: ExplainAnswer;
  marked: boolean;
  onPick: (index: number) => void;
}) {
  const text = () => textOf(props.node, props.answer);
  const pickable = () => props.box.kind !== NODE.start && props.box.kind !== NODE.end;
  const pick = () => pickNode(props.node, props.onPick);
  return (
    <g
      class={cx(styles.node, styles[props.box.kind], props.marked && styles.marked)}
      role={pickable() ? ROLE_BUTTON : undefined}
      tabindex={pickable() ? 0 : undefined}
      aria-pressed={pickable() && props.node.owner === undefined ? props.marked : undefined}
      {...{ [ATTRIBUTE.node]: props.node.id }}
      onClick={() => pickable() && pick()}
      onKeyDown={(event) => {
        if (pickable() && PICK_KEYS.includes(event.key)) {
          event.preventDefault();
          pick();
        }
      }}
    >
      <title>{text()}</title>
      <Shape box={props.box} />
      <text
        x={props.box.x + props.box.width / HALF}
        y={props.box.y + props.box.height / HALF}
        text-anchor="middle"
        dominant-baseline="central"
      >
        {text()}
      </text>
    </g>
  );
}

/** One edge: the curve with an arrow head and, for a branch, its word. */
function Edge(props: { arrow: Arrow }) {
  const word = () => EDGE_WORD[props.arrow.kind];
  return (
    <>
      <path class={styles.edge} d={props.arrow.path} marker-end={ARROW_URL} />
      <Show when={word()}>
        {(key) => (
          <text
            class={styles.edgeWord}
            x={props.arrow.labelX}
            y={props.arrow.labelY}
            text-anchor={props.arrow.labelAnchor}
            dominant-baseline="central"
          >
            {t(key())}
          </text>
        )}
      </Show>
    </>
  );
}

/** The arrow head of the edges. */
function Defs() {
  return (
    <defs>
      <marker
        id={ARROW_ID}
        viewBox={`0 0 ${ARROW.box} ${ARROW.box}`}
        refX={ARROW.refX}
        refY={ARROW.refY}
        markerWidth={ARROW.size}
        markerHeight={ARROW.size}
        orient="auto"
      >
        <path d={ARROW_HEAD} class={styles.head} />
      </marker>
    </defs>
  );
}

/** The flow diagram of the answer (mock 53c): top-down, boxes linked to the lines of the code. */
export function FlowDiagram(props: {
  answer: ExplainAnswer;
  marked: number | null;
  onPick: (index: number) => void;
}) {
  const found = createMemo(() => analyse(props.answer.flow.nodes, props.answer.flow.edges));
  const shown = createMemo(() => foldFlow(props.answer.flow, unfolded(), found()));
  const picture = createMemo(() => layoutFlow(shown().nodes, shown().edges));
  return (
    <svg
      class={styles.diagram}
      viewBox={`0 0 ${picture().width} ${picture().height}`}
      width={picture().width}
      height={picture().height}
      role="group"
      aria-label={t(I18N_KEYS.EXPLAIN_FLOW_LABEL, { name: props.answer.name })}
    >
      <Defs />
      <For each={picture().arrows}>{(arrow) => <Edge arrow={arrow} />}</For>
      <For each={picture().boxes}>
        {(box) => (
          <Node
            box={box}
            node={shown().nodes[box.index] as ShownNode}
            answer={props.answer}
            marked={props.marked === shown().nodes[box.index]?.id}
            onPick={props.onPick}
          />
        )}
      </For>
    </svg>
  );
}
