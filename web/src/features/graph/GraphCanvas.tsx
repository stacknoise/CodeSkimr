import { byWeight } from "./weight";
import live from "../../shared/live/live.module.css";
import type { Mark } from "../../shared/live/changes";
import { graphMarks } from "./graph";
import { boxKey, linkKey } from "./liveGraph";
import { createMemo, For, Show } from "solid-js";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { onEnter } from "../../shared/keys/keydown";
import { cx } from "../../shared/ui/cx";
import { SHIELD } from "../annotations/consts";
import { CriticalLabel } from "../annotations/Marks";
import { BareButton } from "../../shared/ui/Button";
import {
  ARROW,
  BOX_COLOR_PROPERTY,
  EDGE,
  MARKER_FILL,
  MARKER_IDS,
  NO_FILL,
  PROBABLE_KIND,
  PROBABLE_SIGN,
  PROBABLE_QUIET,
  PROBABLE_STYLE,
  PX,
  URL_CLOSE,
  URL_OPEN,
  NO_INSET,
} from "./consts";
import {
  arrowInset,
  bandPlace,
  drawnBands,
  edgeKind,
  lookKind,
  edgeLabelAt,
  edgePath,
  rankColor,
  isDimmed,
  labelOffsets,
  pairShift,
  probableOpacity,
  probableTouches,
  relatedTo,
  shown,
  edgeOpacity,
  styleOf,
} from "./geometry";
import type { GraphData, LayerBox, LayerLink, ProbableLink, Size, View } from "./types";
import { useNavigation } from "./useNavigation";
import { useSizeReport } from "./useSizeReport";
import { transformOf } from "./viewport";
import styles from "./GraphCanvas.module.css";

function ArrowHeads() {
  return (
    <defs>
      <For each={MARKER_IDS}>
        {(id) => (
          <marker
            id={id}
            viewBox={ARROW.viewBox}
            refX={ARROW.refX}
            refY={ARROW.refY}
            markerWidth={ARROW.size}
            markerHeight={ARROW.size}
            orient={ARROW.orient}
          >
            <path d={ARROW.shape} fill={MARKER_FILL[id]} />
          </marker>
        )}
      </For>
    </defs>
  );
}

/** The boxes at both ends of a link, looked up on demand so that they follow the props. */
function endsOf(props: { data: GraphData; link: { from: string; to: string } }) {
  const find = (name: () => string) => () => props.data.boxes.find((box) => box.name === name());
  return [find(() => props.link.from), find(() => props.link.to)] as const;
}

/** Both boxes of a link as a pair, or nothing while one of them is not found. */
function bothEnds(from: LayerBox | undefined, to: LayerBox | undefined) {
  return from && to ? ([from, to] as const) : undefined;
}

/** The line of one edge between two boxes with the look it is given. */
function EdgeLine(props: {
  from: LayerBox;
  to: LayerBox;
  look: { width: number; color: string; dash: string; marker: string };
  shift: number;
  opacity: number;
  mark?: Mark | undefined;
}) {
  return (
    <path
      class={markClass(props.mark)}
      data-mark={props.mark}
      d={edgePath(props.from, props.to, arrowInset(props.look.width), props.shift)}
      fill={NO_FILL}
      stroke={props.look.color}
      stroke-width={props.look.width}
      stroke-dasharray={props.look.dash}
      marker-end={URL_OPEN + props.look.marker + URL_CLOSE}
      opacity={props.opacity}
    />
  );
}

function Edge(props: {
  link: LayerLink;
  data: GraphData;
  selected: string | null;
  violationsOnly: boolean;
  weak: boolean;
  isHidden: (kind: string) => boolean;
}) {
  const [from, to] = endsOf(props);
  const kind = () => edgeKind(props.link, props.selected);
  const lookOf = () => lookKind(props.link, props.selected, props.violationsOnly);
  const look = () => styleOf(lookOf());
  const opacity = () => edgeOpacity(props.link, props.selected, props.violationsOnly, props.weak);
  const shift = () => pairShift(props.link, props.data.links);
  const ends = () => {
    return shown(props.link, props.violationsOnly) && !props.isHidden(kind())
      ? bothEnds(from(), to())
      : undefined;
  };
  return (
    <Show when={ends()}>
      {(pair) => (
        <EdgeLine
          from={pair()[0]}
          to={pair()[1]}
          look={look()}
          shift={shift()}
          opacity={opacity()}
          mark={graphMarks.of(linkKey(props.link))}
        />
      )}
    </Show>
  );
}

