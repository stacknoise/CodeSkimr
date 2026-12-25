import { createMemo, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { CUT_MARK, TWICE } from "../sequence/consts";
import { CallPanel } from "../sequence/CallPanel";
import { clipEnd } from "../../shared/text/clip";
import {
  FLOW,
  FLOW_FULL,
  FLOW_MIN,
  FLOW_NAME_CHARS,
  KIND_TEXT,
  NO_LAYER,
  PATH_DATA,
} from "./consts";
import { layoutFlow, type Flow, type FlowEdge, type FlowNode } from "./flow";
import { shortEnd } from "./model";
import { usePickedStep } from "./picked";
import type { PathAnswer, RouteOut } from "./types";
import styles from "./Path.module.css";

// explorer-jump: a press on a box selects the step; the panel below it (CallPanel) links the symbols.

/** Joins the commands of an SVG path: a command letter and its point, in the order given. */
function data(...parts: [string, number, number][]): string {
  return parts
    .map(([command, x, y]) => command + [x, y].join(PATH_DATA.space))
    .join(PATH_DATA.space);
}

/** The curve of one arrow from the right edge of a box to the left edge of the next. */
function curve(edge: FlowEdge): string {
  const lead = Math.min(FLOW.curve, (edge.toX - edge.fromX) / TWICE);
  return data(
    [PATH_DATA.move, edge.fromX, edge.fromY],
    [PATH_DATA.curve, edge.fromX + lead, edge.fromY],
    ["", edge.toX - lead, edge.toY],
    ["", edge.toX - FLOW.headLength, edge.toY],
  );
}

/** The arrow head: a small open "V" at the tip. */
function head(edge: FlowEdge): string {
  const base = edge.toX - FLOW.headLength;
  return data(
    [PATH_DATA.move, base, edge.toY - FLOW.headHalf],
    [PATH_DATA.line, edge.toX, edge.toY],
    [PATH_DATA.line, base, edge.toY + FLOW.headHalf],
  );
}

/** One arrow: the line, its head and the word for the kind of use; a press selects the step. */
function Arrow(props: { edge: FlowEdge; picked: boolean; onPick: () => void }) {
  const kind = () => t(KIND_TEXT[props.edge.kind] ?? I18N_KEYS.CALLPATH_KIND_CALL);
  return (
    <g
      class={styles.arrow}
      classList={{
        [styles.presumed ?? ""]: props.edge.presumed,
        [styles.picked ?? ""]: props.picked,
      }}
      onClick={props.onPick}
    >
      <path class={styles.arrowHit} d={curve(props.edge)} />
      <path class={styles.arrowLine} d={curve(props.edge)} />
      <path class={styles.arrowLine} d={head(props.edge)} />
      <text
        class={styles.arrowLabel}
        x={(props.edge.fromX + props.edge.toX) / TWICE}
        y={Math.min(props.edge.fromY, props.edge.toY) - FLOW.labelLift}
      >
        {kind()}
      </text>
    </g>
  );
}

/** The chip of a box: "Checked", or "Presumed" when the step that leads here is. */
function Chip(props: { node: FlowNode }) {
  const text = () =>
    t(props.node.presumed ? I18N_KEYS.SEQUENCE_PRESUMED : I18N_KEYS.SEQUENCE_CHECKED);
  const width = () => text().length * FLOW.labelChar + TWICE * FLOW.labelPad;
  return (
    <g class={props.node.presumed ? styles.chipPresumed : styles.chipChecked}>
      <rect
        x={props.node.x + (FLOW.boxWidth - width()) / TWICE}
        y={props.node.y + FLOW.chipY - FLOW.chipHeight / TWICE}
        width={width()}
        height={FLOW.chipHeight}
        rx={FLOW.chipRound}
      />
      <text x={props.node.x + FLOW.boxWidth / TWICE} y={props.node.y + FLOW.chipY}>
        {text()}
      </text>
    </g>
  );
}

/** The box of one symbol: its name (the whole name is the tooltip). */
function Box(props: { node: FlowNode; onPick: () => void }) {
  const name = () => props.node.place.qualified_name;
  return (
    <g class={styles.box} onClick={props.onPick}>
      <title>{name()}</title>
      <rect
        x={props.node.x}
        y={props.node.y}
        width={FLOW.boxWidth}
        height={FLOW.boxHeight}
        rx={FLOW.boxRound}
      />
      <text x={props.node.x + FLOW.boxWidth / TWICE} y={props.node.y + FLOW.nameY}>
        {clipEnd(shortEnd(name()), FLOW_NAME_CHARS, CUT_MARK)}
      </text>
      <Chip node={props.node} />
    </g>
  );
}

/** The other symbols a presumed step may reach, as one faint box under its target. */
function Ghost(props: { edge: FlowEdge; target: FlowNode }) {
  const names = () => props.edge.alternatives.map((place) => place.qualified_name);
  return (
    <Show when={props.edge.alternatives.length > 0}>
      <g class={styles.ghost}>
        <title>{names().join(PATH_DATA.newline)}</title>
        <rect
          x={props.target.x}
          y={props.target.y + FLOW.boxHeight + FLOW.ghostGap}
          width={FLOW.boxWidth}
          height={FLOW.ghostHeight}
          rx={FLOW.boxRound / TWICE}
        />
        <text
          x={props.target.x + FLOW.boxWidth / TWICE}
          y={props.target.y + FLOW.boxHeight + FLOW.ghostGap + FLOW.ghostHeight / TWICE}
        >
          {clipEnd(shortEnd(names()[0] ?? ""), FLOW_NAME_CHARS, CUT_MARK)}
        </text>
      </g>
    </Show>
  );
}

/** The lanes: one band per layer, with its name in the corner. */
function Lanes(props: { flow: Flow }) {
  return (
    <For each={props.flow.lanes}>
      {(lane, at) => (
        <g class={styles.lane} classList={{ [styles.laneOdd ?? ""]: at() % TWICE === 1 }}>
          <rect x={0} y={lane.y} width={FLOW_FULL} height={FLOW.laneHeight} />
          <text x={FLOW.laneLabelX} y={lane.y + FLOW.laneLabelY}>
            {lane.layer === NO_LAYER ? t(I18N_KEYS.CALLPATH_FLOW_NO_LAYER) : lane.layer}
          </text>
        </g>
      )}
    </For>
  );
}

/** The arrows of the steps, each with the faint box of the symbols a presumed step may reach. */
function Steps(props: { flow: Flow; picked: number | null; onPick: (number: number) => void }) {
  return (
    <For each={props.flow.edges}>
      {(edge) => (
        <>
          <Arrow
            edge={edge}
            picked={props.picked === edge.number}
            onPick={() => props.onPick(edge.number)}
          />
          <Ghost edge={edge} target={props.flow.nodes[edge.number] as FlowNode} />
        </>
      )}
    </For>
  );
}

/** The flow diagram of the chosen path (mock 96): the layers are lanes, the symbols boxes, the
 * steps arrows that name how they are used; a presumed step is dashed and shows the other symbols
 * it may reach. A press on an arrow or a box selects the step and shows it in the panel below. */
export function FlowDiagram(props: { route: RouteOut; answer: PathAnswer }) {
  const { picked, setPicked, calls } = usePickedStep(
    () => props.route,
    () => props.answer,
  );
  const flow = createMemo(() => layoutFlow(props.route));
  return (
    <>
      <div class={styles.flow}>
        <svg
          width={FLOW_FULL}
          style={{ [FLOW_MIN.property]: flow().width + FLOW_MIN.unit }}
          height={flow().height}
          role="img"
          aria-label={t(I18N_KEYS.CALLPATH_FLOW_ARIA)}
        >
          <Lanes flow={flow()} />
          <Steps flow={flow()} picked={picked()} onPick={setPicked} />
          <For each={flow().nodes}>
            {(node) => <Box node={node} onPick={() => setPicked(node.arrival ?? 1)} />}
          </For>
        </svg>
      </div>
      <CallPanel
        call={calls().find((call) => call.number === picked()) ?? null}
        total={calls().length}
        hint={t(I18N_KEYS.CALLPATH_FLOW_HINT)}
      />
    </>
  );
}
