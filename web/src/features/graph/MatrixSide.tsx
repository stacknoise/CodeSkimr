import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { BareButton, Button } from "../../shared/ui/Button";
import { TONE } from "../../shared/ui/consts";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { ITEM, MATRIX_PARTS_MAX, RELATION } from "./consts";
import { modulesPanelWidth } from "./layout";
import { cellAt, violationsOf, type MatrixCell, type MatrixModel } from "./matrix";
import { PathLine, shortLabel } from "./QualifiedName";
import { EdgePlaces } from "./ModulePlaces";
import styles from "./Matrix.module.css";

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

/** The full name of a row or column: a module's qualified name, or a folder's path. */
function titleOf(model: MatrixModel, key: string): string {
  return model.items.get(key)?.title ?? key;
}

/** The short name of a row or column: a module's own name, or the last part of a folder's path. */
function shortOf(model: MatrixModel, key: string): string {
  return model.items.get(key)?.label ?? shortLabel(key);
}

/** The relation as short names; the whole names are the tooltip. */
function pairText(model: MatrixModel, from: string, to: string): string {
  return t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, {
    from: shortOf(model, from),
    to: shortOf(model, to),
  });
}

/** The relation as short names, and, when both ends have the same short name, their paths in grey. */
function PairHead(props: { model: MatrixModel; from: string; to: string }) {
  const same = () => shortOf(props.model, props.from) === shortOf(props.model, props.to);
  return (
    <span
      title={t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, {
        from: titleOf(props.model, props.from),
        to: titleOf(props.model, props.to),
      })}
    >
      {pairText(props.model, props.from, props.to)}
      <Show when={same()}>
        <PathLine path={titleOf(props.model, props.from)} />
        <PathLine path={titleOf(props.model, props.to)} />
      </Show>
    </span>
  );
}

/** Whether a row or column is one module (and not a folder). */
function isModule(model: MatrixModel, key: string): boolean {
  return model.items.get(key)?.kind === ITEM.module;
}

/** The facts of a relation: the uses, the opposite direction, the kind and the layers. */
function relationFacts(model: MatrixModel, cell: MatrixCell) {
  const kind = relationOf(cell);
  const layerOf = (key: string) =>
    model.items.get(key)?.layer ?? t(I18N_KEYS.GRAPH_MATRIX_NO_LAYER);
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

/** The pairs of a list as the user reads them (source, then target), alphabetically. */
function alphabetical(model: MatrixModel, cells: readonly MatrixCell[]): MatrixCell[] {
  return sortedOptions(cells, (cell) => pairText(model, cell.from, cell.to));
}

/** The cells of the modules behind a cell of a closed folder: the ones with the most uses (at most
 * `MATRIX_PARTS_MAX`), listed alphabetically. */
function partsOf(full: MatrixModel, model: MatrixModel, cell: MatrixCell): MatrixCell[] {
  const owner = (name: string) => model.owner.get(name) ?? name;
  const biggest = [...full.cells.values()]
    .flatMap((line) => [...line.values()])
    .filter((part) => owner(part.from) === cell.from && owner(part.to) === cell.to)
    .sort((left, right) => right.count - left.count)
    .slice(0, MATRIX_PARTS_MAX);
  return alphabetical(full, biggest);
}

/** The pairs of modules behind a folder cell; a press opens the folders and selects the pair. */
function FolderParts(props: {
  full: MatrixModel;
  model: MatrixModel;
  cell: MatrixCell;
  onPick: (cell: MatrixCell) => void;
}) {
  const parts = () => partsOf(props.full, props.model, props.cell);
  return (
    <section class={styles.violations}>
      <h3>{t(I18N_KEYS.GRAPH_MATRIX_PARTS_TITLE, { count: parts().length })}</h3>
      <For each={parts()}>
        {(part) => (
          <BareButton
            class={styles.violationRow}
            title={t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, { from: part.from, to: part.to })}
            onClick={() => props.onPick(part)}
          >
            {t(I18N_KEYS.GRAPH_MATRIX_PART, {
              from: shortOf(props.full, part.from),
              to: shortOf(props.full, part.to),
              count: part.count,
            })}
          </BareButton>
        )}
      </For>
      <p class={styles.hint}>{t(I18N_KEYS.GRAPH_MATRIX_PARTS_HINT)}</p>
    </section>
  );
}