/** A dependency that only probable references show (mock 68 A): dashed and in the warning colour, with the number
 * of places. It is no dependency of the rules; it steps back with the other edges while a box is selected. */
function ProbableEdge(props: {
  link: ProbableLink;
  data: GraphData;
  selected: string | null;
  weak: boolean;
  /** How far the number moves along the curve, see `labelOffsets`. */
  along: number;
}) {
  const [from, to] = endsOf(props);
  const opacity = () => probableOpacity(props.link, props.selected, props.weak);
  const shift = () => pairShift(props.link, props.data.probable ?? []);
  const quiet = () => !probableTouches(props.link, props.selected);
  const look = () => (quiet() ? { ...PROBABLE_STYLE, ...PROBABLE_QUIET } : PROBABLE_STYLE);
  const ends = () => bothEnds(from(), to());
  return (
    <Show when={ends()}>
      {(pair) => (
        <>
          <EdgeLine
            from={pair()[0]}
            to={pair()[1]}
            look={look()}
            shift={shift()}
            opacity={opacity()}
          />
          <text
            class={cx(styles.probableLabel, quiet() && styles.quiet)}
            opacity={opacity()}
            {...edgeLabelAt(pair()[0], pair()[1], shift(), props.along)}
          >
            {PROBABLE_SIGN + props.link.places}
          </text>
        </>
      )}
    </Show>
  );
}

/** The bands behind the boxes, one per rank. */
function Bands(props: { data: GraphData }) {
  return (
    <For each={drawnBands(props.data.bands)}>
      {(band) => {
        const place = () => bandPlace(band);
        return (
          <div
            class={cx(styles.band, band.lane && styles.lane)}
            style={{
              top: place().y + PX,
              height: place().height + PX,
              left: (band.x ?? NO_INSET) + PX,
              width: (band.width ?? props.data.width) + PX,
              [BOX_COLOR_PROPERTY]: rankColor(band.rank),
            }}
          >
            <span class={styles.bandName}>{band.name}</span>
          </div>
        );
      }}
    </For>
  );
}

/** How far each number of a probable edge moves along its curve, so that numbers of different pairs that would lie on
 * each other are apart. */
function probableOffsets(data: GraphData): number[] {
  const places = (data.probable ?? []).map((link) => {
    const [from, to] = [link.from, link.to].map((name) =>
      data.boxes.find((box) => box.name === name),
    );
    return from && to
      ? edgeLabelAt(from, to, pairShift(link, data.probable ?? []))
      : { x: Number.NaN, y: Number.NaN };
  });
  return labelOffsets(places);
}

/** The edges between the boxes, drawn as curves. */
function Edges(props: {
  data: GraphData;
  selected: string | null;
  violationsOnly: boolean;
  weak: boolean;
  isHidden: (kind: string) => boolean;
}) {
  const offsets = createMemo(() => probableOffsets(props.data));
  return (
    <svg class={styles.edges} width={props.data.width} height={props.data.height} aria-hidden>
      <ArrowHeads />
      <For each={byWeight(props.data.links)}>
        {(link) => (
          <Edge
            link={link}
            data={props.data}
            selected={props.selected}
            violationsOnly={props.violationsOnly}
            weak={props.weak}
            isHidden={props.isHidden}
          />
        )}
      </For>
      <Show when={!props.violationsOnly && !props.isHidden(PROBABLE_KIND)}>
        <For each={props.data.probable ?? []}>
          {(link, index) => (
            <ProbableEdge
              along={offsets()[index()] ?? 0}
              link={link}
              data={props.data}
              selected={props.selected}
              weak={props.weak}
            />
          )}
        </For>
      </Show>
    </svg>
  );
}

/** The classes of a box: selected, critical and faded are told apart by the look. */
function boxClass(state: { selected: boolean; critical: boolean; dimmed: boolean }): string {
  return cx(
    styles.box,
    state.selected && styles.selected,
    state.critical && styles.critical,
    state.dimmed && styles.dimmed,
  );
}

/** The class of a mark; a box or a link without one has none. */
const markClass = (mark: Mark | undefined): string | undefined => (mark ? live[mark] : undefined);

