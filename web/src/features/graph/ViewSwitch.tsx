import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { UNIT, VIEW } from "./consts";
import { graphUnit, setGraphUnit } from "./graph";
import type { Unit } from "./types";

/** The kinds of picture of the dependencies page: the map and the matrix. The matrix draws the
 * modules, so it is greyed out with the reason while another level is chosen (ADR 0192). */
export function ViewSwitch(props: {
  view: string;
  matrixPossible: boolean;
  onView: (view: string) => void;
}) {
  const off = () => (props.matrixPossible ? undefined : t(I18N_KEYS.GRAPH_VIEW_MATRIX_OFF));
  return (
    <ToggleGroup
      label={t(I18N_KEYS.GRAPH_VIEW_LABEL)}
      options={[
        { id: VIEW.map, text: t(I18N_KEYS.GRAPH_VIEW_MAP) },
        { id: VIEW.matrix, text: t(I18N_KEYS.GRAPH_VIEW_MATRIX), off: off() },
        { id: VIEW.bundled, text: t(I18N_KEYS.GRAPH_VIEW_BUNDLED), off: off() },
      ]}
      value={props.view}
      onChange={props.onView}
    />
  );
}

/** The two units of the matrix and of the bundled view, with the text of their choice. */
function unitChoices(): { id: Unit; text: string }[] {
  return sortedOptions(
    [
      { id: UNIT.modules, text: t(I18N_KEYS.GRAPH_UNIT_MODULES) },
      { id: UNIT.files, text: t(I18N_KEYS.GRAPH_UNIT_FILES) },
    ],
    (choice) => choice.text,
  );
}

/** The level of the matrix and of the bundled view: their rows are modules or files (ADR 0193). */
export function UnitSwitch() {
  return (
    <label>
      {t(I18N_KEYS.GRAPH_UNIT_LABEL)}{" "}
      <Select
        small
        value={graphUnit()}
        onChange={(event) => setGraphUnit(event.currentTarget.value as Unit)}
      >
        <For each={unitChoices()}>
          {(choice) => <option value={choice.id}>{choice.text}</option>}
        </For>
      </Select>
    </label>
  );
}
