import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { clipEnd, clipStart } from "../../shared/text/clip";
import { cx } from "../../shared/ui/cx";
import { SvgCanvas } from "../../shared/ui/SvgCanvas";
import { SequenceLink } from "./SequenceLink";
import {
  CALL_MARK,
  CUT_MARK,
  CALL_SEPARATOR,
  HEAD_CHARS,
  FRAME_LABEL,
  GEOMETRY as G,
  KEYS_PRESS,
  POINT_SEPARATOR,
  ROLE_BUTTON,
  TAB_STOP,
  TWICE,
  LOOP,
  VIEW_BOX_SEPARATOR,
} from "./consts";
import type { PlacedFrame } from "./frameLayout";
import { type Placed, type PlacedCall, type PlacedReturn, shortName } from "./layout";
import styles from "./Sequence.module.css";

/** What the picture needs: the places, the selected call and what a press does. */
export interface SequenceState {
  placed: Placed;
  picked: number | null;
  onPick: (number: number | null) => void;
}

/** The corners of an arrow head whose tip is at `(x, y)`; it points right unless `left`. */
function head(x: number, y: number, left: boolean): string {
  const base = left ? x + G.headLength : x - G.headLength;
  return [
    [x, y],
    [base, y - G.headHalf],
    [base, y + G.headHalf],
  ]
    .map((point) => point.join(POINT_SEPARATOR))
    .join(VIEW_BOX_SEPARATOR);
}

function Heads(props: { placed: Placed }) {
  return (
    <For each={props.placed.participants}>
      {(one, at) => {
        const x = () => (props.placed.centres[at()] ?? 0) - G.headWidth / TWICE;
        return (
          <g>
            <title>{one.module + CALL_SEPARATOR + one.name}</title>
            <rect
              class={styles.head}
              x={x()}
              y={G.margin}
              width={G.headWidth}
              height={G.headHeight}
              rx={G.nest}
            />
            <text class={styles.module} x={x() + G.headWidth / TWICE} y={G.margin + G.nest * TWICE}>
              {clipStart(one.module, HEAD_CHARS.module, CUT_MARK)}
            </text>
            <text
              class={styles.name}
              x={x() + G.headWidth / TWICE}
              y={G.margin + G.headHeight - G.nest * TWICE}
            >
              {clipEnd(one.name, HEAD_CHARS.name, CUT_MARK)}
            </text>
            <line
              class={styles.life}
              x1={x() + G.headWidth / TWICE}
              x2={x() + G.headWidth / TWICE}
              y1={G.margin + G.headHeight}
              y2={props.placed.height - G.tail / TWICE}
            />
          </g>
        );
      }}
    </For>
  );
}

/** The arrow of one call: a line (a loop for a call inside one class), its head and its badge. */
function Line(props: { one: PlacedCall }) {
  const one = () => props.one;
  const left = () => one().toX < one().fromX;
  const toX = () => (left() ? one().toX + G.barWidth / TWICE : one().toX - G.barWidth / TWICE);
  return (
    <Show
      when={!one().self}
      fallback={
        <path
          class={styles.line}
          d={[
            `${LOOP.start}${one().fromX + G.barWidth / TWICE} ${one().y}`,
            `${LOOP.across}${G.loopWidth}`,
            `${LOOP.down}${G.loopHeight}`,
            `${LOOP.across}${-G.loopWidth}`,
          ].join(VIEW_BOX_SEPARATOR)}
        />
      }
    >
      <line class={styles.line} x1={one().fromX} x2={toX()} y1={one().y} y2={one().y} />
      <polygon class={styles.tip} points={head(toX(), one().y, left())} />
    </Show>
  );
}

/** The width of the tab of a frame: as wide as its word, so that the word is not cut. */
export function tabWidth(kind: PlacedFrame["kind"]): number {
  return Math.max(G.frameTab, t(FRAME_LABEL[kind]).length * G.frameChar + G.nest * TWICE);
}