/** The cells that break the layers, each a button that selects the cell. */
function ViolationList(props: { model: MatrixModel; onSelect: (cell: MatrixCell) => void }) {
  const found = () => alphabetical(props.model, violationsOf(props.model));
  return (
    <Show when={found().length > 0}>
      <section class={styles.violations}>
        <h3>{t(I18N_KEYS.GRAPH_MATRIX_VIOLATIONS_TITLE)}</h3>
        <For each={found()}>
          {(cell) => (
            <BareButton
              class={styles.violationRow}
              title={t(I18N_KEYS.GRAPH_MODULES_PLACE_USES, { from: cell.from, to: cell.to })}
              onClick={() => props.onSelect(cell)}
            >
              {pairText(props.model, cell.from, cell.to)}
            </BareButton>
          )}
        </For>
      </section>
    </Show>
  );
}

/** The buttons that put one end of the relation in the focus (mock 86); only modules can be in it. */
function FocusButtons(props: {
  model: MatrixModel;
  cell: MatrixCell;
  onFocus: (name: string) => void;
}) {
  const ends = () => [props.cell.from, props.cell.to].filter((key) => isModule(props.model, key));
  return (
    <div class={styles.chips}>
      <For each={ends()}>
        {(key) => (
          <Button small onClick={() => props.onFocus(key)}>
            {t(I18N_KEYS.GRAPH_MATRIX_FOCUS_BUTTON, {
              name: props.model.items.get(key)?.label ?? key,
            })}
          </Button>
        )}
      </For>
    </div>
  );
}

export interface MatrixSideProps {
  project: number;
  model: MatrixModel;
  full: MatrixModel;
  cell: MatrixCell | null;
  /** Selects a cell of two modules, opening their folders first. */
  onPick: (cell: MatrixCell) => void;
  onFocus: (name: string) => void;
}

/** What the panel shows of a selected cell: its facts, and its places or the pairs behind it. */
function Relation(props: MatrixSideProps & { cell: MatrixCell }) {
  const plain = () =>
    isModule(props.model, props.cell.from) && isModule(props.model, props.cell.to);
  return (
    <>
      <SidePanelHead
        kind={t(I18N_KEYS.GRAPH_MATRIX_SIDE_KIND)}
        title={<PairHead model={props.model} from={props.cell.from} to={props.cell.to} />}
        code
      />
      <Facts items={relationFacts(props.model, props.cell)} />
      <FocusButtons model={props.model} cell={props.cell} onFocus={props.onFocus} />
      <Show
        when={plain()}
        fallback={
          <FolderParts
            full={props.full}
            model={props.model}
            cell={props.cell}
            onPick={props.onPick}
          />
        }
      >
        <EdgePlaces project={props.project} edge={props.cell} />
      </Show>
    </>
  );
}

/** The panel beside the matrix: the selected relation with its places, and the violations. */
export function MatrixSide(props: MatrixSideProps) {
  return (
    <SidePanel pane={modulesPanelWidth} label={t(I18N_KEYS.GRAPH_MATRIX_SIDE_KIND)}>
      <Show
        when={props.cell}
        fallback={<p class={styles.explain}>{t(I18N_KEYS.GRAPH_MATRIX_SIDE_EMPTY)}</p>}
      >
        {(cell) => <Relation {...props} cell={cell()} />}
      </Show>
      <ViolationList model={props.full} onSelect={props.onPick} />
    </SidePanel>
  );
}
