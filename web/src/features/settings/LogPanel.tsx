// code-plain: lines of a log, no code
import { For, Show, createSignal, onCleanup, onMount } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { size } from "../projects/format";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import blocks from "../../shared/ui/Blocks.module.css";
import {
  COPIED_MS,
  LOG_LEVEL_TEXTS,
  LOG_REFRESH_MS,
  MINUTES_PER_HOUR,
  SECONDS_PER_MINUTE,
} from "./consts";
import {
  chooseLogLevel,
  clearLog,
  loadLog,
  logLines,
  logStatus,
  logText,
  openLogFolder,
  type LogStatus,
} from "./log";
import styles from "./LogPanel.module.css";

/** What the buttons say below them after the last action. */
const NOTE = {
  none: "none",
  copied: "copied",
  copyFailed: "copy-failed",
  cleared: "cleared",
} as const;
type Note = (typeof NOTE)[keyof typeof NOTE];

/** The words of a level; a level the texts do not know is shown as it is. */
function levelText(level: string): string {
  const key = LOG_LEVEL_TEXTS[level];
  return key === undefined ? level : t(key);
}

/** The time that is left, as hours and minutes. */
function leftText(seconds: number): string {
  const minutes = Math.ceil(seconds / SECONDS_PER_MINUTE);
  return t(I18N_KEYS.SETTINGS_LOG_RESETS, {
    hours: Math.floor(minutes / MINUTES_PER_HOUR),
    minutes: minutes % MINUTES_PER_HOUR,
  });
}

/** The level as a dropdown in its natural order (off to trace): a level changes at once. Where the
 * level is not adjustable, every choice is greyed out and says why. */
function Levels(props: { status: LogStatus; onFailure: (error: unknown) => void }) {
  const choose = (level: string) => {
    void chooseLogLevel(level).catch(props.onFailure);
  };
  const off = () => (props.status.adjustable ? undefined : t(I18N_KEYS.SETTINGS_LOG_FIXED));
  return (
    <ChoiceSelect
      ordered
      label={t(I18N_KEYS.SETTINGS_LOG_LEVEL)}
      options={props.status.levels.map((level) => ({
        id: level,
        text: levelText(level),
        off: off(),
      }))}
      value={props.status.level}
      onChange={choose}
    />
  );
}

/** The word on a button for a moment after its action, or the failure of the copy. */
function actionNotes() {
  const [note, setNote] = createSignal<Note>(NOTE.none);
  const [copyCode, setCopyCode] = createSignal<ErrorCode | null>(null);
  const hold = (next: Note) => {
    setNote(next);
    setTimeout(() => setNote(NOTE.none), COPIED_MS);
  };
  const copy = () => {
    void logText()
      .then((text) => navigator.clipboard.writeText(text))
      .then(() => hold(NOTE.copied))
      .catch((error: unknown) => {
        setCopyCode(errorCodeOf(error));
        hold(NOTE.copyFailed);
      });
  };
  return { note, copyCode, hold, copy };
}

/** The buttons under the file: copy, open the folder, empty. */
function Actions(props: { status: LogStatus; onFailure: (error: unknown) => void }) {
  const { note, copyCode, hold, copy } = actionNotes();
  const clear = () => {
    void clearLog()
      .then(() => hold(NOTE.cleared))
      .catch(props.onFailure);
  };
  return (
    <div class={styles.row}>
      <PrimaryButton onClick={copy}>
        {note() === NOTE.copied ? t(I18N_KEYS.SETTINGS_LOG_COPIED) : t(I18N_KEYS.SETTINGS_LOG_COPY)}
      </PrimaryButton>
      <Button
        disabled={!props.status.can_open_folder}
        title={props.status.can_open_folder ? undefined : t(I18N_KEYS.SETTINGS_LOG_FOLDER_OFF)}
        onClick={() => void openLogFolder().catch(props.onFailure)}
      >
        {t(I18N_KEYS.SETTINGS_LOG_OPEN_FOLDER)}
      </Button>
      <Button onClick={clear}>
        {note() === NOTE.cleared
          ? t(I18N_KEYS.SETTINGS_LOG_CLEARED)
          : t(I18N_KEYS.SETTINGS_LOG_CLEAR)}
      </Button>
      <span class={styles.muted}>{t(I18N_KEYS.SETTINGS_LOG_COPY_HINT)}</span>
      <Show when={note() === NOTE.copyFailed}>
        <ErrorNote
          class={styles.error}
          message={t(I18N_KEYS.SETTINGS_LOG_COPY_FAILED)}
          code={copyCode()}
        />
      </Show>
    </div>
  );
}

