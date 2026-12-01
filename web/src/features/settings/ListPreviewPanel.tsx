import { For, Match, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PREVIEW_SEPARATOR, PREVIEW_TEST_ID } from "./consts";
import { PREVIEW_STATE, type EntryMatches, type PreviewView } from "./listPreview";
import styles from "./SettingDialog.module.css";

/** The files one entry matches: its heading with the count, the first files and how many more. */
function EntryRows(props: { found: EntryMatches }) {
  const more = () => props.found.count - props.found.samples.length;
  return (
    <div class={styles.entry}>
      <div class={styles.entryHead}>
        <code>{props.found.entry}</code>
        {PREVIEW_SEPARATOR}
        {t(I18N_KEYS.SETTINGS_PREVIEW_FILES, { count: props.found.count })}
      </div>
      <Show when={!props.found.valid}>
        <div class={styles.entryBad}>{t(I18N_KEYS.SETTINGS_PREVIEW_INVALID)}</div>
      </Show>
      <Show when={props.found.valid && props.found.count === 0}>
        <div class={styles.entryNone}>{t(I18N_KEYS.SETTINGS_PREVIEW_NONE)}</div>
      </Show>
      <For each={props.found.samples}>{(path) => <div class={styles.sample}>{path}</div>}</For>
      <Show when={more() > 0}>
        <div class={styles.entryNone}>{t(I18N_KEYS.SETTINGS_PREVIEW_MORE, { count: more() })}</div>
      </Show>
    </div>
  );
}

/** The right half of the dialog of a list (mock 67 variant B): the files of the newest scan that
 * each entry of the draft matches. Without an active project or a scan it stays greyed out and
 * says why, as a tooltip and in words. */
export function ListPreviewPanel(props: { view: PreviewView }) {
  const reason = () =>
    props.view.state === PREVIEW_STATE.noProject
      ? I18N_KEYS.SETTINGS_PREVIEW_NO_PROJECT
      : props.view.state === PREVIEW_STATE.noScan
        ? I18N_KEYS.SETTINGS_PREVIEW_NO_SCAN
        : props.view.state === PREVIEW_STATE.failed
          ? I18N_KEYS.SETTINGS_PREVIEW_FAILED
          : null;
  return (
    <div class={styles.preview} data-testid={PREVIEW_TEST_ID} aria-live="polite">
      <div class={styles.previewTitle}>{t(I18N_KEYS.SETTINGS_PREVIEW_TITLE)}</div>
      <Switch>
        <Match when={reason()}>
          {(key) => (
            <div class={styles.previewOff} title={t(key())}>
              {t(key())}
            </div>
          )}
        </Match>
        <Match when={true}>
          <div class={styles.previewBox}>
            <For each={props.view.entries}>{(found) => <EntryRows found={found} />}</For>
          </div>
        </Match>
      </Switch>
    </div>
  );
}
