import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { BareButton, Button } from "../../shared/ui/Button";
import { CheckboxLabel } from "../../shared/ui/CheckboxLabel";
import { createCopier } from "../../shared/ui/copier";
import { COPY, TONE } from "../../shared/ui/consts";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { SearchField } from "../../shared/ui/SearchField";
import { MARKDOWN, MATRIX_COLLAPSE_FROM, MATRIX_KEYS, RELATION, VIEW } from "./consts";
import { filesWanted, graphData, setGraphView, modulesInfo } from "./graph";
import { modulesPanelWidth } from "./layout";
import {
  buildMatrix,
  cellAt,
  matrixMarkdown,
  summaryOf,
  violationsOf,
  type MatrixCell,
  type MatrixModel,
} from "./matrix";
import { MatrixGrid } from "./MatrixGrid";
import { EdgePlaces } from "./ModulePlaces";
import type { ModulesInfo } from "./types";
import { UnitSwitch, ViewSwitch } from "./ViewSwitch";
import styles from "./Matrix.module.css";

/** The next filled cell from `from` in the direction of a cursor key, `null` at the edge. */
export function neighbour(
  model: MatrixModel,
  from: MatrixCell,
  step: { row: number; column: number },
): MatrixCell | null {
  let row = model.modules.indexOf(from.from) + step.row;
  let column = model.modules.indexOf(from.to) + step.column;
  while (row >= 0 && column >= 0 && row < model.modules.length && column < model.modules.length) {
    const found = cellAt(model, model.modules[row] ?? "", model.modules[column] ?? "");
    if (found !== undefined) {
      return found;
    }
    row += step.row;
    column += step.column;
  }
  return null;
}

/** What a filled cell stands for: a cycle, a violation of the layers, or an allowed dependency. */
function relationOf(cell: MatrixCell): (typeof RELATION)[keyof typeof RELATION] {
  if (cell.violation) {
    return RELATION.violation;
  }
  return cell.cycle ? RELATION.cycle : RELATION.plain;
}

const KIND_TEXT = {
  cycle: I18N_KEYS.GRAPH_MATRIX_KIND_CYCLE,
  violation: I18N_KEYS.GRAPH_MATRIX_KIND_VIOLATION,
  plain: I18N_KEYS.GRAPH_MATRIX_KIND_PLAIN,
} as const;
const KIND_TONE = { cycle: TONE.warn, violation: TONE.bad, plain: TONE.neutral } as const;

/** The facts of a relation: the uses, the opposite direction, the kind and the layers. */
function relationFacts(model: MatrixModel, cell: MatrixCell, layerOf: (name: string) => string) {
  const kind = relationOf(cell);
  return [
    { label: t(I18N_KEYS.GRAPH_MATRIX_FACT_USES), value: cell.count },
    {
      label: t(I18N_KEYS.GRAPH_MATRIX_FACT_REVERSE),
      value: cellAt(model, cell.to, cell.from)?.count ?? t(I18N_KEYS.GRAPH_MATRIX_REVERSE_NONE),
    },
    {
      label: t(I18N_KEYS.GRAPH_MATRIX_FACT_KIND),
      value: <Pill tone={KIND_TONE[kind]}>{t(KIND_TEXT[kind])}</Pill>,
    },
    {
      label: t(I18N_KEYS.GRAPH_MATRIX_FACT_LAYERS),
      value: t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, {
        from: layerOf(cell.from),
        to: layerOf(cell.to),
      }),
    },
  ];
}

/** The cells that break the layers, each a button that selects the cell. */
function ViolationList(props: { model: MatrixModel; onSelect: (cell: MatrixCell) => void }) {
  const found = () => violationsOf(props.model);
  return (
    <Show when={found().length > 0}>
      <section class={styles.violations}>
        <h3>{t(I18N_KEYS.GRAPH_MATRIX_VIOLATIONS_TITLE)}</h3>
        <For each={found()}>
          {(cell) => (
            <BareButton class={styles.violationRow} onClick={() => props.onSelect(cell)}>
              {t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, { from: cell.from, to: cell.to })}
            </BareButton>
          )}
        </For>
      </section>
    </Show>
  );
}

