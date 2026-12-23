import { createEffect, type JSX, on, onCleanup, onMount, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { pollUnanswered } from "../../shared/api/poll";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Facts, type FactItem } from "../../shared/ui/Facts";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { count, size } from "../projects/format";
import { NAME_SEPARATOR, PER_MILLE_PER_PERCENT, PERCENT_DECIMALS, POLL_MS } from "./consts";
import { Choice } from "./Filters";
import { mcpChoices, mcpLive } from "./store";
import type { McpStats } from "./types";
import { loadMcpUsage, mcpUsage, mcpUsageFailure, setUsageFilter, usageFilter } from "./usageStore";
import { SESSIONS_TABLE, TOOLS_TABLE, UsageTable } from "./UsageTables";
import styles from "./McpLogScreen.module.css";
import usage from "./Usage.module.css";

/** The share of failed calls as "3.2", in the notation of the language. */
function percentText(perMille: number, language: string): string {
  return new Intl.NumberFormat(language, {
    minimumFractionDigits: PERCENT_DECIMALS,
    maximumFractionDigits: PERCENT_DECIMALS,
  }).format(perMille / PER_MILLE_PER_PERCENT);
}

/** The rough figures of the whole log as label and value rows. */
function factsOf(stats: McpStats, language: string): FactItem[] {
  return [
    { label: t(I18N_KEYS.MCP_USAGE_FACT_CALLS), value: count(stats.calls, language) },
    { label: t(I18N_KEYS.MCP_USAGE_FACT_SESSIONS), value: count(stats.sessions_total, language) },
    {
      label: t(I18N_KEYS.MCP_USAGE_FACT_MEDIAN),
      value: count(stats.median_calls_per_session, language),
    },
    {
      label: t(I18N_KEYS.MCP_USAGE_FACT_ERRORS),
      value: t(I18N_KEYS.MCP_USAGE_ERRORS_VALUE, {
        errors: count(stats.errors, language),
        percent: percentText(stats.error_per_mille, language),
      }),
    },
    {
      label: t(I18N_KEYS.MCP_USAGE_FACT_ANSWERS),
      value: t(I18N_KEYS.MCP_USAGE_ANSWERS_VALUE, {
        size: size(stats.response_bytes, language),
        tokens: count(stats.approx_tokens, language),
      }),
    },
    {
      label: t(I18N_KEYS.MCP_USAGE_FACT_LIST),
      value: t(I18N_KEYS.MCP_USAGE_LIST_VALUE, {
        offered: count(stats.tools_offered, language),
        size: size(stats.tool_list_bytes, language),
        tokens: count(stats.tool_list_approx_tokens, language),
      }),
    },
  ];
}

/** A box of the tab: the title (and a grey detail beside it) over what the box holds, as the cards
 * of the statistics are built. */
function Card(props: { title: string; detail?: string; children: JSX.Element }) {
  return (
    <section class={usage.card}>
      <div class={usage.cardHead}>
        <h2>{props.title}</h2>
        <Show when={props.detail}>
          <span class={usage.cardDetail}>{props.detail}</span>
        </Show>
      </div>
      {props.children}
    </section>
  );
}

/** The tools of the server that no call used. */
function NeverCalled(props: { names: readonly string[] }) {
  return (
    <Card title={t(I18N_KEYS.MCP_USAGE_NEVER_TITLE)}>
      <p class={usage.never}>
        {props.names.length === 0
          ? t(I18N_KEYS.MCP_USAGE_NEVER_NONE)
          : props.names.join(NAME_SEPARATOR)}
      </p>
    </Card>
  );
}

/** The figures, the tools, the tools nobody called and the newest sessions, each in a box. */
function Report(props: { stats: McpStats }) {
  const language = () => currentLanguage();
  return (
    <div class={usage.cards}>
      <Card title={t(I18N_KEYS.MCP_USAGE_FACTS_TITLE)}>
        <Facts items={factsOf(props.stats, language())} />
      </Card>
      <Card title={t(I18N_KEYS.MCP_USAGE_TOOLS_TITLE)}>
        <UsageTable spec={TOOLS_TABLE} rows={props.stats.tools} />
      </Card>
      <NeverCalled names={props.stats.never_called} />
      <Card
        title={t(I18N_KEYS.MCP_USAGE_SESSIONS_TITLE)}
        detail={t(I18N_KEYS.MCP_USAGE_SESSIONS_NOTE, {
          shown: props.stats.sessions.length,
          total: props.stats.sessions_total,
        })}
      >
        <UsageTable spec={SESSIONS_TABLE} rows={props.stats.sessions} />
      </Card>
    </div>
  );
}

/** The filter of the usage: client, tool and errors only. */
function UsageFilters() {
  const set = (part: Partial<ReturnType<typeof usageFilter>>) =>
    setUsageFilter({ ...usageFilter(), ...part });
  return (
    <div class={styles.filters}>
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_CLIENT)}
        value={usageFilter().client}
        options={mcpChoices().clients.map((name) => ({ value: name, text: name }))}
        onChange={(client) => set({ client })}
      />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_TOOL)}
        value={usageFilter().tool}
        options={mcpChoices().tools.map((name) => ({ value: name, text: name }))}
        onChange={(tool) => set({ tool })}
      />
      <ToggleSwitch
        class={styles.check}
        checked={usageFilter().errorsOnly}
        onChange={(errorsOnly) => set({ errorsOnly })}
      >
        {t(I18N_KEYS.MCP_LOG_FILTER_ERRORS)}
      </ToggleSwitch>
    </div>
  );
}

/** Reads the figures when the tab opens, again when the filter changes, and while "Live" is on. */
function useUsageReading() {
  createEffect(on(usageFilter, () => void loadMcpUsage(), { defer: true }));
  onMount(() => {
    void loadMcpUsage();
    const stop = pollUnanswered(async (signal) => {
      if (mcpLive()) {
        await loadMcpUsage(signal);
      }
    }, POLL_MS);
    onCleanup(stop);
  });
}

/** The tab "Usage" of the MCP log: what agents do with the tools, added up from the calls
 * (ADR 0239). */
export function Usage() {
  useUsageReading();
  return (
    <>
      <p class={styles.note}>{t(I18N_KEYS.MCP_USAGE_INTRO)}</p>
      <UsageFilters />
      <Show when={mcpUsageFailure()}>
        {(failure) => (
          <div class={styles.alert} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_USAGE_FAILED)
              : errorText(failure().code as ErrorCode)}
          </div>
        )}
      </Show>
      <Show when={mcpUsage()}>
        {(stats) => (
          <Show
            when={stats().calls > 0}
            fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_USAGE_EMPTY)}</p>}
          >
            <Report stats={stats()} />
          </Show>
        )}
      </Show>
    </>
  );
}
