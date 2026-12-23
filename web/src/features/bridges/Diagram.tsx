import { createMemo, createSignal, For, Show } from "solid-js";
import { codeText, currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ago } from "../projects/format";
import {
  ANCHOR_MIDDLE,
  ARROW_MARKER,
  ARROW_MARKER_ID,
  ARROW_MARKER_REF,
  ARROW_ROLE,
  ARROW_STROKE,
  CHOSEN_STROKE,
  CHIP_HEIGHT,
  GROUP_ROLE,
  HALF,
  LABEL_DY,
  NODE_HEIGHT,
  NODE_TEXT,
  NODE_WIDTH,
  SELECT_KEYS,
  TAB_STOP,
} from "./consts";
import {
  arrowsOf,
  centres,
  chipWidth,
  pairKey,
  route,
  opacityOf,
  viewBoxOf,
  type Arrow,
  type Point,
} from "./diagramGeometry";
import { LinksTable } from "./LinksTable";
import type { BridgesOut, RuleOut, SubScan } from "./types";
import styles from "./BridgesScreen.module.css";

/** The text of a count of links of one kind, such as "12 routes". */
const KIND_COUNT: Record<string, MessageKey> = {
  command: I18N_KEYS.BRIDGES_FLOW_COMMAND,
  key: I18N_KEYS.BRIDGES_FLOW_KEY,
  name: I18N_KEYS.BRIDGES_FLOW_NAME,
  route: I18N_KEYS.BRIDGES_FLOW_ROUTE,
};

/** The label of an arrow: its links by kind, the most numerous kind first. */
export function labelOf(arrow: Arrow): string {
  return [...arrow.kinds]
    .sort((left, right) => right.count - left.count)
    .map((part) => t(KIND_COUNT[part.kind] ?? I18N_KEYS.BRIDGES_FLOW_NAME, { count: part.count }))
    .join(t(I18N_KEYS.BRIDGES_FLOW_JOIN));
}

/** The number of links the rule `name` makes from one sub project into another. */
function flowCount(data: BridgesOut, name: string, arrow: Arrow): number {
  return (data.flows ?? [])
    .filter((flow) => flow.rule === name && pairKey(flow) === pairKey(arrow))
    .reduce((sum, flow) => sum + flow.count, 0);
}

/** The rules cut to the links of one arrow: their samples between the two sub projects, and the
 * number of links the arrow has for them. */
export function rulesOfArrow(data: BridgesOut, arrow: Arrow): RuleOut[] {
  return data.rules.flatMap((rule) => {
    const count = flowCount(data, rule.name, arrow);
    const sample = rule.sample.filter(
      (link) => link.from.project_id === arrow.consumer && link.to.project_id === arrow.provider,
    );
    return count > 0 ? [{ ...rule, links: count, sample }] : [];
  });
}

/** The box of one sub project: its name and when it was scanned. */
function Node(props: { sub: SubScan; at: Point }) {
  const when = () =>
    props.sub.scanned_at == null
      ? t(I18N_KEYS.BRIDGES_DIAGRAM_NOT_SCANNED)
      : t(I18N_KEYS.BRIDGES_DIAGRAM_SCAN, {
          when: ago(props.sub.scanned_at, Date.now(), currentLanguage()),
        });
  const left = () => props.at.x - NODE_WIDTH / HALF;
  const top = () => props.at.y - NODE_HEIGHT / HALF;
  return (
    <>
      <rect
        class={styles.node}
        x={left()}
        y={top()}
        width={NODE_WIDTH}
        height={NODE_HEIGHT}
        rx={NODE_TEXT.radius}
      />
      <text class={styles.nodeName} x={left() + NODE_TEXT.x} y={top() + NODE_TEXT.nameY}>
        {props.sub.name}
      </text>
      <text class={styles.nodeInfo} x={left() + NODE_TEXT.x} y={top() + NODE_TEXT.infoY}>
        {when()}
      </text>
    </>
  );
}