/** The panel beside the matrix: the selected relation with its places. */
function Side(props: {
  project: number;
  model: MatrixModel;
  full: MatrixModel;
  cell: MatrixCell | null;
  info: ModulesInfo;
  onSelect: (cell: MatrixCell) => void;
}) {
  const layerOf = (name: string) =>
    props.info.modules.find((row) => row.name === name)?.layer ?? "";
  return (
    <SidePanel pane={modulesPanelWidth} label={t(I18N_KEYS.GRAPH_MATRIX_SIDE_KIND)}>
      <Show
        when={props.cell}
        fallback={<p class={styles.explain}>{t(I18N_KEYS.GRAPH_MATRIX_SIDE_EMPTY)}</p>}
      >
        {(cell) => (
          <>
            <SidePanelHead
              kind={t(I18N_KEYS.GRAPH_MATRIX_SIDE_KIND)}
              title={t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, { from: cell().from, to: cell().to })}
              code
            />
            <Facts items={relationFacts(props.model, cell(), layerOf)} />
            <EdgePlaces project={props.project} edge={cell()} />
          </>
        )}
      </Show>
      <ViolationList model={props.full} onSelect={props.onSelect} />
    </SidePanel>
  );
}

/** The scale of the colours and the marks, written out. */
function Legend() {
  return (
    <div class={styles.legend}>
      <h3>{t(I18N_KEYS.GRAPH_MATRIX_LEGEND_TITLE)}</h3>
      <span class={styles.ramp} aria-hidden="true" />
      <span>{t(I18N_KEYS.GRAPH_MATRIX_LEGEND_FEW)}</span>
      <span>{t(I18N_KEYS.GRAPH_MATRIX_LEGEND_MANY)}</span>
      <span class={styles.keyViolation}>{t(I18N_KEYS.GRAPH_MATRIX_LEGEND_VIOLATION)}</span>
      <span class={styles.keyCycle}>{t(I18N_KEYS.GRAPH_MATRIX_LEGEND_CYCLE)}</span>
      <h3>{t(I18N_KEYS.GRAPH_MATRIX_HOW_TITLE)}</h3>
      <p>{t(I18N_KEYS.GRAPH_MATRIX_HOW)}</p>
    </div>
  );
}

/** The selected cell, and the cursor keys that move it along rows and columns. */
function useSelection(model: () => MatrixModel) {
  const [selected, setSelected] = createSignal<MatrixCell | null>(null);
  const [focusing, setFocusing] = createSignal(false);
  const pick = (cell: MatrixCell | null) => {
    setFocusing(false);
    setSelected(cell);
  };
  const move = (key: string) => {
    const step = MATRIX_KEYS[key as keyof typeof MATRIX_KEYS];
    const from = selected();
    const next = step && from ? neighbour(model(), from, step) : null;
    if (next) {
      setFocusing(true);
      setSelected(next);
    }
    return next !== null;
  };
  return { selected, pick, focusing, move };
}

/** The matrix of all modules (for the numbers and the violations) and the one that is drawn, which
 * leaves out the layers that are folded away. */
function useModels(grouped: () => boolean, collapsed: () => string[]) {
  const full = createMemo(() =>
    buildMatrix(
      modulesInfo()?.modules ?? [],
      graphData()?.links ?? [],
      graphData()?.bands ?? [],
      true,
      currentLanguage(),
    ),
  );
  const model = createMemo(() =>
    buildMatrix(
      (modulesInfo()?.modules ?? []).filter((row) => !collapsed().includes(row.layer ?? "")),
      graphData()?.links ?? [],
      graphData()?.bands ?? [],
      grouped(),
      currentLanguage(),
    ),
  );
  return { full, model };
}

/** The state of the matrix: grouping, search, selection and the matrix built from the answer. */
function useMatrix() {
  const [grouped, setGrouped] = createSignal(true);
  const [query, setQuery] = createSignal("");
  const [collapsed, setCollapsed] = createSignal<string[]>([]);
  const toggle = (layer: string) =>
    setCollapsed((now) =>
      now.includes(layer) ? now.filter((one) => one !== layer) : [...now, layer],
    );
  const { full, model } = useModels(grouped, collapsed);
  const matches = (name: string) =>
    query() === "" || name.toLocaleLowerCase().includes(query().toLocaleLowerCase());
  const selection = useSelection(model);
  return {
    grouped,
    setGrouped,
    query,
    setQuery,
    ...selection,
    model,
    full,
    matches,
    collapsed,
    toggle,
  };
}

