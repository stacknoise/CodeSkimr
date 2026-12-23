import { For, type JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Select } from "../../shared/ui/Select";
import { ALL, SEARCH_ID } from "./consts";
import { mcpLive, setMcpLive } from "./store";
import { splitClient } from "./names";
import type { McpChoices, McpFilter } from "./types";
import styles from "./McpLogScreen.module.css";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { TextInput } from "../../shared/ui/TextInput";

/** One dropdown of the filter: "All" first, the values alphabetically by the text that is read. */
export function Choice(props: {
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
      <ToggleSwitch
        class={styles.check}
        checked={props.filter.errorsOnly}
        onChange={(errorsOnly) => props.set({ errorsOnly })}
      >
        {t(I18N_KEYS.MCP_LOG_FILTER_ERRORS)}
      </ToggleSwitch>
      <ToggleSwitch
        class={styles.check}
        title={t(I18N_KEYS.MCP_LOG_LIVE_HINT)}
        checked={mcpLive()}
        onChange={setMcpLive}
      >
        {t(mcpLive() ? I18N_KEYS.MCP_LOG_LIVE : I18N_KEYS.MCP_LOG_PAUSED)}
      </ToggleSwitch>
      <TextInput
        id={SEARCH_ID}
        type="search"
        placeholder={t(I18N_KEYS.MCP_LOG_FILTER_SEARCH)}
        aria-label={t(I18N_KEYS.MCP_LOG_FILTER_SEARCH)}
        value={props.filter.search}
        onInput={(event) => props.set({ search: event.currentTarget.value })}
      />
    </>
  );
}

/** The distinct non-empty values of one part of the clients of the log, as choices. */
function distinct(clients: readonly string[], part: (client: string) => string) {
  return [...new Set(clients.map(part))].filter((text) => text !== "").map(plain);
}

/** The dropdown of the client names and the one of the versions, each a filter of its own. */
function ClientChoices(props: {
  clients: readonly string[];
  filter: McpFilter;
  set: (part: Partial<McpFilter>) => void;
}) {
  return (
    <>
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_CLIENT)}
        value={props.filter.client}
        options={distinct(props.clients, (client) => splitClient(client).name)}
        onChange={(client) => props.set({ client })}
      />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_VERSION)}
        value={props.filter.version}
        options={distinct(props.clients, (client) => splitClient(client).version)}
        onChange={(version) => props.set({ version })}
      />
    </>
  );
}

/** The same text as value and as words. */
const plain = (text: string) => ({ value: text, text });

/** The filter above the table: client, tool, project, errors only and a search. The choices are
 * the values that the whole log has. */
export function Filters(props: {
  choices: McpChoices;
  filter: McpFilter;
  projectName: (id: number) => string;
  onChange: (next: McpFilter) => void;
  /** What stands at the right end of the same row, so that no row of its own is left empty. */
  children?: JSX.Element;
}) {
  const set = (part: Partial<McpFilter>) => props.onChange({ ...props.filter, ...part });
  const projects = () =>
    props.choices.projects.map((id) => ({ value: String(id), text: props.projectName(id) }));
  return (
    <div class={styles.filters}>
      <ClientChoices clients={props.choices.clients} filter={props.filter} set={set} />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_TOOL)}
        value={props.filter.tool}
        options={props.choices.tools.map(plain)}
        onChange={(tool) => set({ tool })}
      />
      <Choice
        label={t(I18N_KEYS.MCP_LOG_FILTER_PROJECT)}
        value={props.filter.project}
        options={projects()}
        onChange={(project) => set({ project })}
      />
      <TextFilters filter={props.filter} set={set} />
      {props.children}
    </div>
  );
}
