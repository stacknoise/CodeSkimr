import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { BareButton } from "../../shared/ui/Button";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { cx } from "../../shared/ui/cx";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { layoutCircle, strandPath, type Circle, type Leaf } from "./bundle";
import {
  BUNDLE_COLOR,
  BUNDLE_DOT,
  BUNDLE_FADED_OPACITY,
  BUNDLE_VIEWBOX,
  BUNDLE_STRENGTH,
  BUNDLE_STRONGEST,
  BUNDLE_WIDTH,
} from "./consts";
import { filesWanted, graphData, modulesInfo, setGraphView } from "./graph";
import { modulesPanelWidth } from "./layout";
import { buildMatrix, filledCells, summaryOf, type MatrixCell, type MatrixModel } from "./matrix";
import { UnitSwitch, ViewSwitch } from "./ViewSwitch";
import { BUNDLE_NAME_MAX, CUT_NAME, VIEW } from "./consts";
import { splitName } from "./matrixNames";
import styles from "./Bundled.module.css";

/** The colour of the strand of one dependency, by what the chosen module has to do with it. */
function colorOf(cell: MatrixCell, chosen: string | null): string {
  if (cell.violation) return BUNDLE_COLOR.violation;
  if (cell.from === chosen) return BUNDLE_COLOR.out;
  return cell.to === chosen ? BUNDLE_COLOR.in : BUNDLE_COLOR.quiet;
}

/** Whether a strand stands out: always a violation, else one that touches the chosen module. */
function standsOut(cell: MatrixCell, chosen: string | null): boolean {
  return cell.violation || chosen === null || cell.from === chosen || cell.to === chosen;
}

/** One strand. */
function Strand(props: {
  cell: MatrixCell;
  circle: Circle;
  strength: number;
  chosen: string | null;
}) {
  const path = () => strandPath(props.cell, props.circle, props.strength);
  const lit = () => standsOut(props.cell, props.chosen);
  return (
    <Show when={path()}>
      {(d) => (
        <path
          d={d()}
          fill="none"
          stroke={colorOf(props.cell, props.chosen)}
          stroke-width={BUNDLE_WIDTH.base + props.cell.step * BUNDLE_WIDTH.perStep}
          opacity={lit() ? 1 : BUNDLE_FADED_OPACITY}
        />
      )}
    </Show>
  );
}

/** What the circle shows of a name: a file only by its own name, a long one cut; the full name is the tooltip. */
function circleName(name: string, file: boolean): string {
  const text = file ? splitName(name, true).short : moduleLabel(name);
  return text.length > BUNDLE_NAME_MAX ? text.slice(0, BUNDLE_NAME_MAX - 1) + CUT_NAME : text;
}

/** One module on the circle: its dot and its name; a click chooses it, a second click lets go. */
function Mark(props: {
  leaf: Leaf;
  chosen: string | null;
  onChoose: (name: string | null) => void;
  onHover: (name: string | null) => void;
}) {
  const leaf = () => props.leaf;
  return (
    <g
      onClick={() => props.onChoose(props.chosen === leaf().name ? null : leaf().name)}
      onMouseEnter={() => props.onHover(leaf().name)}
      onMouseLeave={() => props.onHover(null)}
    >
      <circle
        cx={leaf().dot.x}
        cy={leaf().dot.y}
        r={BUNDLE_DOT}
        class={cx(styles.dot, props.chosen === leaf().name && styles.chosen)}
      />
      <text
        x={leaf().label.x}
        y={leaf().label.y}
        text-anchor={leaf().anchor}
        class={cx(styles.name, props.chosen === leaf().name && styles.chosenName)}
      >
        <title>{moduleLabel(leaf().name)}</title>
        {circleName(leaf().name, filesWanted())}
      </text>
    </g>
  );
}

/** The picture: the arcs of the layers, the strands, the dots and the names of the modules. */
function Picture(props: {
  circle: Circle;
  cells: MatrixCell[];
  strength: number;
  chosen: string | null;
  hover: string | null;
  onChoose: (name: string | null) => void;
  onHover: (name: string | null) => void;
}) {
  return (
    <svg
      class={styles.picture}
      viewBox={BUNDLE_VIEWBOX}
      aria-label={t(I18N_KEYS.GRAPH_BUNDLED_ARIA)}
    >
      <For each={props.circle.arcs}>{(arc) => <path d={arc.path} class={styles.arc} />}</For>
      <For each={props.cells}>
        {(cell) => (
          <Strand
            cell={cell}
            circle={props.circle}
            strength={props.strength}
            chosen={props.hover ?? props.chosen}
          />
        )}
      </For>
      <For each={props.circle.leaves}>
        {(leaf) => (
          <Mark
            leaf={leaf}
            chosen={props.chosen}
            onChoose={props.onChoose}
            onHover={props.onHover}
          />
        )}
      </For>
    </svg>
  );
}

