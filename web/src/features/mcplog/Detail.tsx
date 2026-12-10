import { Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Code } from "../../shared/code/Code";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { count, size, stamp } from "../projects/format";
import { Button } from "../../shared/ui/Button";
import { JSON_INDENT, JSON_PATH, TRANSPORT_LABELS } from "./consts";
import { panelWidth } from "./layout";
import type { McpCall } from "./types";
import styles from "./McpLogScreen.module.css";

/** The parameters of a call as indented JSON, shown as text only: what an agent wrote is never
 * read as markup. */
function ParamsView(props: { call: McpCall }) {
  const text = () => JSON.stringify(props.call.params, null, JSON_INDENT);
  return (
    <Show
      when={props.call.params !== null && props.call.params !== undefined}
      fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_LOG_DETAIL_PARAMS_NONE)}</p>}
    >
      <pre class={styles.json}>
        <Code path={JSON_PATH} text={text()} />
      </pre>
    </Show>
  );
}

/** One fact of the detail panel. */
function Fact(props: { label: string; value: string }) {
  return (
    <>
      <dt>{props.label}</dt>
      <dd class={styles.mono}>{props.value}</dd>
    </>
  );
}

/** The facts of a call, as a list of name and value. */
function Facts(props: { call: McpCall }) {
  const language = () => currentLanguage();
  const transport = () => {
    const key = TRANSPORT_LABELS[props.call.transport];
    return key === undefined ? props.call.transport : t(key);
  };
  return (
    <dl class={styles.facts}>
      <Fact label={t(I18N_KEYS.MCP_LOG_COL_TIME)} value={stamp(props.call.at_ms, language())} />
      <Fact label={t(I18N_KEYS.MCP_LOG_COL_CLIENT)} value={props.call.client} />
      <Fact label={t(I18N_KEYS.MCP_LOG_DETAIL_TRANSPORT)} value={transport()} />
      <Fact label={t(I18N_KEYS.MCP_LOG_COL_TOOL)} value={props.call.tool} />
      <Fact
        label={t(I18N_KEYS.MCP_LOG_COL_SIZE)}
        value={size(props.call.response_bytes, language())}
      />
      <Show when={props.call.result_count !== null}>
        <Fact
          label={t(I18N_KEYS.MCP_LOG_COL_RESULTS)}
          value={count(props.call.result_count ?? 0, language())}
        />
      </Show>
      <Show when={props.call.snapshot !== null}>
        <Fact
          label={t(I18N_KEYS.MCP_LOG_DETAIL_SNAPSHOT)}
          value={count(props.call.snapshot ?? 0, language())}
        />
      </Show>
    </dl>
  );
}

/** The panel of one call: its facts and its parameters. The answer cannot be shown, because
 * answers are never stored; the button says so (UI principle: unavailable means greyed out with a
 * tooltip). */
export function Detail(props: { call: McpCall; onClose: () => void }) {
  return (
    <SidePanel pane={panelWidth} label={t(I18N_KEYS.MCP_LOG_DETAIL_TITLE, { id: props.call.id })}>
      <div class={styles.detailHead}>
        <SidePanelHead title={t(I18N_KEYS.MCP_LOG_DETAIL_TITLE, { id: props.call.id })} />
        <Button small onClick={props.onClose}>
          {t(I18N_KEYS.MCP_LOG_DETAIL_CLOSE)}
        </Button>
      </div>
      <Facts call={props.call} />
      <h3>{t(I18N_KEYS.MCP_LOG_DETAIL_PARAMS)}</h3>
      <ParamsView call={props.call} />
      <Button disabled title={t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER_HINT)}>
        {t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER)}
      </Button>
    </SidePanel>
  );
}
