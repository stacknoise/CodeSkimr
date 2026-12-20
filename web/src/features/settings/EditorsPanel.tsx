import { For, Show, createSignal, onCleanup, onMount } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedHead } from "../../shared/table/SortedHead";
import blocks from "../../shared/ui/Blocks.module.css";
import { Button, DangerFilledButton, PrimaryButton } from "../../shared/ui/Button";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { ago, stamp } from "../projects/format";
import {
  COUNTDOWN_TICK_MS,
  EDITORS_POLL_MS,
  EDITORS_TABLE_KEY,
  EDITOR_COLUMN,
  EDITOR_COLUMNS,
  MS_PER_SECOND,
  SORT_KEY,
} from "./consts";
import {
  countdownText,
  editors,
  groupedCode,
  loadEditors,
  secondsUntil,
  startPairing,
  type EditorRow,
} from "./editors";
import { RevokeDialog } from "./RevokeDialog";
import styles from "./EditorsPanel.module.css";

/** A failed call as the note shows it: the registered code, or none for a lost connection. */
interface Problem {
  code: ErrorCode | null;
}

/** The code that is shown, with the moment it stops to be valid (milliseconds). */
interface Shown {
  code: string;
  deadline: number;
  /** How many editors were connected when the code was made: one more means it was used. */
  known: number;
}

const columns = createTableColumns(
  EDITORS_TABLE_KEY,
  EDITOR_COLUMNS.map((column) => column.id),
  true,
);

/** What each column sorts by; a never used editor sorts as the oldest. */
const SORT_VALUE: Record<string, (row: EditorRow) => string | number | null> = {
  [EDITOR_COLUMN.host]: (row) => row.host,
  [EDITOR_COLUMN.created]: (row) => row.created,
  [EDITOR_COLUMN.lastUsed]: (row) => row.last_used,
};

/** What a column sorts by; the name is the default. */
function valueOf(row: EditorRow, column: string): string | number | null {
  return (SORT_VALUE[column] ?? ((editor: EditorRow) => editor.name))(row);
}

/** The moment of the last use as "3 min ago", or "never". */
function lastUsedText(row: EditorRow, now: number): string {
  return row.last_used === null
    ? t(I18N_KEYS.SETTINGS_EDITORS_NEVER)
    : ago(row.last_used, now, currentLanguage());
}

/** One connected editor with the button that takes its key back. */
function Row(props: { row: EditorRow; now: number; onRevoke: (row: EditorRow) => void }) {
  return (
    <tr>
      <td>{props.row.name}</td>
      <td>{props.row.host}</td>
      <td>{stamp(props.row.created * MS_PER_SECOND, currentLanguage())}</td>
      <td>{lastUsedText(props.row, props.now)}</td>
      <td>
        <Button
          aria-label={t(I18N_KEYS.SETTINGS_EDITORS_REVOKE_NAMED, {
            name: props.row.name,
            host: props.row.host,
          })}
          onClick={() => props.onRevoke(props.row)}
        >
          {t(I18N_KEYS.SETTINGS_EDITORS_REVOKE)}
        </Button>
      </td>
    </tr>
  );
}

