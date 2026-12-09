import { createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import {
  HALF,
  MATRIX_COLLAPSE_FROM,
  MATRIX_OVERVIEW_FROM,
  MATRIX_VARS,
  PERCENT,
  SUMMARY_JOIN,
} from "./consts";
import { filesWanted, modulesInfo } from "./graph";
import { summaryOf, type MatrixCell, type MatrixModel } from "./matrix";
import { MatrixBar } from "./MatrixBar";
import { MatrixGrid } from "./MatrixGrid";
import { MatrixOverview, type Viewport } from "./MatrixOverview";
import { keepMatrix } from "./matrixMemory";
import { MatrixSide } from "./MatrixSide";
import { neighbour, useMatrix, type MatrixState } from "./useMatrix";
import styles from "./Matrix.module.css";

export { neighbour };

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
      <div class={styles.how}>
        <h3>{t(I18N_KEYS.GRAPH_MATRIX_HOW_TITLE)}</h3>
        <p>{t(I18N_KEYS.GRAPH_MATRIX_HOW)}</p>
      </div>
    </div>
  );
}

/** The line under the heading, in one line: how many modules, relations, violations and cycles the
 * matrix has and, in the focus, which module is shown. The way back is the dropdown "Show". */
function Summary(props: { state: MatrixState; cycles: number }) {
  const { state } = props;
  return (
    <p class={styles.summary}>
      {t(
        filesWanted() ? I18N_KEYS.GRAPH_FILES_MATRIX_SUMMARY : I18N_KEYS.GRAPH_MATRIX_SUMMARY,
        summaryOf(state.full(), props.cycles),
      )}
      <Show when={state.focus()}>
        {(name) => (
          <>
            {SUMMARY_JOIN}
            {t(I18N_KEYS.GRAPH_MATRIX_FOCUS_SUMMARY, {
              shown: state.model().modules.length,
              all: state.full().modules.length,
              name: name(),
            })}
          </>
        )}
      </Show>
    </p>
  );
}

/** The layers that are folded away, each a button that shows it again. */
function CollapsedLayers(props: { state: MatrixState }) {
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

/** The part of the grid on the screen, as shares of the whole scrolling area. */
function viewportOf(area: HTMLElement): Viewport {
  return {
    x: area.scrollLeft / area.scrollWidth,
    y: area.scrollTop / area.scrollHeight,
    width: Math.min(1, area.clientWidth / area.scrollWidth),
    height: Math.min(1, area.clientHeight / area.scrollHeight),
  };
}

/** The place of the grid on the screen, and the jump to a place of the overview. */
function useViewport() {
  let area: HTMLDivElement | undefined;
  const element = () => area;
  const [view, setView] = createSignal<Viewport | null>(null);
  const see = () => setView(area ? viewportOf(area) : null);
  const jump = (x: number, y: number) =>
    area?.scrollTo({
      left: x * area.scrollWidth - area.clientWidth * HALF,
      top: y * area.scrollHeight - area.clientHeight * HALF,
    });
  const attach = (element: HTMLDivElement) => {
    area = element;
    queueMicrotask(see);
  };
  return { view, see, jump, attach, element };
}

/** The lines that the overview marks in the focus: the row and the column of the focused module only,
 * not those of its neighbours (they would fill the picture with stripes). */
function focusLines(state: MatrixState): string[] {
  const focus = state.focus();
  return focus === null ? [] : [focus];
}

/** The overview: in the focus it shows the whole matrix with the focus marked, else the place on screen. */
function Overview(props: { state: MatrixState; viewport: ReturnType<typeof useViewport> }) {
  const { state } = props;
  const focusing = () => state.focus() !== null;
  const shown = () => focusing() || state.model().modules.length >= MATRIX_OVERVIEW_FROM;
  return (
    <Show when={shown()}>
      <MatrixOverview
        model={focusing() ? state.full() : state.model()}
        view={focusing() ? null : props.viewport.view()}
        lines={focusLines(state)}
        onJump={props.viewport.jump}
      />
    </Show>
  );
}

/** The buttons of the corner: all folders open or closed; off, with the reason, where nothing is folded. */
function foldsOf(state: MatrixState) {
  return {
    off:
      state.folding.folded() && state.focus() === null
        ? undefined
        : t(I18N_KEYS.GRAPH_MATRIX_FOLD_OFF),
    openAll: state.folding.openAll,
    closeAll: state.folding.closeAll,
  };
}

/** The scrolling area with the grid and the overview, or the note that there is nothing to show. */
function Scroller(props: {
  state: MatrixState;
  collapsible: boolean;
  viewport: ReturnType<typeof useViewport>;
}) {
  const { state, viewport } = props;
  return (
    <div class={styles.wrap}>
      <div
        ref={viewport.attach}
        class={styles.scroll}
        style={{ [MATRIX_VARS.zoom]: String(state.zoom() / PERCENT) }}
        onScroll={viewport.see}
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
            onCollapse={props.collapsible ? state.toggle : null}
            onFold={state.folding.toggle}
            onFocus={(name) => state.setFocus(name)}
            folds={foldsOf(state)}
          />
        </Show>
      </div>
      <Overview state={state} viewport={viewport} />
    </div>
  );
}

/** Selects a cell of two modules: their folders open, and a focus that hides them is left. */
function useOpenPick(state: MatrixState) {
  return (cell: MatrixCell) => {
    state.folding.reveal(cell.from, cell.to);
    if (!state.model().items.has(cell.from) || !state.model().items.has(cell.to)) {
      state.setFocus(null);
    }
    state.pick(cell);
  };
}

/** What the matrix keeps in the address and in the entry of the history (ADR 0157). */
function keptOf(state: MatrixState) {
  return {
    look: {
      grouped: state.grouped(),
      folded: state.folding.chosenFold(),
      onlyUsed: state.onlyUsed(),
      zoom: state.zoom(),
      query: state.query(),
      collapsed: state.collapsed(),
      focus: state.focus(),
    },
    open: state.folding.open(),
    selected: state.selected(),
  };
}

/** The matrix view of the dependencies page (ADR 0192, 0198; mocks 78, 84 to 86): the grid with its
 * bar and legend, and the panel of the selected relation. */
export function MatrixScreen(props: { project: number }) {
  const state = useMatrix(props.project);
  const viewport = useViewport();
  keepMatrix(props.project, () => keptOf(state), viewport.element, state.remembered);
  const open = useOpenPick(state);
  const collapsible = () => (modulesInfo()?.modules.length ?? 0) >= MATRIX_COLLAPSE_FROM;
  return (
    <>
      <div class={styles.pane}>
        <MatrixBar state={state} />
        <Summary state={state} cycles={modulesInfo()?.cycles.length ?? 0} />
        <CollapsedLayers state={state} />
        <Scroller state={state} collapsible={collapsible()} viewport={viewport} />
        <Legend />
        <Show when={(modulesInfo()?.modules_more ?? 0) > 0}>
          <p class={styles.more}>
            {t(filesWanted() ? I18N_KEYS.GRAPH_FILES_MORE : I18N_KEYS.GRAPH_MODULES_MORE, {
              count: modulesInfo()?.modules_more ?? 0,
            })}
          </p>
        </Show>
      </div>
      <Show when={modulesInfo()}>
        <MatrixSide
          project={props.project}
          model={state.model()}
          full={state.full()}
          cell={state.selected()}
          onPick={open}
          onFocus={(name) => state.setFocus(name)}
        />
      </Show>
    </>
  );
}