/** One box: a button for a layer, a namespace or a type. A critical one carries the label "K". */
function BoxButton(props: {
  box: LayerBox;
  selected: boolean;
  onSelect: (name: string | null) => void;
  onOpen: (name: string) => void;
  critical: boolean;
  dimmed: boolean;
}) {
  const box = () => props.box;
  return (
    <BareButton
      class={cx(boxClass(props), markClass(graphMarks.of(boxKey(box().name))))}
      data-mark={graphMarks.of(boxKey(box().name))}
      style={{
        left: box().x + PX,
        top: box().y + PX,
        width: box().width + PX,
        height: box().height + PX,
        [BOX_COLOR_PROPERTY]: rankColor(box().rank),
      }}
      aria-pressed={props.selected}
      onClick={() => props.onSelect(props.selected ? null : box().name)}
      onDblClick={() => props.onOpen(box().name)}
      onKeyDown={(event) => onEnter(event, () => props.onOpen(box().name))}
    >
      <span class={styles.text} title={moduleLabel(box().name)}>
        <span class={styles.name}>{moduleLabel(box().label)}</span>
        <Show when={box().context}>
          <span class={styles.context}>{box().context}</span>
        </Show>
      </span>
      <Show when={box().types}>{(types) => <span class={styles.types}>{types()}</span>}</Show>
      <Show when={props.critical}>
        <span class={styles.mark}>
          <CriticalLabel shield short size={SHIELD.map} />
        </span>
      </Show>
    </BareButton>
  );
}

/** The boxes, one button for each layer, namespace or type. */
function Boxes(props: {
  data: GraphData;
  selected: string | null;
  onSelect: (name: string | null) => void;
  onOpen: (name: string) => void;
  critical: (box: LayerBox) => boolean;
  violationsOnly: boolean;
  isHidden: (kind: string) => boolean;
}) {
  const related = createMemo(() =>
    relatedTo(props.selected, props.data.links, props.violationsOnly, props.isHidden),
  );
  return (
    <For each={props.data.boxes}>
      {(box) => (
        <BoxButton
          box={box}
          selected={props.selected === box.name}
          onSelect={props.onSelect}
          onOpen={props.onOpen}
          critical={props.critical(box)}
          dimmed={isDimmed(related(), box.name)}
        />
      )}
    </For>
  );
}

/** The stage that is moved and scaled: bands, edges and boxes. */
function Stage(props: {
  data: GraphData;
  selected: string | null;
  onSelect: (name: string | null) => void;
  onOpen: (name: string) => void;
  view: View;
  violationsOnly: boolean;
  weak: boolean;
  isHidden: (kind: string) => boolean;
  critical: (box: LayerBox) => boolean;
}) {
  return (
    <div
      class={styles.stage}
      style={{
        width: props.data.width + PX,
        height: props.data.height + PX,
        transform: transformOf(props.view),
      }}
    >
      <Bands data={props.data} />
      <Edges
        data={props.data}
        selected={props.selected}
        violationsOnly={props.violationsOnly}
        weak={props.weak}
        isHidden={props.isHidden}
      />
      <Boxes
        data={props.data}
        selected={props.selected}
        onSelect={props.onSelect}
        onOpen={props.onOpen}
        critical={props.critical}
        violationsOnly={props.violationsOnly}
        isHidden={props.isHidden}
      />
    </div>
  );
}

/** The drawing of the map: boxes as buttons, edges as curves, moved and scaled by `view`. The
 * wheel zooms around the pointer, and a drag with the space key or the middle button pans. */
export function GraphCanvas(props: {
  data: GraphData;
  selected: string | null;
  onSelect: (name: string | null) => void;
  onOpen: (name: string) => void;
  view: View;
  onView: (view: View) => void;
  onSize: (size: Size) => void;
  violationsOnly: boolean;
  weak: boolean;
  /** Whether the legend hides a line type (ADR 0172). */
  isHidden: (kind: string) => boolean;
  /** Whether a box is drawn as a system-critical symbol (stripe and label "K"). */
  critical: (box: LayerBox) => boolean;
}) {
  let area: HTMLDivElement | undefined;
  const navigation = useNavigation(
    () => area,
    () => props.view,
    props.onView,
  );
  useSizeReport(() => area, props.onSize);
  return (
    <div
      ref={area}
      class={cx(styles.area, navigation.grabbing() && styles.grab)}
      onPointerDown={navigation.start}
      onPointerMove={navigation.move}
      onPointerUp={navigation.stop}
      onPointerCancel={navigation.stop}
    >
      <Stage {...props} />
    </div>
  );
}
