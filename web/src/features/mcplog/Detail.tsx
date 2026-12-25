import { createSignal, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Code } from "../../shared/code/Code";
import { ESCAPE_KEY } from "../../shared/keys/consts";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { count, size, stamp } from "../projects/format";
import { Button } from "../../shared/ui/Button";
import { loadMcpAnswer } from "./store";
import { DETAIL_TITLE_ID, JSON_INDENT, JSON_PATH, TRANSPORT_LABELS } from "./consts";
import type { McpAnswerOut, McpCall } from "./types";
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
      <Show when={props.call.reason}>
        {(reason) => <Fact label={t(I18N_KEYS.MCP_LOG_DETAIL_REASON)} value={reason()} />}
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

/** The stored answer of a call as text only (it can hold code and what an agent's tool wrote: never
 * read as markup), after the button "Show answer" was pressed. */
function AnswerView(props: { call: McpCall }) {
  const [answer, setAnswer] = createSignal<McpAnswerOut | null>(null);
  const [failed, setFailed] = createSignal(false);
  const show = () => {
    setFailed(false);
    loadMcpAnswer(props.call.id).then(setAnswer, () => setFailed(true));
  };
  return (
    <>
      <Show when={answer() === null}>
        <Button
          disabled={!props.call.has_answer}
          title={props.call.has_answer ? undefined : t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER_HINT)}
          onClick={show}
        >
          {t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER)}
        </Button>
      </Show>
      <Show when={failed()}>
        <p class={styles.note} role="alert">
          {t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER_FAILED)}
        </p>
      </Show>
      <Show when={answer()}>
        {(read) => (
          <>
            <h3>{t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER_TITLE)}</h3>
            <pre class={styles.json}>{read().text}</pre>
            <Show when={read().cut}>
              <p class={styles.note}>{t(I18N_KEYS.MCP_LOG_DETAIL_ANSWER_CUT)}</p>
            </Show>
          </>
        )}
      </Show>
    </>
  );
}

/** The dialog of one call: its facts and its parameters. Escape and a click beside it close it,
 * Tab stays inside, and the focus goes to the close button and back to the tool that opened it.
 * The answer is read when its button is pressed, because lists carry no answer text; the button
 * is greyed out with the reason if none is stored (UI principle, ADR 0273). */
export function Detail(props: { call: McpCall; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === ESCAPE_KEY) {
      props.onClose();
    }
  });
  useDialogFocus(
    () => dialog,
    () => close,
  );
  return (
    <Modal
      labelledBy={DETAIL_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.detailDialog ?? ""}
      scrimClass={styles.detailScrim ?? ""}
    >
      <div class={styles.detailHead}>
        <h2 id={DETAIL_TITLE_ID} class={styles.detailTitle}>
          {t(I18N_KEYS.MCP_LOG_DETAIL_TITLE, { id: props.call.id })}
        </h2>
        <Button small ref={(el) => (close = el)} onClick={props.onClose}>
          {t(I18N_KEYS.MCP_LOG_DETAIL_CLOSE)}
        </Button>
      </div>
      <Facts call={props.call} />
      <h3>{t(I18N_KEYS.MCP_LOG_DETAIL_PARAMS)}</h3>
      <ParamsView call={props.call} />
      <AnswerView call={props.call} />
    </Modal>
  );
}
