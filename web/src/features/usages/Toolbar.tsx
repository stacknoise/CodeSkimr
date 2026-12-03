import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { BareButton, Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { CERTAINTIES, DEPTH_ALL, ROLE, WAYS } from "./consts";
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
import type { CertaintyCounts } from "./hits";
import styles from "./Toolbar.module.css";

function Directions() {
  return (
    <div class={styles.group} role={ROLE.group} aria-label={t(I18N_KEYS.USAGES_DIRECTION_LABEL)}>
      <For each={WAYS}>
        {(way) => (
          <BareButton
            class={cx(direction() === way.id && styles.on)}
            aria-pressed={direction() === way.id}
            onClick={() => setDirection(way.id)}
          >
            {t(way.label)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The choice between all hits, the verified ones and the presumed ones (ADR 0169), with the
 * number of hits each choice shows. */
function Certainty(props: { counts: CertaintyCounts }) {
  return (
    <div class={styles.group} role={ROLE.group} aria-label={t(I18N_KEYS.USAGES_CERTAINTY_LABEL)}>
      <For each={CERTAINTIES}>
        {(choice) => (
          <BareButton
            class={cx(certaintyChoice() === choice.id && styles.on)}
            aria-pressed={certaintyChoice() === choice.id}
            onClick={() => {
              setCertaintyChoice(choice.id);
              setSelectedHit(NO_HIT);
            }}
          >
            {t(choice.label, { count: props.counts[choice.id] })}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The toolbar of screen 6: the way back, direction, depth, tests and the key hint (mock 6). */
export function Toolbar(props: { onBack: () => void; counts: CertaintyCounts }) {
  return (
    <div class={styles.bar}>
      <div class={styles.group}>
        <Button onClick={props.onBack}>{t(I18N_KEYS.USAGES_BACK)}</Button>
      </div>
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
      <label class={styles.field}>
        <input
          type="checkbox"
          checked={testsShown()}
          onChange={(event) => setTestsShown(event.currentTarget.checked)}
        />
        {t(I18N_KEYS.USAGES_SHOW_TESTS)}
      </label>
      <span class={styles.hint}>{t(I18N_KEYS.USAGES_HINT_OPEN)}</span>
    </div>
  );
}
