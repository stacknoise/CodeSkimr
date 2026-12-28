import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { DEPTHS, DISPLAY_ID, LEVEL } from "./consts";
import type { Level } from "./types";
import { NavigationHint } from "./NavigationHint";
import { LevelSwitch } from "./LevelSwitch";
import { ViewSwitch } from "./ViewSwitch";
import styles from "./Toolbar.module.css";
import type { SwitchMenuItem } from "../../shared/ui/SwitchMenu";
import { DisplayMenu } from "./DisplayMenu";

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
  /** The two switches of the system-critical symbols (ADR 0068). */
  critical: CriticalSwitches;
  /** The switch "show possible cycles" of the level "Modules" (issue 1856). */
  possible: PossibleSwitch;
  onFit: () => void;
  view: string;
  onView: (view: string) => void;
};

/** The switch that shows the possible cycles under the cycles of the level "Modules". */
export interface PossibleSwitch {
  on: boolean;
  onChange: (on: boolean) => void;
}

/** The switches "Highlight critical" and "only critical and their neighbours". */
export interface CriticalSwitches {
  highlight: boolean;
  onHighlight: (on: boolean) => void;
  only: boolean;
  onOnly: (on: boolean) => void;
  /** Why the two switches cannot be used now; `undefined` where they can. */
  off?: string | undefined;
}

/** The depth of the namespace level. */
function Depths(props: ToolbarProps) {
  const off = () =>
    props.level === LEVEL.namespaces || props.level === LEVEL.modules
      ? undefined
      : t(I18N_KEYS.GRAPH_DEPTH_OFF);
  return (
    <ChoiceSelect
      ordered
      off={off()}
      label={t(I18N_KEYS.GRAPH_DEPTH_LABEL)}
      options={DEPTHS.map((item) => ({ id: String(item.value), text: t(item.label) }))}
      value={String(props.depth)}
      onChange={(id) => props.onDepth(Number(id))}
    />
  );
}

/** The on/off options of the map behind one button "Display": greyed out, with the reason, where
 * the level has no use for them. */
function MapDisplay(props: ToolbarProps) {
  const layers = () => props.level === LEVEL.layers;
  const items = (): SwitchMenuItem[] => [
    {
      id: DISPLAY_ID.weak,
      label: t(I18N_KEYS.GRAPH_TOGGLE_WEAK),
      checked: props.weak,
      onChange: props.onWeak,
    },
    {
      id: DISPLAY_ID.violations,
      label: t(I18N_KEYS.GRAPH_TOGGLE_VIOLATIONS_ONLY),
      checked: props.violationsOnly,
      onChange: props.onViolationsOnly,
      off: layers() ? undefined : t(I18N_KEYS.GRAPH_TOGGLE_VIOLATIONS_ONLY_HINT),
    },
    {
      id: DISPLAY_ID.critical,
      label: t(I18N_KEYS.GRAPH_TOGGLE_CRITICAL),
      checked: props.critical.highlight,
      onChange: props.critical.onHighlight,
      off: props.critical.off,
    },
    {
      id: DISPLAY_ID.criticalOnly,
      label: t(I18N_KEYS.GRAPH_TOGGLE_CRITICAL_ONLY),
      checked: props.critical.only,
      onChange: props.critical.onOnly,
      off: props.critical.off,
    },
    {
      id: DISPLAY_ID.possible,
      label: t(I18N_KEYS.GRAPH_TOGGLE_POSSIBLE),
      checked: props.possible.on,
      onChange: props.possible.onChange,
      off: props.level === LEVEL.modules ? undefined : t(I18N_KEYS.GRAPH_TOGGLE_POSSIBLE_HINT),
    },
  ];
  return <DisplayMenu items={items()} />;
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
      <LevelSwitch
        level={props.level}
        focusable={props.focusable}
        onLevel={props.onLevel}
        onTypeFocus={props.onTypeFocus}
      />
      <Depths {...props} />
      <MapDisplay {...props} />
      <Button small onClick={props.onFit}>
        {t(I18N_KEYS.GRAPH_ACTION_FIT)} <kbd class={styles.kbd}>{t(I18N_KEYS.GRAPH_FIT_KEY)}</kbd>
      </Button>
      <NavigationHint />
    </div>
  );
}