/** The line under the heading: how many modules, relations, violations and cycles the matrix shows. */
function Summary(props: { model: MatrixModel; cycles: number }) {
  return (
    <p class={styles.summary}>
      {t(
        filesWanted() ? I18N_KEYS.GRAPH_FILES_MATRIX_SUMMARY : I18N_KEYS.GRAPH_MATRIX_SUMMARY,
        summaryOf(props.model, props.cycles),
      )}
    </p>
  );
}

/** The row above the grid: the view, the grouping, the search and the copy button. */
function Bar(props: { state: ReturnType<typeof useMatrix> }) {
  const copier = createCopier();
  const label = () => {
    const state = copier.state();
    if (state === COPY.copied) return t(I18N_KEYS.GRAPH_MATRIX_COPIED);
    return state === COPY.failed
      ? t(I18N_KEYS.GRAPH_MATRIX_COPY_FAILED)
      : t(I18N_KEYS.GRAPH_MATRIX_COPY);
  };
  const { state } = props;
  return (
    <div class={styles.bar}>
      <ViewSwitch view={VIEW.matrix} matrixPossible pictureOk={false} onView={setGraphView} />
      <UnitSwitch />
      <CheckboxLabel class={styles.check} checked={state.grouped()} onChange={state.setGrouped}>
        {t(I18N_KEYS.GRAPH_MATRIX_GROUP)}
      </CheckboxLabel>
      <SearchField
        value={state.query()}
        label={t(I18N_KEYS.GRAPH_MATRIX_SEARCH)}
        onInput={state.setQuery}
      />
      <Button
        small
        onClick={() =>
          copier.copy(matrixMarkdown(state.model(), t(I18N_KEYS.GRAPH_MATRIX_CORNER), MARKDOWN))
        }
      >
        {label()}
      </Button>
    </div>
  );
}

/** The layers that are folded away, each a button that shows it again. */
function CollapsedLayers(props: { state: ReturnType<typeof useMatrix> }) {
  const { state } = props;
  return (
    <Show when={state.collapsed().length > 0}>
      <div class={styles.chips}>
        <For each={state.collapsed()}>
          {(layer) => (
            <Button
              small
              title={t(I18N_KEYS.GRAPH_MATRIX_EXPAND)}
              onClick={() => state.toggle(layer)}
            >
              {layer}
            </Button>
          )}
        </For>
      </div>
    </Show>
  );
}

/** The scrolling area with the grid, or the note that there is nothing to show. */
function Scroller(props: { state: ReturnType<typeof useMatrix>; collapsible: boolean }) {
  return (
    <div
      class={styles.scroll}
      onKeyDown={(event) => {
        if (props.state.move(event.key)) event.preventDefault();
      }}
    >
      <Show
        when={props.state.model().modules.length > 0}
        fallback={<p class={styles.explain}>{t(I18N_KEYS.GRAPH_MATRIX_NONE)}</p>}
      >
        <MatrixGrid
          model={props.state.model()}
          selected={props.state.selected()}
          matches={props.state.matches}
          focusing={props.state.focusing()}
          onSelect={props.state.pick}
          onCollapse={props.collapsible ? props.state.toggle : null}
        />
      </Show>
    </div>
  );
}

/** The text that says how many rows the limit leaves out: modules or files. */
const moreKey = () => (filesWanted() ? I18N_KEYS.GRAPH_FILES_MORE : I18N_KEYS.GRAPH_MODULES_MORE);

/** The matrix view of the dependencies page (ADR 0192, mock 78): the grid with its bar and legend,
 * and the panel of the selected relation. */
export function MatrixScreen(props: { project: number }) {
  const state = useMatrix();
  const collapsible = () => (modulesInfo()?.modules.length ?? 0) >= MATRIX_COLLAPSE_FROM;
  return (
    <>
      <div class={styles.pane}>
        <Bar state={state} />
        <Summary model={state.full()} cycles={modulesInfo()?.cycles.length ?? 0} />
        <CollapsedLayers state={state} />
        <Scroller state={state} collapsible={collapsible()} />
        <Legend />
        <Show when={(modulesInfo()?.modules_more ?? 0) > 0}>
          <p class={styles.more}>{t(moreKey(), { count: modulesInfo()?.modules_more ?? 0 })}</p>
        </Show>
      </div>
      <Show when={modulesInfo()}>
        {(info) => (
          <Side
            project={props.project}
            model={state.model()}
            full={state.full()}
            cell={state.selected()}
            info={info()}
            onSelect={state.pick}
          />
        )}
      </Show>
    </>
  );
}
