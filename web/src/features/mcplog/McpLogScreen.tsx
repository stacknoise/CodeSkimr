import { createEffect, createSignal, For, on, onCleanup, onMount, Show } from "solid-js";
import { SETTINGS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { pollUnanswered } from "../../shared/api/poll";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { TabBar } from "../../shared/ui/TabBar";
import { clearJump, jumpMissing, showInExplorer } from "../change/jump";
import { count, size, stamp } from "../projects/format";
import { projectName, splitClient } from "./names";
import { SETTINGS_TAB } from "../settings/consts";
import { showSettingsTab } from "../settings/tab";
import { Button, LinkButton, PrimaryButton } from "../../shared/ui/Button";
import {
  COLUMN_HEADS,
  COLUMNS,
  DEFAULT_SORT,
  MCP_LOG_TABLE_KEY,
  POLL_MS,
  VIEW,
  VIEW_TAB_PREFIX,
  type View,
} from "./consts";
import { Detail } from "./Detail";
import { Usage } from "./Usage";
import { Filters } from "./Filters";
import {
  clearMcpLog,
  exportMcpCalls,
  loadMcpLog,
  loadMcpSettings,
  mcpCalls,
  mcpChoices,
  mcpFailure,
  mcpFilter,
  mcpLive,
  mcpLoaded,
  mcpMatching,
  mcpSettings,
  mcpSort,
  NO_FILTER,
  setMcpFilter,
  setMcpSort,
} from "./store";
import type { McpCall } from "./types";
import styles from "./McpLogScreen.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(MCP_LOG_TABLE_KEY, COLUMNS);
/** The call whose dialog is open. The call itself is kept, not looked up in the list again, so the
 * dialog stays while the live reading pushes the call out of the list. */
const [selected, setSelected] = createSignal<McpCall | null>(null);

/** Forgets the filter, the sort and the choice of a call (the tests of the screen). */
export function resetMcpScreen(): void {
  setMcpFilter(NO_FILTER);
  setMcpSort(DEFAULT_SORT);
  setSelected(null);
}

/** The head row of the table of calls. */
function Heads() {
  return (
    <thead>
      <SortHeads columns={columns} heads={COLUMN_HEADS} sort={mcpSort()} onSort={setMcpSort} />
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
        <LinkButton
          disabled={project() === null}
          title={t(
            project() === null
              ? I18N_KEYS.MCP_LOG_SYMBOL_NO_PROJECT
              : I18N_KEYS.MCP_LOG_SYMBOL_HINT,
          )}
          onClick={(event) => {
            event.stopPropagation();
            const id = project();
            if (id !== null) void showInExplorer(id, symbol(), "");
          }}
        >
          {symbol()}
        </LinkButton>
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

/** The tool of a call as the one link that opens the dialog of the call. */
function ToolCell(props: { call: McpCall }) {
  return <LinkButton onClick={() => setSelected(props.call)}>{props.call.tool}</LinkButton>;
}

/** One row of the table; the tool in it opens the dialog of the call. */
function Row(props: { call: McpCall }) {
  const language = () => currentLanguage();
  return (
    <tr>
      <td class={styles.mono}>{stamp(props.call.at_ms, language())}</td>
      <td title={props.call.client}>{splitClient(props.call.client).name}</td>
      <td>{splitClient(props.call.client).version}</td>
      <td class={styles.mono}>
        <ToolCell call={props.call} />
      </td>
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
        {...columns.attrs()}
        aria-label={t(I18N_KEYS.MCP_LOG_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <Heads />
        <tbody>
          <For each={props.shown}>{(call) => <Row call={call} />}</For>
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
        <Button
          disabled={mcpCalls().length === 0}
          title={t(I18N_KEYS.MCP_LOG_CLEAR_HINT)}
          onClick={() => setAsking(true)}
        >
          {t(I18N_KEYS.MCP_LOG_CLEAR)}
        </Button>
      }
    >
      <span role="alert">{t(I18N_KEYS.MCP_LOG_CLEAR_CONFIRM, { count: mcpCalls().length })}</span>
      <PrimaryButton
        onClick={() => {
          setAsking(false);
          void clearMcpLog();
        }}
      >
        {t(I18N_KEYS.MCP_LOG_CLEAR_YES)}
      </PrimaryButton>
      <Button onClick={() => setAsking(false)}>{t(I18N_KEYS.MCP_LOG_CLEAR_NO)}</Button>
    </Show>
  );
}

/** Live reading, export and emptying of the log. */
function Actions(props: { shown: readonly McpCall[] }) {
  return (
    <div class={styles.toolbar}>
      <span class={styles.spacer} />
      <Button
        disabled={props.shown.length === 0}
        title={t(I18N_KEYS.MCP_LOG_EXPORT_HINT)}
        onClick={() => exportMcpCalls(props.shown)}
      >
        {t(I18N_KEYS.MCP_LOG_EXPORT)}
      </Button>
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
        <Button
          small
          onClick={() => {
            showSettingsTab(SETTINGS_TAB.mcp);
            navigate(SETTINGS_ROUTE.path);
          }}
        >
          {t(I18N_KEYS.MCP_LOG_OFF_ACTION)}
        </Button>
      </div>
    </Show>
  );
}

/** The table, the count of what is shown and the dialog of the chosen call. */
function CallsView() {
  const empty = () => mcpLoaded() && mcpChoices().clients.length === 0 && mcpFailure() === null;
  const shown = () => mcpCalls();
  const chosen = selected;
  return (
    <Show when={!empty()} fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_LOG_EMPTY)}</p>}>
      <Filters
        choices={mcpChoices()}
        filter={mcpFilter()}
        projectName={projectName}
        onChange={setMcpFilter}
      />
      <Actions shown={shown()} />
      <p class={styles.note}>
        {t(I18N_KEYS.MCP_LOG_SHOWN, { shown: shown().length, total: mcpMatching() })}
      </p>
      <Show when={jumpMissing()}>
        <p class={styles.note} role="status" onClick={clearJump}>
          {t(I18N_KEYS.MCP_LOG_SYMBOL_GONE)}
        </p>
      </Show>
      <Show
        when={shown().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_LOG_NONE_MATCH)}</p>}
      >
        <Table shown={shown()} />
      </Show>
      <Show when={chosen()}>
        {(call) => <Detail call={call()} onClose={() => setSelected(null)} />}
      </Show>
    </Show>
  );
}

