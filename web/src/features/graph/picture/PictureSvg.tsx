import { byWeight } from "../weight";
import { moduleLabel } from "../../../shared/i18n/moduleName";
import { createMemo, For, Show, type JSX } from "solid-js";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { cx } from "../../../shared/ui/cx";
import { SvgCanvas } from "../../../shared/ui/SvgCanvas";
import {
  ARROW,
  CUT_MARK,
  GEOMETRY as G,
  KEYS_PRESS,
  LIST_SEPARATOR,
  NAME_LIMIT,
  NAME_SEPARATORS,
  ROLE_BUTTON,
  ROLE_GROUP,
  TAB_STOP,
  TEXT_AT,
  TWICE,
} from "./consts";
import {
  bentPath,
  curve,
  endsDown,
  headAlong,
  headHorizontal,
  headVertical,
  shortName,
  tipOf,
} from "./draw";
import type { Placed, PlacedArrow, PlacedBand, PlacedCell, PlacedLoose } from "./geometry";
import { chipText } from "./text";
import styles from "./Picture.module.css";

/** What the picture needs from the screen: the places, what is selected, what is hidden. */
export interface PictureState {
  placed: Placed;
  selected: string | null;
  /** Whether the arrows against the layering stand out even with nothing selected ("violations only"). */
  violationsLit: boolean;
  isHidden: (kind: string) => boolean;
  onSelect: (group: string | null) => void;
}

/** The attributes of a part that can be pressed: a role, a stop on the tab key, the keys. */
function pressable(label: string, press: () => void) {
  return {
    role: ROLE_BUTTON,
    tabindex: TAB_STOP,
    "aria-label": label,
    onClick: press,
    onKeyDown: (event: KeyboardEvent) => {
      if ((KEYS_PRESS as readonly string[]).includes(event.key)) {
        event.preventDefault();
        press();
      }
    },
  } as const;
}

/** Selects the group, or takes the selection away if it is the one selected. */
function toggler(state: () => PictureState, group: () => string | null) {
  const on = () => group() !== null && state().selected === group();
  return { on, press: () => group() !== null && state().onSelect(on() ? null : group()) };
}

function Cell(props: { placed: PlacedCell }) {
  const [box, cell] = [() => props.placed, () => props.placed.cell];
  const left = () => box().x + G.cellGap;
  return (
    <g>
      <title>{moduleLabel(cell().name)}</title>
      <rect
        class={styles.cell}
        x={box().x}
        y={box().y}
        width={box().width}
        height={box().height}
        rx={G.cellGap / TWICE}
      />
      <text class={styles.cellName} x={left()} y={box().y + G.chipGap * TWICE}>
        {shortName(moduleLabel(cell().name), NAME_SEPARATORS, NAME_LIMIT, CUT_MARK)}
      </text>
      <text class={styles.cellNote} x={left()} y={box().y + box().height - G.chipGap}>
        {t(I18N_KEYS.LAYERS_PICTURE_FILES, { count: cell().files })}
      </text>
    </g>
  );
}

function Chips(props: { band: PlacedBand; state: PictureState }) {
  return (
    <For each={props.band.chips}>
      {(placed) => {
        const text = () => chipText(placed.chip);
        const pick = toggler(
          () => props.state,
          () => placed.chip.group,
        );
        const look = () => (placed.chip.group === null ? styles.cycle : styles.rule);
        return (
          <g
            class={cx(styles.chip, look(), pick.on() && styles.on)}
            {...(placed.chip.group === null ? {} : pressable(text(), pick.press))}
          >
            <rect
              x={placed.x}
              y={placed.y}
              width={placed.width}
              height={placed.height}
              rx={placed.height / TWICE}
            />
            <text x={placed.x + TEXT_AT.chip} y={placed.y + placed.height / TWICE}>
              {text()}
            </text>
          </g>
        );
      }}
    </For>
  );
}

/** The name of a layer in the head of its band, and what it may use: one text, so that the second
 * part follows the first however long the name is. */
