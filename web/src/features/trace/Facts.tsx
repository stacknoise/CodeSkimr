import { Show, type JSX } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { ago } from "../projects/format";
import type { FrameContext } from "./context";
import { frameAuthor, frameContext } from "./trace";
import styles from "./TraceScreen.module.css";

/** One row of the facts about the symbol: a label and what is known. */
function Fact(props: { label: string; children: JSX.Element }) {
  return (
    <>
      <dt class={styles.factLabel}>{props.label}</dt>
      <dd class={styles.factValue}>{props.children}</dd>
    </>
  );
}

function Callers(props: { callers: NonNullable<FrameContext["callers"]> }) {
  return (
    <Fact label={t(I18N_KEYS.TRACE_FACT_CALLERS)}>
      <Show when={props.callers.first} fallback={t(I18N_KEYS.TRACE_FACT_NO_CALLERS)}>
        {(first) => (
          <>
            <ExplorerLink place={first()}>{first().qualified_name}</ExplorerLink>
            <Show when={props.callers.total > 1}>
              {t(I18N_KEYS.TRACE_FACT_MORE_CALLERS, { count: props.callers.total - 1 })}
            </Show>
          </>
        )}
      </Show>
    </Fact>
  );
}

function Tests(props: { count: number }) {
  return (
    <Fact label={t(I18N_KEYS.TRACE_FACT_TESTS)}>
      {props.count === 0
        ? t(I18N_KEYS.TRACE_FACT_NO_TESTS)
        : t(I18N_KEYS.TRACE_FACT_TESTS_COUNT, { count: props.count })}
    </Fact>
  );
}

function Changed(props: { when: number }) {
  return (
    <Fact label={t(I18N_KEYS.TRACE_FACT_CHANGED)}>
      {ago(props.when, Date.now(), currentLanguage())}
      <Show when={frameAuthor()}>{(who) => t(I18N_KEYS.TRACE_FACT_BY, { who: who() })}</Show>
    </Fact>
  );
}

function Rows(props: { facts: FrameContext }) {
  return (
    <>
      <Show when={props.facts.layer}>
        {(layer) => (
          <Fact label={t(I18N_KEYS.TRACE_FACT_LAYER)}>
            <Pill tone={TONE.good}>{layer()}</Pill>
          </Fact>
        )}
      </Show>
      <Show when={props.facts.callers}>{(callers) => <Callers callers={callers()} />}</Show>
      <Show when={props.facts.tests}>{(count) => <Tests count={count()} />}</Show>
      <Show when={props.facts.tests === 0}>
        <Tests count={0} />
      </Show>
      <Show when={props.facts.changed}>{(when) => <Changed when={when()} />}</Show>
    </>
  );
}

/** The layer, the callers, the tests and the last change of the symbol (mock 155a), from the scan
 * and the history. A row whose command failed is left out. */
export function Facts() {
  return (
    <Show when={frameContext()}>
      {(facts) => (
        <dl class={styles.facts}>
          <Rows facts={facts()} />
        </dl>
      )}
    </Show>
  );
}
