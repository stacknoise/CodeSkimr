import { For, Show } from "solid-js";
import { onExportPage } from "../../shared/ui/exportPage";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { DEPTH_ALL, WAYS } from "./consts";
import {
  certaintyChoice,
  direction,
  setCertaintyChoice,
  setDirection,
  setSelectedHit,
  setTestsShown,
  setWalkDepth,
  testsShown,
  depthChoices,
  walkDepth,
} from "./usages";
import { NO_HIT } from "./consts";
import { CertaintyFilter } from "../../shared/certainty/CertaintyFilter";
import type { CertaintyCounts } from "../../shared/certainty/filter";
import styles from "./Toolbar.module.css";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";

function Directions() {
  return (
    <ToggleGroup
      label={t(I18N_KEYS.USAGES_DIRECTION_LABEL)}
      options={WAYS.map((way) => ({ id: way.id, text: t(way.label) }))}
      value={direction()}
      onChange={setDirection}
    />
  );
}

/** The certainty filter of the list; a new choice clears the selected hit. */
function Certainty(props: { counts: CertaintyCounts }) {
  return (
    <CertaintyFilter
      counts={props.counts}
      value={certaintyChoice()}
      onChange={(choice) => {
        setCertaintyChoice(choice);
        setSelectedHit(NO_HIT);
      }}
    />
  );
}

/** The toolbar of screen 6: the way back, direction, depth, tests and the key hint (mock 6). */
export function Toolbar(props: { onBack: () => void; counts: CertaintyCounts }) {
  return (
    <div class={styles.bar}>
      <Button onClick={props.onBack}>{t(I18N_KEYS.USAGES_BACK)}</Button>
      <Directions />
      <Certainty counts={props.counts} />
      <Show when={depthChoices().length > 1}>
        <label class={styles.field}>
          {t(I18N_KEYS.USAGES_DEPTH)}
          {/* dropdown-order: the depths are numbers in ascending order, "all" last */}
          <Select
            value={walkDepth()}
            onChange={(event) => setWalkDepth(Number(event.currentTarget.value))}
          >
            <For each={depthChoices()}>
              {(depth) => (
                <option value={depth} selected={depth === walkDepth()}>
                  {depth === DEPTH_ALL ? t(I18N_KEYS.USAGES_DEPTH_ALL) : depth}
                </option>
              )}
            </For>
          </Select>
        </label>
      </Show>
      <ToggleSwitch class={styles.field} checked={testsShown()} onChange={setTestsShown}>
        {t(I18N_KEYS.USAGES_SHOW_TESTS)}
      </ToggleSwitch>
      <Show when={!onExportPage()}>
        <span class={styles.hint}>{t(I18N_KEYS.USAGES_HINT_OPEN)}</span>
      </Show>
    </div>
  );
}
