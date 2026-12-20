import { byWeightViolationsLast } from "./weight";
import { createEffect, createMemo, createSignal, For, Show, type JSX } from "solid-js";
import { LegendKey } from "../../shared/legend/LegendKey";
import type { HiddenLines } from "../../shared/legend/hiddenLines";
import { activeProject } from "../../shared/project/active";
import { writeBundledLook, readBundledLook } from "./address";
import { keepView, recall } from "./viewMemory";
import { useNavigation } from "./useNavigation";
import { rotateOf, transformOf } from "./viewport";
import type { View } from "./types";
import { bundledLines } from "./lines";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { bundleViewBox, cutName, layoutCircle, strandPath, type Circle, type Leaf } from "./bundle";
import {
  BUNDLE_COLOR,
  BUNDLED_VIEW_NAME,
  BUNDLE_KIND,
  BUNDLE_LABEL_MAX,
  type BundleKind,
  BUNDLE_DOT,
  BUNDLE_FADED_OPACITY,
  BUNDLE_VIOLATION_FADED_OPACITY,
  BUNDLE_STRENGTH,
  BUNDLE_STRONGEST,
  BUNDLE_WIDTH,
} from "./consts";
import { filesWanted, graphData, modulesInfo, setGraphView } from "./graph";
import { modulesPanelWidth } from "./layout";
import { buildMatrix, filledCells, summaryOf, type MatrixCell, type MatrixModel } from "./matrix";
import { DisplayMenu } from "./DisplayMenu";
import { ConnectedLevelSwitch } from "./LevelSwitch";
import { UnitSwitch, ViewSwitch } from "./ViewSwitch";
import { DISPLAY_ID, SEPARATOR_TRIMMED, VIEW } from "./consts";
import { splitName } from "./matrixNames";
import { ambiguousShorts, PathLine, QualifiedName, shortLabel } from "./QualifiedName";
import styles from "./Bundled.module.css";

/** Whether a strand is a violation that belongs to the chosen module: only then it is shown as one. */
function isChosenViolation(cell: MatrixCell, chosen: string | null): boolean {
  return cell.violation && chosen !== null && (cell.from === chosen || cell.to === chosen);
}

/** The colour of the strand of one dependency, by what the chosen module has to do with it. A violation is
 * coloured only once its module is chosen; with nothing chosen all strands are quiet. */
function colorOf(cell: MatrixCell, chosen: string | null): string {
  if (isChosenViolation(cell, chosen)) return BUNDLE_COLOR.violation;
  if (cell.from === chosen) return BUNDLE_COLOR.out;
  return cell.to === chosen ? BUNDLE_COLOR.in : BUNDLE_COLOR.quiet;
}

/** The type of a strand in the legend: what it has to do with the chosen module. */
function kindOf(cell: MatrixCell, chosen: string | null): BundleKind {
  if (isChosenViolation(cell, chosen)) return BUNDLE_KIND.violation;
  if (cell.from === chosen) return BUNDLE_KIND.out;
  return cell.to === chosen ? BUNDLE_KIND.in : BUNDLE_KIND.other;
}

/** How strongly a strand is drawn. A strand of the chosen module is always full. With "all connections weak" the
 * others step back: a violation only to a middle value, so that it is never lost (also while nothing is chosen
 * or only violations are shown), the rest to the faint value once a module is chosen. */
export function strandOpacity(cell: MatrixCell, chosen: string | null, weak: boolean): number {
  const touches = chosen !== null && (cell.from === chosen || cell.to === chosen);
  if (!weak || touches) return 1;
  if (cell.violation) return BUNDLE_VIOLATION_FADED_OPACITY;
  return chosen === null ? 1 : BUNDLE_FADED_OPACITY;
}

/** One strand. */
function Strand(props: {
  cell: MatrixCell;
  circle: Circle;
  strength: number;
  chosen: string | null;
  weak: boolean;
}) {
  const path = () => strandPath(props.cell, props.circle, props.strength);
  return (
    <Show when={path()}>
      {(d) => (
        <path
          d={d()}
          fill="none"
          stroke={colorOf(props.cell, props.chosen)}
          stroke-width={BUNDLE_WIDTH.base + props.cell.step * BUNDLE_WIDTH.perStep}
          opacity={strandOpacity(props.cell, props.chosen, props.weak)}
        />
      )}
    </Show>
  );
}