/** The frame of a loop or of one way of a branch, with its name in the corner. */
function Frame(props: { one: PlacedFrame }) {
  const one = () => props.one;
  return (
    <g class={styles.frame}>
      <rect x={one().x} y={one().y} width={one().width} height={one().height} rx={G.nest / TWICE} />
      <rect
        class={styles.frameTab}
        x={one().x}
        y={one().y}
        width={tabWidth(one().kind)}
        height={G.labelHeight}
        rx={G.nest / TWICE}
      />
      <text x={one().x + G.nest} y={one().y + G.labelHeight / TWICE}>
        {t(FRAME_LABEL[one().kind])}
      </text>
    </g>
  );
}

/** The way back of a call: a dashed arrow from the callee to the caller. */
function Back(props: { one: PlacedReturn }) {
  const one = () => props.one;
  const left = () => one().toX < one().fromX;
  const from = () => (left() ? one().fromX - G.barWidth / TWICE : one().fromX + G.barWidth / TWICE);
  const to = () => (left() ? one().toX + G.barWidth / TWICE : one().toX - G.barWidth / TWICE);
  return (
    <g class={styles.back}>
      <line class={styles.line} x1={from()} x2={to()} y1={one().y} y2={one().y} />
      <polygon class={styles.tip} points={head(to(), one().y, left())} />
    </g>
  );
}

function Label(props: { one: PlacedCall }) {
  const one = () => props.one;
  const x = () =>
    one().self ? one().fromX + G.loopWidth : (one().fromX + one().toX - G.labelWidth) / TWICE;
  return (
    <foreignObject
      x={x()}
      y={one().y - G.labelHeight - G.nest}
      width={G.labelWidth}
      height={G.labelHeight}
    >
      <div class={cx(styles.label, one().self && styles.selfLabel)}>
        <SequenceLink place={one().call.callee}>
          {shortName(one().call.callee.qualified_name) + CALL_MARK}
        </SequenceLink>
      </div>
    </foreignObject>
  );
}

function Call(props: { one: PlacedCall; state: SequenceState }) {
  const one = () => props.one;
  const number = () => one().call.number;
  const on = () => props.state.picked === number();
  const press = () => props.state.onPick(on() ? null : number());
  const x = () => Math.min(one().fromX, one().toX) + (one().self ? G.nest : G.barWidth);
  return (
    <g class={cx(styles.call, one().presumed && styles.presumed, on() && styles.on)}>
      <Line one={one()} />
      <Label one={one()} />
      <g
        class={styles.badge}
        role={ROLE_BUTTON}
        tabindex={TAB_STOP}
        aria-label={t(I18N_KEYS.SEQUENCE_CALL_LABEL, {
          number: number(),
          name: one().call.callee.qualified_name,
        })}
        onClick={press}
        onKeyDown={(event) => {
          if ((KEYS_PRESS as readonly string[]).includes(event.key)) {
            event.preventDefault();
            press();
          }
        }}
      >
        <circle cx={x()} cy={one().y} r={G.badge} />
        <text x={x()} y={one().y}>
          {number()}
        </text>
      </g>
    </g>
  );
}

/** The sequence diagram: columns with lifelines, bars, and the numbered arrows in order. */
export function SequenceSvg(props: { state: SequenceState }) {
  const placed = () => props.state.placed;
  return (
    <SvgCanvas
      class={styles.svg}
      width={placed().width}
      height={placed().height}
      label={t(I18N_KEYS.SEQUENCE_SVG_LABEL)}
    >
      <Heads placed={placed()} />
      <For each={placed().frames}>{(one) => <Frame one={one} />}</For>
      <For each={placed().bars}>
        {(bar) => (
          <rect
            class={styles.activation}
            x={bar.x - G.barWidth / TWICE}
            y={bar.top}
            width={G.barWidth}
            height={bar.bottom - bar.top}
          />
        )}
      </For>
      <For each={placed().returns}>{(one) => <Back one={one} />}</For>
      <For each={placed().calls}>{(one) => <Call one={one} state={props.state} />}</For>
    </SvgCanvas>
  );
}