/** The chip with the label of an arrow, in the middle of it. */
function Chip(props: { label: string; at: Point }) {
  return (
    <g class={styles.chip}>
      <rect
        x={props.at.x - chipWidth(props.label) / HALF}
        y={props.at.y - CHIP_HEIGHT / HALF}
        width={chipWidth(props.label)}
        height={CHIP_HEIGHT}
        rx={CHIP_HEIGHT / HALF}
      />
      <text x={props.at.x} y={props.at.y} dy={LABEL_DY} text-anchor={ANCHOR_MIDDLE}>
        {props.label}
      </text>
    </g>
  );
}

/** Where the boxes lie and what they are called, for the arrows. */
interface Layout {
  at: (project: number) => Point | undefined;
  name: (project: number) => string;
  max: number;
}

/** The handler of a key press that selects with Enter or the space bar. */
function selectOnKey(select: () => void): (event: KeyboardEvent) => void {
  return (event) => {
    if (SELECT_KEYS.includes(event.key)) {
      event.preventDefault();
      select();
    }
  };
}

/** The names and the number of links of an arrow, for its text. */
function pairOf(layout: Layout, arrow: Arrow) {
  return {
    consumer: layout.name(arrow.consumer),
    provider: layout.name(arrow.provider),
    count: arrow.count,
  };
}

/** The handler of a click on an arrow: it selects, and the drawing below does not take it for a
 * click on the empty area, which lets go of the choice. */
function selectOnClick(select: () => void): (event: MouseEvent) => void {
  return (event) => {
    event.stopPropagation();
    select();
  };
}

/** One arrow with its label; a click or Enter selects it. */
function ArrowShape(props: {
  arrow: Arrow;
  layout: Layout;
  selected: boolean;
  onSelect: () => void;
}) {
  const shape = createMemo(() => {
    const from = props.layout.at(props.arrow.consumer);
    const to = props.layout.at(props.arrow.provider);
    return from && to ? route(from, to) : null;
  });
  return (
    <Show when={shape()}>
      {(found) => (
        <g
          class={props.selected ? styles.arrowOn : styles.arrow}
          role={ARROW_ROLE}
          tabindex={TAB_STOP}
          aria-pressed={props.selected}
          aria-label={t(I18N_KEYS.BRIDGES_DIAGRAM_PAIR, pairOf(props.layout, props.arrow))}
          onClick={selectOnClick(props.onSelect)}
          onKeyDown={selectOnKey(props.onSelect)}
        >
          <path
            d={found().d}
            fill="none"
            style={{ "--arrow-opacity": opacityOf(props.arrow.count, props.layout.max) }}
            stroke-width={props.selected ? CHOSEN_STROKE : ARROW_STROKE}
            marker-end={ARROW_MARKER_REF}
          />
          <Chip label={labelOf(props.arrow)} at={found().middle} />
        </g>
      )}
    </Show>
  );
}

/** The marker that makes the head of every arrow. */
function Head() {
  return (
    <defs>
      <marker
        id={ARROW_MARKER_ID}
        viewBox={ARROW_MARKER.viewBox}
        refX={ARROW_MARKER.refX}
        refY={ARROW_MARKER.refY}
        markerWidth={ARROW_MARKER.size}
        markerHeight={ARROW_MARKER.size}
        orient={ARROW_MARKER.orient}
      >
        <path d={ARROW_MARKER.shape} class={styles.head} />
      </marker>
    </defs>
  );
}

/** The table of the links of the chosen arrow, under a line that names the two sub projects. */
function Chosen(props: { data: BridgesOut; arrow: Arrow; layout: Layout; running: boolean }) {
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.BRIDGES_DIAGRAM_PAIR, pairOf(props.layout, props.arrow))}
      </p>
      <LinksTable rules={rulesOfArrow(props.data, props.arrow)} running={props.running} />
    </>
  );
}