/** What the circle shows of a name: only its own, short name (the arcs show the folder), a long one cut;
 * the full name is the tooltip. */
function circleName(name: string, file: boolean): string {
  const text = moduleLabel(splitName(name, file).short);
  return cutName(text, BUNDLE_LABEL_MAX);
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
        transform={rotateOf(leaf().rotation, leaf().label)}
        class={cx(styles.name, props.chosen === leaf().name && styles.chosenName)}
      >
        <title>{moduleLabel(leaf().name)}</title>
        {circleName(leaf().name, filesWanted())}
      </text>
    </g>
  );
}

/** All strands, the heaviest last so that it lies on top. */
function Strands(props: {
  cells: MatrixCell[];
  circle: Circle;
  strength: number;
  chosen: string | null;
  weak: boolean;
}) {
  return (
    <For each={byWeightViolationsLast(props.cells)}>
      {(cell) => (
        <Strand
          cell={cell}
          circle={props.circle}
          strength={props.strength}
          chosen={props.chosen}
          weak={props.weak}
        />
      )}
    </For>
  );
}

/** The picture: the arcs of the layers, the strands, the dots and the names of the modules. */
function Picture(props: {
  circle: Circle;
  cells: MatrixCell[];
  strength: number;
  chosen: string | null;
  hover: string | null;
  weak: boolean;
  onChoose: (name: string | null) => void;
  onHover: (name: string | null) => void;
}) {
  return (
    <svg
      class={styles.picture}
      viewBox={bundleViewBox(props.circle.radius)}
      aria-label={t(I18N_KEYS.GRAPH_BUNDLED_ARIA)}
    >
      <For each={props.circle.arcs}>{(arc) => <path d={arc.path} class={styles.arc} />}</For>
      <Strands
        cells={props.cells}
        circle={props.circle}
        strength={props.strength}
        chosen={props.hover ?? props.chosen}
        weak={props.weak}
      />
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

/** The module at the other end of a relation of the chosen one. */
function otherEnd(cell: MatrixCell, chosen: string): string {
  return cell.from === chosen ? cell.to : cell.from;
}

/** The relations of a module, strongest first, as buttons that choose the module on the other side. */
function Relations(props: {
  cells: MatrixCell[];
  chosen: string;
  onChoose: (name: string) => void;
}) {
  const unclear = () => ambiguousShorts(mine().map((cell) => otherEnd(cell, props.chosen)));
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
                  { module: shortLabel(other) },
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

/** The names at one end of some relations as buttons that choose the module; the comma stands
 * right behind its name, so a line never begins with one; "none" without any. */
function Names(props: {
  cells: MatrixCell[];
  pick: (cell: MatrixCell) => string;
  onChoose: (name: string) => void;
}) {
  const unclear = () => ambiguousShorts(props.cells.map(props.pick));
  const last = () => props.cells.length - 1;
  return (
    <Show when={props.cells.length > 0} fallback={t(I18N_KEYS.GRAPH_BUNDLED_NONE)}>
      <span class={styles.names}>
        <For each={props.cells}>
          {(cell, at) => {
            const name = () => props.pick(cell);
            const path = () => (unclear().has(name()) ? splitName(name()).path : "");
            return (
              <BareButton
                class={styles.usedName}
                title={moduleLabel(name())}
                onClick={() => props.onChoose(name())}
              >
                <span>
                  {shortLabel(name())}
                  {at() < last() ? SEPARATOR_TRIMMED : ""}
                </span>
                <Show when={path() !== ""}>
                  <PathLine path={path()} />
                </Show>
              </BareButton>
            );
          }}
        </For>
      </span>
    </Show>
  );
}

/** The facts of the chosen module: whom it uses, who uses it, violations and a cycle. */
function Details(props: { cells: MatrixCell[]; chosen: string; onChoose: (name: string) => void }) {
  const uses = () => props.cells.filter((cell) => cell.from === props.chosen);
  const usedBy = () => props.cells.filter((cell) => cell.to === props.chosen);
  const violations = () => [...uses(), ...usedBy()].filter((cell) => cell.violation).length;
  const cyclic = () => modulesInfo()?.modules.find((row) => row.name === props.chosen)?.in_cycle;
  return (
    <>
      <SidePanelHead
        kind={t(I18N_KEYS.GRAPH_BUNDLED_SIDE_KIND)}
        title={<QualifiedName name={props.chosen} withPath />}
        code
      />
      <Facts
        items={[
          {
            label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_USES),
            value: <Names cells={uses()} pick={(cell) => cell.to} onChoose={props.onChoose} />,
          },
          {
            label: t(I18N_KEYS.GRAPH_BUNDLED_FACT_USED_BY),
            value: <Names cells={usedBy()} pick={(cell) => cell.from} onChoose={props.onChoose} />,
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
  const language = () => currentLanguage();
  const unclear = () => ambiguousShorts(props.model.modules);
  const sorted = () =>
    [...props.model.modules].sort(
      (left, right) =>
        shortLabel(left).localeCompare(shortLabel(right), language()) ||
        left.localeCompare(right, language()),
    );
  return (
    <section class={styles.relations}>
      <h3>{t(I18N_KEYS.GRAPH_BUNDLED_LIST_TITLE)}</h3>
      <For each={sorted()}>
        {(name) => (
          <BareButton
            class={styles.row}
            aria-pressed={props.chosen === name}
            onClick={() => props.onChoose(props.chosen === name ? null : name)}
          >
            <QualifiedName name={name} withPath={unclear().has(name)} />
          </BareButton>
        )}
      </For>
    </section>
  );
}

/** The slider of the strength of the bundles. */
function StrengthSlider(props: { strength: number; onStrength: (value: number) => void }) {
  return (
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
  );
}

/** The row above the picture: the view, the filter and the strength of the bundles. */
function Bar(props: {
  weak: boolean;
  onWeak: (on: boolean) => void;
  only: boolean;
  onOnly: (on: boolean) => void;
  strength: number;
  onStrength: (value: number) => void;
}) {
  return (
    <div class={styles.bar}>
      <ViewSwitch view={VIEW.bundled} matrixPossible pictureOk={false} onView={setGraphView} />
      <ConnectedLevelSwitch />
      <UnitSwitch />
      <DisplayMenu
        items={[
          {
            id: DISPLAY_ID.weak,
            label: t(I18N_KEYS.GRAPH_TOGGLE_WEAK),
            checked: props.weak,
            onChange: props.onWeak,
          },
          {
            id: DISPLAY_ID.violations,
            label: t(I18N_KEYS.GRAPH_BUNDLED_ONLY_VIOLATIONS),
            checked: props.only,
            onChange: props.onOnly,
          },
        ]}
      />
      <StrengthSlider strength={props.strength} onStrength={props.onStrength} />
    </div>
  );
}

/** One entry of the legend: the sample of the strand and its text switch the strand type (ADR 0172). */
function Key(props: {
  lines: HiddenLines;
  kind: BundleKind;
  look: string | undefined;
  children: string;
}) {
  return (
    <LegendKey
      hidden={props.lines.isHidden(props.kind)}
      onToggle={() => props.lines.toggle(props.kind)}
      sample={<i class={cx(styles.swatch, props.look)} />}
    >
      {props.children}
    </LegendKey>
  );
}

/** The colours of the strands; each entry hides its strands, and below is how to read the picture. */
function Legend(props: { lines: HiddenLines }) {
  return (
    <div class={styles.legend}>
      <Key lines={props.lines} kind={BUNDLE_KIND.out} look={styles.out}>
        {t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_OUT)}
      </Key>
      <Key lines={props.lines} kind={BUNDLE_KIND.in} look={styles.in}>
        {t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_IN)}
      </Key>
      <Key lines={props.lines} kind={BUNDLE_KIND.violation} look={styles.violation}>
        {t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_VIOLATION)}
      </Key>
      <Key lines={props.lines} kind={BUNDLE_KIND.other} look={styles.other}>
        {t(I18N_KEYS.GRAPH_BUNDLED_LEGEND_OTHER)}
      </Key>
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
  return buildMatrix(modulesInfo()?.modules ?? [], links, bands, {
    grouped: true,
    language: currentLanguage(),
  });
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

/** The strands to draw: those of the types the legend shows, and only violations if asked. */
function visibleCells(cells: MatrixCell[], only: boolean, chosen: string | null): MatrixCell[] {
  return cells.filter(
    (cell) => (cell.violation || !only) && !bundledLines.isHidden(kindOf(cell, chosen)),
  );
}

/** The zoomable and pannable drawing of the circle: the wheel zooms, a drag on the background pans. */
function Canvas(props: { view: View; onView: (view: View) => void; children: JSX.Element }) {
  let area: HTMLDivElement | undefined;
  const view = () => props.view;
  const navigation = useNavigation(() => area, view, props.onView);
  return (
    <div
      ref={area}
      class={cx(styles.scroll, navigation.grabbing() && styles.grab)}
      onPointerDown={navigation.start}
      onPointerMove={navigation.move}
      onPointerUp={navigation.stop}
      onPointerCancel={navigation.stop}
    >
      <div class={styles.stage} style={{ transform: transformOf(view()) }}>
        {props.children}
      </div>
    </div>
  );
}

/** What the bundled view keeps in the entry of the history: the chosen module and the zoom and
 * place of the drawing (ADR 0157). */
interface BundledView {
  chosen: string | null;
  view: View;
}

/** The state of the bundled view: its look comes from the address, the choice and the view from the
 * entry of the history, and both are kept there again. */
function useBundledState(model: () => MatrixModel) {
  const look = readBundledLook();
  const back = recall<BundledView>(BUNDLED_VIEW_NAME)(activeProject() ?? 0);
  const known = back?.chosen != null && model().items.has(back.chosen);
  const [chosen, setChosen] = createSignal<string | null>(known ? (back?.chosen ?? null) : null);
  const [view, setView] = createSignal<View>(back?.view ?? { scale: 1, x: 0, y: 0 });
  const [strength, setStrength] = createSignal<number>(look.strength);
  const [onlyViolations, setOnlyViolations] = createSignal(look.onlyViolations);
  const [weak, setWeak] = createSignal(look.weak);
  createEffect(() =>
    writeBundledLook({ strength: strength(), onlyViolations: onlyViolations(), weak: weak() }),
  );
  keepView<BundledView>(BUNDLED_VIEW_NAME, activeProject, () => ({
    chosen: chosen(),
    view: view(),
  }));
  return {
    chosen,
    setChosen,
    view,
    setView,
    strength,
    setStrength,
    onlyViolations,
    setOnlyViolations,
    weak,
    setWeak,
  };
}

/** The bundled-edges view of the dependencies page (ADR 0193, mock 82). */
export function BundledScreen() {
  const [hover, setHover] = createSignal<string | null>(null);
  const model = createMemo(() => allModules());
  const state = useBundledState(model);
  const { chosen, setChosen, strength, onlyViolations } = state;
  const circle = createMemo(() => layoutCircle(model()));
  const cells = createMemo(() => filledCells(model()));
  const shown = () => visibleCells(cells(), onlyViolations(), hover() ?? chosen());
  return (
    <>
      <div class={styles.pane}>
        <Bar
          weak={state.weak()}
          onWeak={state.setWeak}
          only={onlyViolations()}
          onOnly={state.setOnlyViolations}
          strength={strength()}
          onStrength={state.setStrength}
        />
        <Summary model={model()} />
        <Canvas view={state.view()} onView={state.setView}>
          <Picture
            circle={circle()}
            cells={shown()}
            strength={strength()}
            chosen={chosen()}
            hover={hover()}
            weak={state.weak()}
            onChoose={setChosen}
            onHover={setHover}
          />
        </Canvas>
        <Legend lines={bundledLines} />
        <MoreNote />
      </div>
      <Side cells={cells()} model={model()} chosen={chosen()} onChoose={setChosen} />
    </>
  );
}