/** The file with its size and the limit of the rotation. */
function FileRow(props: { status: LogStatus }) {
  const language = currentLanguage;
  return (
    <div class={styles.row}>
      <span class={styles.label}>{t(I18N_KEYS.SETTINGS_LOG_FILE)}</span>
      <Show
        when={props.status.file}
        fallback={<span class={styles.muted}>{t(I18N_KEYS.SETTINGS_LOG_NO_FILE)}</span>}
      >
        {(file) => <span class={styles.mono}>{file()}</span>}
      </Show>
      <span class={styles.muted}>{size(props.status.size_bytes, language())}</span>
      <span class={styles.muted}>
        {t(I18N_KEYS.SETTINGS_LOG_LIMIT, {
          count: props.status.files_kept,
          size: size(props.status.max_file_bytes, language()),
        })}
      </span>
    </div>
  );
}

/** The level, what it means, the file, the buttons and the last lines of a loaded log, as four
 * groups with room between them. */
function LogBody(props: { status: LogStatus; onFailure: (error: unknown) => void }) {
  return (
    <>
      <div class={blocks.group}>
        <Levels status={props.status} onFailure={props.onFailure} />
        <p class={styles.muted}>
          {t(I18N_KEYS.SETTINGS_LOG_DEFAULT, { level: levelText(props.status.default_level) })}{" "}
          <Show when={props.status.resets_in_seconds}>
            {(seconds) => <strong>{leftText(seconds())}</strong>}
          </Show>
        </p>
        <Show when={!props.status.adjustable}>
          <p class={styles.muted}>{t(I18N_KEYS.SETTINGS_LOG_FIXED)}</p>
        </Show>
      </div>
      <FileRow status={props.status} />
      <Actions status={props.status} onFailure={props.onFailure} />
      <div class={blocks.group}>
        <span class={styles.label}>{t(I18N_KEYS.SETTINGS_LOG_LAST_LINES)}</span>
        <pre class={styles.lines} aria-live="off">
          {logLines().length > 0 ? logLines().join("\n") : t(I18N_KEYS.SETTINGS_LOG_NO_LINES)}
        </pre>
      </div>
    </>
  );
}

/** The tab Diagnosis: the log level, the file and its last lines (ADR 0115, mock 42 variant A). */
export function LogPanel() {
  const [failed, setFailed] = createSignal<{ code: ErrorCode | null } | null>(null);
  const fail = (error: unknown) => setFailed({ code: errorCodeOf(error) });
  const refresh = () => {
    void loadLog()
      .then(() => setFailed(null))
      .catch(fail);
  };
  onMount(() => {
    refresh();
    const timer = setInterval(refresh, LOG_REFRESH_MS);
    onCleanup(() => clearInterval(timer));
  });
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.SETTINGS_LOG_TITLE)}>
      <div class={blocks.group}>
        <h2>{t(I18N_KEYS.SETTINGS_LOG_TITLE)}</h2>
        <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOG_NOTE)}</p>
      </div>
      <Show when={failed()}>
        {(failure) => (
          <ErrorNote
            class={styles.error}
            message={t(I18N_KEYS.SETTINGS_LOG_FAILED)}
            code={failure().code}
          />
        )}
      </Show>
      <Show when={logStatus()}>{(status) => <LogBody status={status()} onFailure={fail} />}</Show>
    </section>
  );
}
