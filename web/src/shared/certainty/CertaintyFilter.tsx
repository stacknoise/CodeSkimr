import { For, Show } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { BareButton } from "../ui/Button";
import { TONE } from "../ui/consts";
import { cx } from "../ui/cx";
import { Pill } from "../ui/Pill";
import { CERTAINTIES, type Certainty } from "./consts";
import type { CertaintyCounts } from "./filter";
import styles from "./CertaintyFilter.module.css";

/** The choice between all places, the verified ones and the presumed ones, each with the number
 * of places it shows (ADR 0171, Mock 73 B). */
export function CertaintyFilter(props: {
  counts: CertaintyCounts;
  value: Certainty;
  onChange: (choice: Certainty) => void;
}) {
  return (
    <div class={styles.group} role="group" aria-label={t(I18N_KEYS.CERTAINTY_LABEL)}>
      <For each={CERTAINTIES}>
        {(choice) => (
          <BareButton
            class={cx(props.value === choice.id && styles.on)}
            aria-pressed={props.value === choice.id}
            onClick={() => props.onChange(choice.id)}
          >
            {t(choice.label, { count: props.counts[choice.id] })}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The chip that says how much of a list level 2 did not verify; absent if all of it is verified. */
export function PreliminaryChip(props: { counts: CertaintyCounts; title: string }) {
  return (
    <Show when={props.counts.unverified > 0}>
      <Pill tone={TONE.warn} title={props.title}>
        {t(I18N_KEYS.CERTAINTY_PRELIMINARY, {
          unverified: props.counts.unverified,
          total: props.counts.all,
        })}
      </Pill>
    </Show>
  );
}