function BandHead(props: { placed: PlacedBand }) {
  const [box, band] = [() => props.placed, () => props.placed.band];
  const y = () => box().y + G.headHeight / TWICE + G.chipGap / TWICE;
  return (
    <text class={styles.bandName} x={box().x + G.bandPad} y={y()}>
      {band().name}
      <Show when={band().mayUse}>
        {(uses) => (
          <tspan class={styles.mayUse} dx={G.bandPad}>
            {uses().length === 0
              ? t(I18N_KEYS.LAYERS_PICTURE_MAY_USE_NONE)
              : t(I18N_KEYS.LAYERS_PICTURE_MAY_USE, { layers: uses().join(LIST_SEPARATOR) })}
          </tspan>
        )}
      </Show>
    </text>
  );
}

function Band(props: { placed: PlacedBand; state: PictureState }) {
  const box = () => props.placed;
  return (
    <g
      role={ROLE_GROUP}
      aria-label={t(I18N_KEYS.LAYERS_PICTURE_BAND_LABEL, { name: box().band.name })}
    >
      <rect
        class={styles.band}
        x={box().x}
        y={box().y}
        width={box().width}
        height={box().height}
        rx={G.chipGap}
      />
      <rect
        class={styles.stripe}
        x={box().x}
        y={box().y}
        width={G.chipGap / TWICE}
        height={box().height}
      />
      <BandHead placed={box()} />
      <For each={box().cells}>{(cell) => <Cell placed={cell} />}</For>
      <Chips band={box()} state={props.state} />
    </g>
  );
}

/** The number on an arrow, in a pill. */
function Pill(props: { x: number; y: number; count: number }) {
  return (
    <>
      <rect
        class={styles.pill}
        x={props.x - G.pillWidth / TWICE}
        y={props.y - G.pillHeight / TWICE}
        width={G.pillWidth}
        height={G.pillHeight}
        rx={G.pillHeight / TWICE}
      />
      <text class={styles.pillText} x={props.x} y={props.y}>
        {props.count}
      </text>
    </>
  );
}

/** Where the line of an arrow ends: at the base of the head, so that the line does not poke through
 * the tip. An upright line ends above or below the tip, a level or slanted one short of it along its way. */
function stemEnd(box: PlacedArrow): { x: number; y: number } {
  const end = { x: box.toX ?? box.x, y: box.toY };
  const length = Math.hypot(end.x - box.x, end.y - box.fromY);
  if (length === 0) {
    return end;
  }
  const back = G.headLength / length;
  return { x: end.x - (end.x - box.x) * back, y: end.y - (end.y - box.fromY) * back };
}

/** The head of an arrow: upright, level or slanted, with its tip where the line ends. */
function headOf(box: PlacedArrow): string {
  const tip = box.path && tipOf(box.path);
  if (box.path && tip) {
    return headVertical(tip.x, tip.y, endsDown(box.path));
  }
  if (box.toX === undefined) {
    return headVertical(box.x, box.toY, box.toY > box.fromY);
  }
  return headAlong({ x: box.x, y: box.fromY }, { x: box.toX, y: box.toY });
}

/** What the line and the number of one arrow share: its place, its data, the press and its kind. */
function arrowParts(props: { placed: PlacedArrow; state: PictureState }) {
  const [box, arrow] = [() => props.placed, () => props.placed.arrow];
  const pick = toggler(
    () => props.state,
    () => arrow().group,
  );
  const kind = () => (arrow().violation ? ARROW.violation : ARROW.allowed);
  /** The look: an arrow against the layering is red only when it is the selected one or when only violations are
   * shown; otherwise it steps back like the allowed ones. */
  const look = () =>
    arrow().violation && (props.state.violationsLit || pick.on()) ? ARROW.violation : ARROW.allowed;
  return { box, arrow, pick, kind, look };
}

/** The line of an arrow: straight, or along the corners of a bent one. */
function Stem(props: { box: PlacedArrow; class: string }) {
  return (
    <Show
      when={props.box.path}
      fallback={
        <line
          class={props.class}
          x1={props.box.x}
          x2={stemEnd(props.box).x}
          y1={props.box.fromY}
          y2={stemEnd(props.box).y}
        />
      }
    >
      <path class={props.class} d={bentPath(props.box.path ?? [])} />
    </Show>
  );
}