/** The relations of a module, strongest first, as buttons that choose the module on the other side. */
function Relations(props: {
  cells: MatrixCell[];
  chosen: string;
  onChoose: (name: string) => void;
}) {
  const mine = () =>
    props.cells
      .filter((cell) => cell.from === props.chosen || cell.to === props.chosen)
      .sort((left, right) => right.count - left.count)
      .slice(0, BUNDLE_STRONGEST);
  return (
    <section class={styles.relations}>
      <h3>{t(I18N_KEYS.GRAPH_BUNDLED_STRONGEST)}</h3>
      <For each={mine()}>
        {(cell) => {
          const out = cell.from === props.chosen;
          const other = out ? cell.to : cell.from;
          return (
            <BareButton class={styles.row} onClick={() => props.onChoose(other)}>
              <span>
                {t(
                  out ? I18N_KEYS.GRAPH_BUNDLED_RELATION_OUT : I18N_KEYS.GRAPH_BUNDLED_RELATION_IN,
                  { module: other },
                )}
              </span>
              <span>{cell.count}</span>
            </BareButton>
          );
        }}
      </For>
    </section>
  );
}

/** The facts of the chosen module: whom it uses, who uses it, violations and a cycle. */
function Details(props: { cells: MatrixCell[]; chosen: string; onChoose: (name: string) => void }) {
  const uses = () => props.cells.filter((cell) => cell.from === props.chosen);
  const usedBy = () => props.cells.filter((cell) => cell.to === props.chosen);
  const names = (cells: MatrixCell[], pick: (cell: MatrixCell) => string) =>
    cells.length === 0 ? t(I18N_KEYS.GRAPH_BUNDLED_NONE) : cells.map(pick).join(", ");
  const violations = () => [...uses(), ...usedBy()].filter((cell) => cell.violation).length;
  const cyclic = () => modulesInfo()?.modules.find((row) => row.name === props.chosen)?.in_cycle;
  return (
    <>
      <SidePanelHead kind={t(I18N_KEYS.GRAPH_BUNDLED_SIDE_KIND)} title={props.chosen} code />
      <Facts
        items={[
          { label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_USES), value: names(uses(), (cell) => cell.to) },
          {
            label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_USED_BY),
            value: names(usedBy(), (cell) => cell.from),
          },
          { label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_VIOLATIONS), value: violations() },
          {
            label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_CYCLE),
            value: cyclic() ? (
              <Pill tone={TONE.warn}>{t(I18N_KEYS.GRAPH_BUNDLED_YES)}</Pill>
            ) : (
              t(I18N_KEYS.GRAPH_BUNDLED_NONE)
            ),
          },
        ]}
      />
      <Relations {...props} />
    </>
  );
}

/** The list of all modules: the way to choose one without the mouse. */
function ModuleList(props: {
  model: MatrixModel;
  chosen: string | null;
  onChoose: (name: string | null) => void;
}) {
  return (
    <section class={styles.relations}>
      <h3>{t(I18N_KEYS.GRAPH_BUNDLED_LIST_TITLE)}</h3>
      <For each={props.model.modules}>
        {(name) => (
          <BareButton
            class={styles.row}
            aria-pressed={props.chosen === name}
            onClick={() => props.onChoose(props.chosen === name ? null : name)}
          >
            {name}
          </BareButton>
        )}
      </For>
    </section>
  );
}