/** The tabs "Calls" and "Usage" and the view that is chosen. */
function Body() {
  const [view, setView] = createSignal<View>(VIEW.calls);
  const tabs = () => [
    { id: VIEW.calls, label: t(I18N_KEYS.MCP_LOG_TAB_CALLS) },
    { id: VIEW.usage, label: t(I18N_KEYS.MCP_LOG_TAB_USAGE) },
  ];
  return (
    <>
      <TabBar
        tabs={tabs()}
        current={view()}
        idPrefix={VIEW_TAB_PREFIX}
        label={t(I18N_KEYS.MCP_LOG_TABS_LABEL)}
        onSelect={setView}
      />
      <Show when={view() === VIEW.calls}>
        <CallsView />
      </Show>
      <Show when={view() === VIEW.usage}>
        <Usage />
      </Show>
    </>
  );
}

/** Reads the log when the screen opens, again when the filter or the sort changes (the server
 * filters and sorts before it cuts, ADR 0205), and every two seconds while "Live" is on. */
function useLogReading() {
  bindSortToAddress(MCP_LOG_TABLE_KEY, mcpSort, setMcpSort, DEFAULT_SORT);
  createEffect(on([mcpFilter, mcpSort], () => void loadMcpLog(), { defer: true }));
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
}

/** The screen "MCP log": every call of an agent through MCP, as a table whose tools open the dialog of a call
 * (ADR 0131). */
export function McpLogScreen() {
  useLogReading();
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
      <Body />
    </>
  );
}