function Arrow(props: { placed: PlacedArrow; state: PictureState }) {
  const { box, arrow, pick, kind, look } = arrowParts(props);
  const label = () =>
    t(
      arrow().violation
        ? I18N_KEYS.LAYERS_PICTURE_ARROW_VIOLATION_LABEL
        : I18N_KEYS.LAYERS_PICTURE_ARROW_LABEL,
      { from: arrow().from, to: arrow().to, count: arrow().count },
    );
  return (
    <Show when={!props.state.isHidden(kind())}>
      <g
        class={cx(styles.arrow, styles[look()], pick.on() && styles.on)}
        {...(arrow().group === null ? {} : pressable(label(), pick.press))}
      >
        <title>{label()}</title>
        <Stem box={box()} class={styles.hit ?? ""} />
        <Stem box={box()} class={styles.stroke ?? ""} />
        <polygon points={headOf(box())} />
      </g>
    </Show>
  );
}

/** The number of an arrow. All numbers are drawn after all lines, so that no line covers one; the
 * pill takes the press of its arrow but is no second button for the keyboard. */
function ArrowNumber(props: { placed: PlacedArrow; state: PictureState }) {
  const { box, arrow, pick, kind, look } = arrowParts(props);
  return (
    <Show when={!props.state.isHidden(kind())}>
      <g
        class={cx(styles.arrow, styles[look()], pick.on() && styles.on)}
        aria-hidden="true"
        onClick={pick.press}
      >
        <Pill x={box().pillX ?? box().x} y={box().pillY} count={arrow().count} />
      </g>
    </Show>
  );
}

/** Where the curve of a loose link ends: at the base of the head. */
function stemX(link: PlacedLoose): number {
  return link.toX > link.fromX ? link.toX - G.headLength : link.toX + G.headLength;
}

function Loose(props: { placed: PlacedLoose; state: PictureState }) {
  const link = () => props.placed;
  return (
    <Show when={!props.state.isHidden(ARROW.loose)}>
      <g class={styles.looseLink}>
        <path
          d={curve({ x: link().fromX, y: link().fromY }, { x: stemX(link()), y: link().toY })}
        />
        <polygon points={headHorizontal(link().toX, link().toY, link().toX > link().fromX)} />
      </g>
    </Show>
  );
}

function Column(props: { placed: NonNullable<Placed["column"]> }) {
  const box = () => props.placed;
  return (
    <g role={ROLE_GROUP} aria-label={t(I18N_KEYS.LAYERS_PICTURE_LOOSE_LABEL)}>
      <rect
        class={styles.column}
        x={box().x}
        y={box().y}
        width={box().width}
        height={box().height}
        rx={G.chipGap}
      />
      <text
        class={styles.bandName}
        x={box().x + G.bandPad}
        y={box().y + G.headHeight / TWICE + G.chipGap / TWICE}
      >
        {t(I18N_KEYS.LAYERS_PICTURE_LOOSE_TITLE)}
      </text>
      <For each={box().cells}>{(cell) => <Cell placed={cell} />}</For>
    </g>
  );
}

/** The picture: bands, modules, arrows, and the column of the modules without a layer. */
export function PictureSvg(props: { state: PictureState }): JSX.Element {
  const placed = () => props.state.placed;
  /** The arrows in the order they are drawn: the heaviest last, so it lies on top. */
  const heaviestLast = createMemo(() =>
    byWeight(placed().arrows.map((one) => ({ ...one, count: one.arrow.count }))),
  );
  return (
    <SvgCanvas
      class={styles.svg}
      width={placed().width}
      height={placed().height}
      label={t(I18N_KEYS.LAYERS_PICTURE_SVG_LABEL)}
    >
      <For each={placed().bands}>{(band) => <Band placed={band} state={props.state} />}</For>
      <Show when={placed().column}>{(column) => <Column placed={column()} />}</Show>
      <For each={placed().links}>{(link) => <Loose placed={link} state={props.state} />}</For>
      <For each={heaviestLast()}>{(arrow) => <Arrow placed={arrow} state={props.state} />}</For>
      <For each={heaviestLast()}>
        {(arrow) => <ArrowNumber placed={arrow} state={props.state} />}
      </For>
    </SvgCanvas>
  );
}