/** The row above the picture: the view, the filter and the strength of the bundles. */
function Bar(props: {
  only: boolean;
  onOnly: (on: boolean) => void;
  strength: number;
  onStrength: (value: number) => void;
}) {
  return (
    <div class={styles.bar}>
      <ViewSwitch view={VIEW.bundled} matrixPossible pictureOk={false} onView={setGraphView} />
      <UnitSwitch />
      <ToggleSwitch class={styles.check} checked={props.only} onChange={props.onOnly}>
        {t(I18N_KEYS.GRAPH_BUNDLED_ONLY_VIOLATIONS)}
      </ToggleSwitch>
      <label class={styles.check}>
        {t(I18N_KEYS.GRAPH_BUNDLED_STRENGTH)}
        <span>{t(I18N_KEYS.GRAPH_BUNDLED_LOOSE)}</span>
        <input
          type="range"
          min={BUNDLE_STRENGTH.min}
          max={BUNDLE_STRENGTH.max}
          step={BUNDLE_STRENGTH.step}
          value={props.strength}
          onInput={(event) => props.onStrength(Number(event.currentTarget.value))}
        />
        <span>{t(I18N_KEYS.GRAPH_BUNDLED_TIGHT)}</span>
      </label>
    </div>
  );
}

/** The colours of the strands, written out, and how to read the picture. */
function Legend() {
  return (
    <div class={styles.legend}>
      <span class={styles.out}>{t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_OUT)}</span>
      <span class={styles.in}>{t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_IN)}</span>
      <span class={styles.violation}>{t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_VIOLATION)}</span>
      <span class={styles.other}>{t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_OTHER)}</span>
      <p>{t(I18N_KEYS.GRAPH_BUNDLED_HOW)}</p>
    </div>
  );
}

/** The panel beside the picture: the chosen module with its relations, and the list of all modules. */
function Side(props: {
  cells: MatrixCell[];
  model: MatrixModel;
  chosen: string | null;
  onChoose: (name: string | null) => void;
}) {
  return (
    <SidePanel pane={modulesPanelWidth} label={t(I18N_KEYS.GRAPH_BUNDLED_SIDE_KIND)}>
      <Show
        when={props.chosen}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.GRAPH_BUNDLED_SIDE_EMPTY)}</p>}
      >
        {(name) => <Details cells={props.cells} chosen={name()} onChoose={props.onChoose} />}
      </Show>
      <ModuleList model={props.model} chosen={props.chosen} onChoose={props.onChoose} />
    </SidePanel>
  );
}

/** The matrix of all modules of the answer, in the order of the circle. */
function allModules(): MatrixModel {
  const links = graphData()?.links ?? [];
  const bands = graphData()?.bands ?? [];
  return buildMatrix(modulesInfo()?.modules ?? [], links, bands, true, currentLanguage());
}

/** The note that says how many modules the picture leaves out (the limit `graph.max_modules`). */
function MoreNote() {
  return (
    <Show when={(modulesInfo()?.modules_more ?? 0) > 0}>
      <p class={styles.more}>
        {t(filesWanted() ? I18N_KEYS.GRAPH_FILES_MORE : I18N_KEYS.GRAPH_MODULES_MORE, {
          count: modulesInfo()?.modules_more ?? 0,
        })}
      </p>
    </Show>
  );
}

/** The line under the bar: how many modules (or files), relations and violations the picture has. */
function Summary(props: { model: MatrixModel }) {
  return (
    <p class={styles.summary}>
      {t(
        filesWanted() ? I18N_KEYS.GRAPH_FILES_BUNDLED_SUMMARY : I18N_KEYS.GRAPH_BUNDLED_SUMMARY,
        summaryOf(props.model, 0),
      )}
    </p>
  );
}

/** The bundled-edges view of the dependencies page (ADR 0193, mock 82). */
export function BundledScreen() {
  const [chosen, setChosen] = createSignal<string | null>(null);
  const [hover, setHover] = createSignal<string | null>(null);
  const [strength, setStrength] = createSignal<number>(BUNDLE_STRENGTH.initial);
  const [onlyViolations, setOnlyViolations] = createSignal(false);
  const model = createMemo(() => allModules());
  const circle = createMemo(() => layoutCircle(model()));
  const cells = createMemo(() => filledCells(model()));
  const shown = () => cells().filter((cell) => cell.violation || !onlyViolations());
  return (
    <>
      <div class={styles.pane}>
        <Bar
          only={onlyViolations()}
          onOnly={setOnlyViolations}
          strength={strength()}
          onStrength={setStrength}
        />
        <Summary model={model()} />
        <div class={styles.scroll}>
          <Picture
            circle={circle()}
            cells={shown()}
            strength={strength()}
            chosen={chosen()}
            hover={hover()}
            onChoose={setChosen}
            onHover={setHover}
          />
        </div>
        <Legend />
        <MoreNote />
      </div>
      <Side cells={cells()} model={model()} chosen={chosen()} onChoose={setChosen} />
    </>
  );
}
