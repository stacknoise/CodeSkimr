import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { activeProject } from "../../shared/project/active";
import { typeChosenIn } from "../explorer/explorer";
import { LEVEL } from "./consts";
import { graphFocus, graphLevel, setGraphFocus, setGraphLevel } from "./graph";
import type { Level } from "./types";

/** The four levels of the dependencies page: layers, namespaces, modules and the focus on one type.
 * It is shown in every view and never hidden; the type focus is greyed out, with the reason, while
 * no type is chosen in the explorer. */
export function LevelSwitch(props: {
  level: Level;
  /** Whether a type is known to put in the middle: the one chosen in the explorer. */
  focusable: boolean;
  onLevel: (level: Level) => void;
  onTypeFocus: () => void;
}) {
  const off = () => (props.focusable ? undefined : t(I18N_KEYS.GRAPH_TYPES_PICK));
  const choose = (level: Level) =>
    level === LEVEL.types ? props.onTypeFocus() : props.onLevel(level);
  return (
    <ToggleGroup
      label={t(I18N_KEYS.GRAPH_LEVEL_LABEL)}
      options={[
        { id: LEVEL.layers, text: t(I18N_KEYS.GRAPH_MODE_LAYERS) },
        { id: LEVEL.namespaces, text: t(I18N_KEYS.GRAPH_MODE_NAMESPACES) },
        { id: LEVEL.modules, text: t(I18N_KEYS.GRAPH_MODE_MODULES) },
        { id: LEVEL.types, text: t(I18N_KEYS.GRAPH_MODE_TYPE_FOCUS), off: off() },
      ]}
      value={props.level}
      onChange={choose}
    />
  );
}

/** The level switch for the views that have no map state of their own (matrix, bundled view,
 * picture of the layers): choosing a level leads back to the map of that level. */
export function ConnectedLevelSwitch() {
  const chosen = () => typeChosenIn(activeProject());
  const focusType = () => {
    const type = chosen();
    if (type !== null) {
      setGraphFocus(type);
      setGraphLevel(LEVEL.types);
    }
  };
  return (
    <LevelSwitch
      level={graphLevel()}
      focusable={chosen() !== null || graphFocus() !== null}
      onLevel={setGraphLevel}
      onTypeFocus={focusType}
    />
  );
}
