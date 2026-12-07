import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { CheckboxLabel } from "../../shared/ui/CheckboxLabel";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { createCopier } from "../../shared/ui/copier";
import { COPY } from "../../shared/ui/consts";
import { SearchField } from "../../shared/ui/SearchField";
import { ITEM, MARKDOWN, MATRIX_MODE, MATRIX_ZOOMS, VIEW } from "./consts";
import { setGraphView } from "./graph";
import { matrixMarkdown } from "./matrix";
import type { MatrixState } from "./useMatrix";
import { UnitSwitch, ViewSwitch } from "./ViewSwitch";
import styles from "./Matrix.module.css";

/** The choice between the whole matrix and the focus on one module. The focus is greyed out until a
 * module is named, by a press on its name or on a selected cell (mock 86). */
function ModeSelect(props: { state: MatrixState }) {
  const { state } = props;
  const candidate = () => {
    const cell = state.selected();
    const items = state.model().items;
    return [cell?.from, cell?.to].find((key) => key && items.get(key)?.kind === ITEM.module);
  };
  return (
    <ChoiceSelect
      label={t(I18N_KEYS.GRAPH_MATRIX_MODE)}
      ordered
      options={[
        { id: MATRIX_MODE.all, text: t(I18N_KEYS.GRAPH_MATRIX_MODE_ALL) },
        {
          id: MATRIX_MODE.focus,
          text: t(I18N_KEYS.GRAPH_MATRIX_MODE_FOCUS),
          off:
            state.focus() !== null || candidate() !== undefined
              ? undefined
              : t(I18N_KEYS.GRAPH_MATRIX_FOCUS_NONE),
        },
      ]}
      value={state.focus() === null ? MATRIX_MODE.all : MATRIX_MODE.focus}
      onChange={(mode) => state.setFocus(mode === MATRIX_MODE.all ? null : (candidate() ?? null))}
    />
  );
}

/** The zoom of the grid, in steps. */
function ZoomSelect(props: { state: MatrixState }) {
  return (
    <ChoiceSelect
      label={t(I18N_KEYS.GRAPH_MATRIX_ZOOM)}
      ordered
      options={MATRIX_ZOOMS.map((percent) => ({
        id: String(percent),
        text: t(I18N_KEYS.GRAPH_MATRIX_ZOOM_VALUE, { percent }),
      }))}
      value={String(props.state.zoom())}
      onChange={(id) => props.state.setZoom(Number(id))}
    />
  );
}

/** The switches of what the grid shows: layers, folders, only the modules that have relations. */
function Switches(props: { state: MatrixState }) {
  const { state } = props;
  return (
    <>
      <CheckboxLabel class={styles.check} checked={state.grouped()} onChange={state.setGrouped}>
        {t(I18N_KEYS.GRAPH_MATRIX_GROUP)}
      </CheckboxLabel>
      <CheckboxLabel
        class={styles.check}
        checked={state.folding.folded()}
        onChange={state.folding.setFold}
      >
        {t(I18N_KEYS.GRAPH_MATRIX_FOLD)}
      </CheckboxLabel>
      <CheckboxLabel class={styles.check} checked={state.onlyUsed()} onChange={state.setOnlyUsed}>
        {t(I18N_KEYS.GRAPH_MATRIX_ONLY_USED)}
      </CheckboxLabel>
    </>
  );
}

/** Opens or closes all folders; greyed out with the reason where the folders are not folded. */
function FoldButtons(props: { state: MatrixState }) {
  const off = () =>
    props.state.folding.folded() && props.state.focus() === null
      ? undefined
      : t(I18N_KEYS.GRAPH_MATRIX_FOLD_OFF);
  return (
    <>
      <Button
        small
        disabled={off() !== undefined}
        title={off()}
        onClick={props.state.folding.openAll}
      >
        {t(I18N_KEYS.GRAPH_MATRIX_OPEN_ALL)}
      </Button>
      <Button
        small
        disabled={off() !== undefined}
        title={off()}
        onClick={props.state.folding.closeAll}
      >
        {t(I18N_KEYS.GRAPH_MATRIX_CLOSE_ALL)}
      </Button>
    </>
  );
}

/** The rows above the grid: the view, the mode, the zoom, the switches, the search and the copy button. */
export function MatrixBar(props: { state: MatrixState }) {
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
      <ModeSelect state={state} />
      <ZoomSelect state={state} />
      <Switches state={state} />
      <FoldButtons state={state} />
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
