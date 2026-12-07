import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { DEPTHS, LEVEL } from "./consts";
import type { Level } from "./types";
import { ViewSwitch } from "./ViewSwitch";
import styles from "./Toolbar.module.css";

type ToolbarProps = {
  level: Level;
  onLevel: (level: Level) => void;
  /** Whether a type is known to put in the middle: the one chosen in the explorer. */
  focusable: boolean;
  onTypeFocus: () => void;
  depth: number;
  onDepth: (depth: number) => void;
  weak: boolean;
  onWeak: (on: boolean) => void;
  violationsOnly: boolean;
  onViolationsOnly: (on: boolean) => void;
  /** The two switches of the system-critical symbols (ADR 0068); `null` where the map has none. */
  critical: CriticalSwitches | null;
  onFit: () => void;
  view: string;
  onView: (view: string) => void;
};

/** The switches "Highlight critical" and "only critical and their neighbours". */
export interface CriticalSwitches {
  highlight: boolean;
  onHighlight: (on: boolean) => void;
  only: boolean;
  onOnly: (on: boolean) => void;
}

/** The three levels of the map. */
function Levels(props: ToolbarProps) {
  const off = props.focusable ? undefined : t(I18N_KEYS.GRAPH_TYPES_PICK);
  const choose = (level: Level) =>
    level === LEVEL.types ? props.onTypeFocus() : props.onLevel(level);
  return (
    <ToggleGroup
      label={t(I18N_KEYS.GRAPH_LEVEL_LABEL)}
      options={[
        { id: LEVEL.layers, text: t(I18N_KEYS.GRAPH_MODE_LAYERS) },
        { id: LEVEL.namespaces, text: t(I18N_KEYS.GRAPH_MODE_NAMESPACES) },
        { id: LEVEL.modules, text: t(I18N_KEYS.GRAPH_MODE_MODULES) },
        { id: LEVEL.types, text: t(I18N_KEYS.GRAPH_MODE_TYPE_FOCUS), off },
      ]}
      value={props.level}
      onChange={choose}
    />
  );
}

/** The depth of the namespace level. */
function Depths(props: ToolbarProps) {
  return (
    <ChoiceSelect
      ordered
      label={t(I18N_KEYS.GRAPH_DEPTH_LABEL)}
      options={DEPTHS.map((item) => ({ id: String(item.value), text: t(item.label) }))}
      value={String(props.depth)}
      onChange={(id) => props.onDepth(Number(id))}
    />
  );
}

/** A checkbox with its label. */
function Toggle(props: {
  checked: boolean;
  label: string;
  onChange: (on: boolean) => void;
  disabled?: boolean;
  title?: string | undefined;
}) {
  return (
    <label class={styles.toggle} title={props.title}>
      <input
        type="checkbox"
        checked={props.checked}
        disabled={props.disabled}
        onChange={(event) => props.onChange(event.currentTarget.checked)}
      />
      {props.label}
    </label>
  );
}

/** The two switches of the critical symbols, where the map has them. */
function CriticalToggles(props: { critical: CriticalSwitches | null }) {
  return (
    <Show when={props.critical}>
      {(critical) => (
        <>
          <Toggle
            checked={critical().highlight}
            label={t(I18N_KEYS.GRAPH_TOGGLE_CRITICAL)}
            onChange={critical().onHighlight}
          />
          <Toggle
            checked={critical().only}
            label={t(I18N_KEYS.GRAPH_TOGGLE_CRITICAL_ONLY)}
            onChange={critical().onOnly}
          />
        </>
      )}
    </Show>
  );
}

/** The switches above the map (mock 3): the level, "all connections weak", "violations only" and
 * the hint on the mouse; `F` fits the picture to the view. */
export function Toolbar(props: ToolbarProps) {
  return (
    <div class={styles.bar}>
      <ViewSwitch
        view={props.view}
        matrixPossible={props.level === LEVEL.modules}
        pictureOk={props.level === LEVEL.layers}
        onView={props.onView}
      />
      <Levels {...props} />
      <Show when={props.level === LEVEL.namespaces || props.level === LEVEL.modules}>
        <Depths {...props} />
      </Show>
      <Toggle checked={props.weak} label={t(I18N_KEYS.GRAPH_TOGGLE_WEAK)} onChange={props.onWeak} />
      <Toggle
        checked={props.violationsOnly}
        disabled={props.level !== LEVEL.layers}
        title={
          props.level === LEVEL.layers ? undefined : t(I18N_KEYS.GRAPH_TOGGLE_VIOLATIONS_ONLY_HINT)
        }
        label={t(I18N_KEYS.GRAPH_TOGGLE_VIOLATIONS_ONLY)}
        onChange={props.onViolationsOnly}
      />
      <CriticalToggles critical={props.critical} />
      <Button small onClick={props.onFit}>
        {t(I18N_KEYS.GRAPH_ACTION_FIT)} <kbd class={styles.kbd}>{t(I18N_KEYS.GRAPH_FIT_KEY)}</kbd>
      </Button>
      <span class={styles.hint}>{t(I18N_KEYS.GRAPH_HINT_NAVIGATION)}</span>
    </div>
  );
}
