import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { VIEW } from "./consts";

/** The kinds of picture of the dependencies page: the map and the matrix. The matrix draws the
 * modules, so it is greyed out with the reason while another level is chosen (ADR 0192). */
export function ViewSwitch(props: {
  view: string;
  matrixPossible: boolean;
  onView: (view: string) => void;
}) {
  const off = () => (props.matrixPossible ? undefined : t(I18N_KEYS.GRAPH_VIEW_MATRIX_OFF));
  return (
    <ChoiceSelect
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