/** The drawing: the arrows below the boxes, so that no box is covered. */
function Picture(props: {
  subs: SubScan[];
  arrows: Arrow[];
  layout: Layout;
  selected: Arrow | undefined;
  onSelect: (arrow: Arrow) => void;
  onClear: () => void;
}) {
  const places = createMemo(() => centres(props.subs.length));
  return (
    <svg
      class={styles.diagram}
      viewBox={viewBoxOf(props.subs.length)}
      role={GROUP_ROLE}
      aria-label={t(I18N_KEYS.BRIDGES_TAB_DIAGRAM)}
      onClick={props.onClear}
    >
      <Head />
      <For each={props.arrows}>
        {(arrow) => (
          <ArrowShape
            arrow={arrow}
            layout={props.layout}
            selected={props.selected !== undefined && pairKey(props.selected) === pairKey(arrow)}
            onSelect={() => props.onSelect(arrow)}
          />
        )}
      </For>
      <For each={props.subs}>
        {(sub, index) => <Node sub={sub} at={places()[index()] ?? { x: 0, y: 0 }} />}
      </For>
    </svg>
  );
}

/** What stands where the table of an arrow would be when no arrow is chosen: that no rule links two
 * sub projects, why the rules could not be linked, or that an arrow can be chosen. */
function NoArrows(props: { data: BridgesOut; any: boolean }) {
  const text = () => {
    if (props.data.invalid !== undefined) {
      return `${codeText(props.data.invalid)} ${t(I18N_KEYS.BRIDGES_INVALID)}`;
    }
    return t(props.any ? I18N_KEYS.BRIDGES_DIAGRAM_PICK : I18N_KEYS.BRIDGES_DIAGRAM_NONE);
  };
  return <p class={styles.note}>{text()}</p>;
}

/** The arrow that is chosen. The one with the most links is chosen at first; a click on the chosen
 * arrow, or on the empty drawing, chooses none (`null`), a click on another arrow chooses that. */
function useChoice(arrows: () => Arrow[]) {
  const [picked, setPicked] = createSignal<string | null | undefined>(undefined);
  const selected = (): Arrow | undefined =>
    picked() === null
      ? undefined
      : (arrows().find((arrow) => pairKey(arrow) === picked()) ?? arrows()[arrows().length - 1]);
  const toggle = (arrow: Arrow) => {
    const chosen = selected();
    setPicked(chosen !== undefined && pairKey(chosen) === pairKey(arrow) ? null : pairKey(arrow));
  };
  return { selected, toggle, clear: () => setPicked(null) };
}

/** The diagram of a main project (mock 109 B): the sub projects as boxes, the links between them as
 * arrows from the consumer to the provider. A click on an arrow fills the table below, a second
 * click on it lets go. */
export function Diagram(props: { data: BridgesOut; running: boolean }) {
  const subs = () => props.data.subs ?? [];
  const arrows = createMemo(() => arrowsOf(props.data.flows ?? []));
  const places = createMemo(() => centres(subs().length));
  const layout = (): Layout => ({
    at: (project) => places()[subs().findIndex((sub) => sub.project === project)],
    name: (project) => subs().find((sub) => sub.project === project)?.name ?? "",
    max: Math.max(0, ...arrows().map((arrow) => arrow.count)),
  });
  const choice = useChoice(arrows);
  return (
    <>
      <div class={styles.card}>
        <Picture
          subs={subs()}
          arrows={arrows()}
          layout={layout()}
          selected={choice.selected()}
          onSelect={choice.toggle}
          onClear={choice.clear}
        />
        <p class={styles.legend}>{t(I18N_KEYS.BRIDGES_DIAGRAM_LEGEND)}</p>
      </div>
      <Show
        when={choice.selected()}
        fallback={<NoArrows data={props.data} any={arrows().length > 0} />}
      >
        {(arrow) => (
          <Chosen data={props.data} arrow={arrow()} layout={layout()} running={props.running} />
        )}
      </Show>
    </>
  );
}
