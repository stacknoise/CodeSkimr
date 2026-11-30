import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { SETTINGS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { pollUnanswered } from "../../shared/api/poll";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { clearJump, jumpMissing, showInExplorer } from "../change/jump";
import { clock, count, size } from "../projects/format";
import { projects } from "../projects/projects";
import { SETTINGS_TAB } from "../settings/consts";
import { showSettingsTab } from "../settings/tab";
import {
  COLUMN,
  COLUMN_LABELS,
  COLUMNS,
  DEFAULT_SORT,
  MCP_LOG_TABLE_KEY,
  NUMBER_COLUMNS,
  POLL_MS,
} from "./consts";
import { Detail } from "./Detail";
import { Filters } from "./Filters";
import { passes, sortCalls } from "./filter";
import {
  clearMcpLog,
  exportMcpCalls,
  loadMcpLog,
  loadMcpSettings,
  mcpCalls,
  mcpFailure,
  mcpLive,
  mcpLoaded,
  mcpSettings,
  NO_FILTER,
  setMcpLive,
} from "./store";
import type { McpCall, McpFilter } from "./types";
import styles from "./McpLogScreen.module.css";

const columns = createTableColumns(MCP_LOG_TABLE_KEY, COLUMNS);
const [sort, setSort] = createSignal<SortState | null>(DEFAULT_SORT);
const [filter, setFilter] = createSignal<McpFilter>(NO_FILTER);
const [selected, setSelected] = createSignal<number | null>(null);

/** Forgets the filter, the sort and the choice of a call (the tests of the screen). */
export function resetMcpScreen(): void {
  setFilter(NO_FILTER);
  setSort(DEFAULT_SORT);
  setSelected(null);
}

/** The name of a project as the list of projects knows it; an id that is gone stays a number. */
const projectName = (id: number): string =>
  projects().find((row) => row.id === id)?.name ?? String(id);

/** The head row of the table of calls. */
function Heads() {
  return (
    <thead>
      <tr>
        <For each={COLUMNS}>
          {(column) => (
            <SortHead
              columns={columns}
              id={column}
              label={t(COLUMN_LABELS[column])}
              sort={sort()}
              numeric={NUMBER_COLUMNS.includes(column)}
              onSort={setSort}
            />
          )}
        </For>
      </tr>
    </thead>
  );
}

/** The symbol of a call as the one link that leads to the explorer (UI principle: only the name
 * leads there). It is off without a project or a symbol, and says why. */
function SymbolCell(props: { call: McpCall }) {
  const project = () => props.call.project;
  return (
    <Show when={props.call.symbol}>
      {(symbol) => (
        <button
          type="button"
          class={styles.nameLink}
          disabled={project() === null}
          title={t(I18N_KEYS.MCP_LOG_SYMBOL_HINT)}
          onClick={(event) => {
            event.stopPropagation();
            const id = project();
            if (id !== null) void showInExplorer(id, symbol(), "");
          }}
        >
          {symbol()}
        </button>
      )}
    </Show>
  );
}

/** The result of a call: "ok", or the code of its failure with the words of the code. */
function Status(props: { call: McpCall }) {
  return (
    <Show
      when={props.call.code}
      fallback={<span class={styles.muted}>{t(I18N_KEYS.MCP_LOG_OK)}</span>}
    >
      {(code) => (
        <Pill tone={TONE.bad} compact title={errorText(code() as ErrorCode)}>
          {code()}
        </Pill>
      )}
    </Show>
  );
}

/** One row of the table; pressing it opens the detail panel. */
function Row(props: { call: McpCall }) {
  const language = () => currentLanguage();
  return (
    <tr
      class={selected() === props.call.id ? styles.selected : undefined}
      aria-selected={selected() === props.call.id}
      onClick={() => setSelected(props.call.id)}
    >
      <td class={styles.mono}>{clock(props.call.at_ms, language())}</td>
      <td title={props.call.client}>{props.call.client}</td>
      <td class={styles.mono}>{props.call.tool}</td>
      <td>{props.call.project === null ? "" : projectName(props.call.project)}</td>
      <td class={styles.mono} title={props.call.symbol ?? undefined}>
        <SymbolCell call={props.call} />
      </td>
      <td class={styles.num}>
        {t(I18N_KEYS.MCP_LOG_MS, { value: count(props.call.duration_ms, language()) })}
      </td>
      <td class={styles.num}>{size(props.call.response_bytes, language())}</td>
      <td class={styles.num}>
        {props.call.result_count === null ? "" : count(props.call.result_count, language())}
      </td>
      <td>
        <Status call={props.call} />
      </td>
    </tr>
  );
}

/** The table of the calls that pass the filter. */
function Table(props: { shown: readonly McpCall[] }) {
  return (
    <div class={styles.wrap}>
      <table
        class={styles.table}
        style={columns.style()}
        aria-label={t(I18N_KEYS.MCP_LOG_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <Heads />
        <tbody>
          <For each={sortCalls(props.shown, currentLanguage(), sort())}>
            {(call) => <Row call={call} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The button that empties the log. It asks first, in the same place. */
function ClearButton() {
  const [asking, setAsking] = createSignal(false);
  return (
    <Show
      when={asking()}
      fallback={
        <button
          type="button"
          class={styles.secondary}
          disabled={mcpCalls().length === 0}
          title={t(I18N_KEYS.MCP_LOG_CLEAR_HINT)}
          onClick={() => setAsking(true)}
        >
          {t(I18N_KEYS.MCP_LOG_CLEAR)}
        </button>
      }
    >
      <span role="alert">{t(I18N_KEYS.MCP_LOG_CLEAR_CONFIRM, { count: mcpCalls().length })}</span>
      <button
        type="button"
        class={styles.primary}
        onClick={() => {
          setAsking(false);
          void clearMcpLog();
        }}
      >
        {t(I18N_KEYS.MCP_LOG_CLEAR_YES)}
      </button>
      <button type="button" class={styles.secondary} onClick={() => setAsking(false)}>
        {t(I18N_KEYS.MCP_LOG_CLEAR_NO)}
      </button>
    </Show>
  );
}

/** Live reading, export and emptying of the log. */
function Actions(props: { shown: readonly McpCall[] }) {
  return (
    <div class={styles.toolbar}>
      <label class={styles.check} title={t(I18N_KEYS.MCP_LOG_LIVE_HINT)}>
        <input
          type="checkbox"
          checked={mcpLive()}
          onChange={(event) => setMcpLive(event.currentTarget.checked)}
        />
        <span>{t(mcpLive() ? I18N_KEYS.MCP_LOG_LIVE : I18N_KEYS.MCP_LOG_PAUSED)}</span>
      </label>
      <span class={styles.spacer} />
      <button
        type="button"
        class={styles.secondary}
        disabled={props.shown.length === 0}
        title={t(I18N_KEYS.MCP_LOG_EXPORT_HINT)}
        onClick={() => exportMcpCalls(props.shown)}
      >
        {t(I18N_KEYS.MCP_LOG_EXPORT)}
      </button>
      <ClearButton />
    </div>
  );
}

/** The notice that MCP is off, with the way to the switch. */
function OffNotice() {
  return (
    <Show when={mcpSettings()?.enabled === false}>
      <div class={styles.alert} role="status">
        {t(I18N_KEYS.MCP_LOG_OFF)}{" "}
        <button
          type="button"
          class={styles.small}
          onClick={() => {
            showSettingsTab(SETTINGS_TAB.mcp);
            navigate(SETTINGS_ROUTE.path);
          }}
        >
          {t(I18N_KEYS.MCP_LOG_OFF_ACTION)}
        </button>
      </div>
    </Show>
  );
}

/** The table, the count of what is shown and the detail panel of the selected call. */
function Body() {
  const shown = () => mcpCalls().filter((call) => passes(call, filter()));
  const chosen = () => mcpCalls().find((call) => call.id === selected());
  return (
    <>
      <Filters
        calls={mcpCalls()}
        filter={filter()}
        projectName={projectName}
        onChange={setFilter}
      />
      <Actions shown={shown()} />
      <p class={styles.note}>
        {t(I18N_KEYS.MCP_LOG_SHOWN, { shown: shown().length, total: mcpCalls().length })}
      </p>
      <Show when={jumpMissing()}>
        <p class={styles.note} role="status" onClick={clearJump}>
          {t(I18N_KEYS.MCP_LOG_SYMBOL_GONE)}
        </p>
      </Show>
      <div class={styles.split}>
        <Show
          when={shown().length > 0}
          fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_LOG_NONE_MATCH)}</p>}
        >
          <Table shown={shown()} />
        </Show>
        <Show when={chosen()}>
          {(call) => <Detail call={call()} onClose={() => setSelected(null)} />}
        </Show>
      </div>
    </>
  );
}

/** The screen "MCP log": every call of an agent through MCP, as a table with a detail panel
 * (ADR 0131). The log is read again every two seconds while "Live" is on. */
export function McpLogScreen() {
  onMount(() => {
    void loadMcpLog();
    void loadMcpSettings();
    const stop = pollUnanswered(async (signal) => {
      if (mcpLive()) {
        await loadMcpLog(signal);
        await loadMcpSettings();
      }
    }, POLL_MS);
    onCleanup(stop);
  });
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.MCP_LOG_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.MCP_LOG_SUBTITLE)}</p>
      </header>
      <OffNotice />
      <Show when={mcpFailure()}>
        {(failure) => (
          <div class={styles.alert} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_LOG_FAILED)
              : errorText(failure().code as ErrorCode)}
          </div>
        )}
      </Show>
      <Show
        when={mcpLoaded() && mcpCalls().length === 0 && mcpFailure() === null}
        fallback={<Body />}
      >
        <p class={styles.note}>{t(I18N_KEYS.MCP_LOG_EMPTY)}</p>
      </Show>
    </>
  );
}