/** The table "Connected editors"; without a row the table shows "No data available" by itself. */
function Table(props: { rows: EditorRow[]; onRevoke: (row: EditorRow) => void }) {
  const order = createSorting(() => props.rows, valueOf, SORT_KEY.editors);
  const [now, setNow] = createSignal(Date.now());
  onMount(() => {
    const timer = setInterval(() => setNow(Date.now()), EDITORS_POLL_MS);
    onCleanup(() => clearInterval(timer));
  });
  return (
    <div class={styles.scroll}>
      <table class={styles.table} {...columns.attrs()}>
        <SortedHead columns={columns} heads={EDITOR_COLUMNS} order={order} />
        <tbody>
          <For each={order.sorted()}>
            {(row) => <Row row={row} now={now()} onRevoke={props.onRevoke} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The code with its countdown and the buttons "Generate new code" and "Close". */
function CodeCard(props: { shown: Shown; busy: boolean; onNew: () => void; onClose: () => void }) {
  const [now, setNow] = createSignal(Date.now());
  const timer = setInterval(() => setNow(Date.now()), COUNTDOWN_TICK_MS);
  onCleanup(() => clearInterval(timer));
  const left = () => secondsUntil(props.shown.deadline, now());
  return (
    <div class={styles.pairing} role="group" aria-label={t(I18N_KEYS.SETTINGS_EDITORS_PAIR_TITLE)}>
      <div class={blocks.group}>
        <h3>{t(I18N_KEYS.SETTINGS_EDITORS_PAIR_TITLE)}</h3>
        <p class={styles.note}>{t(I18N_KEYS.SETTINGS_EDITORS_PAIR_NOTE)}</p>
      </div>
      <Show
        when={left() > 0}
        fallback={<p class={styles.expired}>{t(I18N_KEYS.SETTINGS_EDITORS_EXPIRED)}</p>}
      >
        <p class={styles.code} aria-label={t(I18N_KEYS.SETTINGS_EDITORS_CODE_LABEL)}>
          {groupedCode(props.shown.code)}
        </p>
        <p class={styles.note} role="timer">
          {t(I18N_KEYS.SETTINGS_EDITORS_COUNTDOWN, { time: countdownText(left()) })}
        </p>
      </Show>
      <div class={styles.row}>
        <PrimaryButton disabled={props.busy} onClick={props.onNew}>
          {t(I18N_KEYS.SETTINGS_EDITORS_NEW_CODE)}
        </PrimaryButton>
        <Button onClick={props.onClose}>{t(I18N_KEYS.SETTINGS_EDITORS_CLOSE)}</Button>
      </div>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_EDITORS_NEW_CODE_NOTE)}</p>
    </div>
  );
}

/** What the panel keeps: the code that is shown, the failure and the editor to disconnect. */
function usePanelState() {
  const [shown, setShown] = createSignal<Shown | null>(null);
  const [problem, setProblem] = createSignal<Problem | null>(null);
  const [busy, setBusy] = createSignal(false);
  const [joined, setJoined] = createSignal(false);
  const fail = (error: unknown) => setProblem({ code: errorCodeOf(error) });
  const refresh = () =>
    void loadEditors()
      .then(() => {
        const current = shown();
        if (current !== null && (editors()?.length ?? 0) > current.known) {
          setShown(null);
          setJoined(true);
        }
      })
      .catch(fail);
  const pair = () => {
    setBusy(true);
    setJoined(false);
    void startPairing()
      .then((pairing) => {
        setProblem(null);
        setShown({
          code: pairing.code,
          deadline: Date.now() + pairing.expires_in_seconds * MS_PER_SECOND,
          known: editors()?.length ?? 0,
        });
      })
      .catch(fail)
      .finally(() => setBusy(false));
  };
  return { shown, setShown, problem, setProblem, busy, joined, fail, refresh, pair };
}

/** The title with its note and the button "Connect editor". */
function Top(props: { disabled: boolean; onConnect: () => void }) {
  return (
    <div class={styles.top}>
      <div class={blocks.group}>
        <h2>{t(I18N_KEYS.SETTINGS_EDITORS_TITLE)}</h2>
        <p class={styles.note}>{t(I18N_KEYS.SETTINGS_EDITORS_NOTE)}</p>
      </div>
      <PrimaryButton disabled={props.disabled} onClick={props.onConnect}>
        {t(I18N_KEYS.SETTINGS_EDITORS_CONNECT)}
      </PrimaryButton>
    </div>
  );
}

/** The line of a failed call, with the registered text when the failure has a code. */
function Failure(props: { problem: Problem }) {
  const code = () => props.problem.code;
  return (
    <ErrorNote
      class={styles.error}
      message={
        code() === null ? t(I18N_KEYS.SETTINGS_EDITORS_FAILED) : errorText(code() as ErrorCode)
      }
      code={code()}
    />
  );
}

/** What the key of an editor allows and what it never allows. */
function Rights() {
  return (
    <div class={styles.note}>
      <p class={styles.rights}>
        <strong>{t(I18N_KEYS.SETTINGS_EDITORS_ALLOWED_LABEL)}</strong>
        {t(I18N_KEYS.SETTINGS_EDITORS_ALLOWED)}
      </p>
      <p class={styles.rights}>
        <strong>{t(I18N_KEYS.SETTINGS_EDITORS_DENIED_LABEL)}</strong>
        {t(I18N_KEYS.SETTINGS_EDITORS_DENIED)}
      </p>
    </div>
  );
}

/** The tab "Editors": the button "Connect editor" with the code and its countdown, and the table
 * "Connected editors" with the button "Disconnect" per row (ADR 0261, mock 118). */
export function EditorsPanel() {
  const state = usePanelState();
  const [asked, setAsked] = createSignal<EditorRow | null>(null);
  onMount(() => {
    state.refresh();
    const timer = setInterval(() => state.shown() !== null && state.refresh(), EDITORS_POLL_MS);
    onCleanup(() => clearInterval(timer));
  });
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.SETTINGS_EDITORS_TITLE)}>
      <Top disabled={state.busy() || state.shown() !== null} onConnect={state.pair} />
      <Show when={state.problem()}>{(failure) => <Failure problem={failure()} />}</Show>
      <Show when={state.joined()}>
        <p class={styles.joined} role="status">
          {t(I18N_KEYS.SETTINGS_EDITORS_JOINED)}
        </p>
      </Show>
      <Show when={state.shown()}>
        {(shown) => (
          <CodeCard
            shown={shown()}
            busy={state.busy()}
            onNew={state.pair}
            onClose={() => state.setShown(null)}
          />
        )}
      </Show>
      <Table rows={editors() ?? []} onRevoke={setAsked} />
      <Rights />
      <Show when={asked()}>
        {(row) => (
          <RevokeDialog row={row()} onClose={() => setAsked(null)} onFailure={state.fail} />
        )}
      </Show>
    </section>
  );
}
