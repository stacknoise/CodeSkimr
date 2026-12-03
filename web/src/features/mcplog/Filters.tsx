import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Select } from "../../shared/ui/Select";
import { ALL, SEARCH_ID } from "./consts";
import { distinct } from "./filter";
import { mcpLive, setMcpLive } from "./store";
import type { McpCall, McpFilter } from "./types";
import styles from "./McpLogScreen.module.css";

/** One dropdown of the filter: "All" first, the values alphabetically by the text that is read. */
function Choice(props: {
  label: string;
  value: string;
  options: readonly { value: string; text: string }[];
  onChange: (value: string) => void;
}) {
  return (
    <label class={styles.choice}>
      <span>{props.label}</span>
      <Select value={props.value} onChange={(event) => props.onChange(event.currentTarget.value)}>
        <option value={ALL}>{t(I18N_KEYS.MCP_LOG_FILTER_ALL)}</option>
        <For each={sortedOptions(props.options, (option) => option.text)}>
          {(option) => <option value={option.value}>{option.text}</option>}
        </For>
      </Select>
    </label>
  );
}

/** The checkboxes "errors only" and "live" and the search field. */
function TextFilters(props: { filter: McpFilter; set: (part: Partial<McpFilter>) => void }) {
  return (
    <>
      <label class={styles.check}>
        <input
          type="checkbox"
          checked={props.filter.errorsOnly}
          onChange={(event) => props.set({ errorsOnly: event.currentTarget.checked })}
        />
        <span>{t(I18N_KEYS.MCP_LOG_FILTER_ERRORS)}</span>
      </label>
      <label class={styles.check} title={t(I18N_KEYS.MCP_LOG_LIVE_HINT)}>
        <input
          type="checkbox"
          checked={mcpLive()}
          onChange={(event) => setMcpLive(event.currentTarget.checked)}
        />
        <span>{t(mcpLive() ? I18N_KEYS.MCP_LOG_LIVE : I18N_KEYS.MCP_LOG_PAUSED)}</span>
      </label>
      <input
        id={SEARCH_ID}
        type="search"
        class={styles.search}
        placeholder={t(I18N_KEYS.MCP_LOG_FILTER_SEARCH)}
        aria-label={t(I18N_KEYS.MCP_LOG_FILTER_SEARCH)}
        value={props.filter.search}
        onInput={(event) => props.set({ search: event.currentTarget.value })}
      />
    </>
  );
}

/** The same text as value and as words. */
const plain = (text: string) => ({ value: text, text });

/** The filter above the table: client, tool, project, errors only and a search. The choices are
 * the values that the loaded calls have. */
export function Filters(props: {
  calls: readonly McpCall[];
  filter: McpFilter;
  projectName: (id: number) => string;
  onChange: (next: McpFilter) => void;
}) {
  const set = (part: Partial<McpFilter>) => props.onChange({ ...props.filter, ...part });
  const projects = () =>
    distinct(
      props.calls.filter((call) => call.project !== null),
      (call) => String(call.project),
    ).map((id) => ({ value: id, text: props.projectName(Number(id)) }));
  return (
    <div class={styles.filters}>
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_CLIENT)}
        value={props.filter.client}
        options={distinct(props.calls, (call) => call.client).map(plain)}
        onChange={(client) => set({ client })}
      />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_TOOL)}
        value={props.filter.tool}
        options={distinct(props.calls, (call) => call.tool).map(plain)}
        onChange={(tool) => set({ tool })}
      />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_PROJECT)}
        value={props.filter.project}
        options={projects()}
        onChange={(project) => set({ project })}
      />
      <TextFilters filter={props.filter} set={set} />
    </div>
  );
}
