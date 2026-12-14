import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { SequenceLink } from "./SequenceLink";
import { isPresumed, shortName } from "./layout";
import type { CallOut } from "./types";
import styles from "./Sequence.module.css";

/** The label and value rows of a selected call. */
function CallFacts(props: { call: CallOut }) {
  const presumed = () => props.call.candidates.length > 0 || isPresumed(props.call);
  return (
    <Facts
      items={[
        {
          label: t(I18N_KEYS.SEQUENCE_PANEL_CALL),
          value: (
            <SequenceLink place={props.call.callee}>
              {shortName(props.call.callee.qualified_name)}
            </SequenceLink>
          ),
        },
        {
          label: t(I18N_KEYS.SEQUENCE_PANEL_PATH),
          value: props.call.callee.qualified_name,
        },
        {
          label: t(I18N_KEYS.SEQUENCE_PANEL_PLACE),
          value: `${props.call.path}:${props.call.line}`,
        },
        {
          label: t(I18N_KEYS.SEQUENCE_PANEL_CHECK),
          value: (
            <Pill tone={presumed() ? TONE.warn : TONE.good}>
              {t(presumed() ? I18N_KEYS.SEQUENCE_PRESUMED : I18N_KEYS.SEQUENCE_CHECKED)}
            </Pill>
          ),
        },
      ]}
    />
  );
}

/** The possible targets of a presumed call, each a jump to the explorer. */
function Targets(props: { call: CallOut }) {
  return (
    <Show when={props.call.candidates.length > 0}>
      <h3 class={styles.panelHead}>
        {t(I18N_KEYS.SEQUENCE_PANEL_TARGETS, { count: props.call.candidates.length })}
      </h3>
      <ul class={styles.targets}>
        <For each={props.call.candidates}>
          {(target) => (
            <li>
              <SequenceLink place={target}>{shortName(target.qualified_name)}</SequenceLink>
            </li>
          )}
        </For>
      </ul>
      <p class={styles.note}>{t(I18N_KEYS.SEQUENCE_PANEL_NOTE)}</p>
    </Show>
  );
}

/** What the selected call is: where, how sure, and for a presumed one its possible targets. */
export function CallPanel(props: { call: CallOut | null; total: number; hint?: string }) {
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.SEQUENCE_PANEL_TITLE)}>
      <Show
        when={props.call}
        fallback={<p class={styles.note}>{props.hint ?? t(I18N_KEYS.SEQUENCE_PANEL_HINT)}</p>}
      >
        {(call) => (
          <>
            <div class={styles.kind}>
              {t(I18N_KEYS.SEQUENCE_PANEL_KIND, { number: call().number, total: props.total })}
            </div>
            <CallFacts call={call()} />
            <Targets call={call()} />
          </>
        )}
      </Show>
    </section>
  );
}
