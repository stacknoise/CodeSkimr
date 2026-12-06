import { createMemo, createSignal, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { Button } from "../../shared/ui/Button";
import { CheckboxLabel } from "../../shared/ui/CheckboxLabel";
import { createCopier } from "../../shared/ui/copier";
import { COPY, TONE } from "../../shared/ui/consts";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { SearchField } from "../../shared/ui/SearchField";
import { MARKDOWN, MATRIX_KEYS, RELATION, VIEW } from "./consts";
import { graphData, setGraphView, modulesInfo } from "./graph";
import { modulesPanelWidth } from "./layout";
import { buildMatrix, cellAt, matrixMarkdown, type MatrixCell, type MatrixModel } from "./matrix";
import { MatrixGrid } from "./MatrixGrid";
import { EdgePlaces } from "./ModulePlaces";
import type { ModulesInfo } from "./types";
import { ViewSwitch } from "./ViewSwitch";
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

/** The panel beside the matrix: the selected relation with its places. */
function Side(props: {
  project: number;
  model: MatrixModel;
  cell: MatrixCell | null;
  info: ModulesInfo;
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

/** The state of the matrix: grouping, search, selection and the matrix built from the answer. */
function useMatrix() {
  const [grouped, setGrouped] = createSignal(true);
  const [query, setQuery] = createSignal("");
  const [selected, setSelected] = createSignal<MatrixCell | null>(null);
  const [focusing, setFocusing] = createSignal(false);
  const model = createMemo(() =>
    buildMatrix(
      modulesInfo()?.modules ?? [],
      graphData()?.links ?? [],
      graphData()?.bands ?? [],
      grouped(),
      currentLanguage(),
    ),
  );
  const matches = (name: string) =>
    query() === "" || name.toLocaleLowerCase().includes(query().toLocaleLowerCase());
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
  return { grouped, setGrouped, query, setQuery, selected, pick, model, matches, focusing, move };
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
      <ViewSwitch view={VIEW.matrix} matrixPossible onView={setGraphView} />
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

/** The matrix view of the dependencies page (ADR 0192, mock 78): the grid with its bar and legend,
 * and the panel of the selected relation. */
export function MatrixScreen(props: { project: number }) {
  const state = useMatrix();
  return (
    <>
      <div class={styles.pane}>
        <Bar state={state} />
        <div
          class={styles.scroll}
          onKeyDown={(event) => {
            if (state.move(event.key)) event.preventDefault();
          }}
        >
          <Show
            when={state.model().modules.length > 0}
            fallback={<p class={styles.explain}>{t(I18N_KEYS.GRAPH_MATRIX_NONE)}</p>}
          >
            <MatrixGrid
              model={state.model()}
              selected={state.selected()}
              matches={state.matches}
              focusing={state.focusing()}
              onSelect={state.pick}
            />
          </Show>
        </div>
        <Legend />
      </div>
      <Show when={modulesInfo()}>
        {(info) => (
          <Side
            project={props.project}
            model={state.model()}
            cell={state.selected()}
            info={info()}
          />
        )}
      </Show>
    </>
  );
}
