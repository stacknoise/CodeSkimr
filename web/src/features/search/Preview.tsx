// splitter-fixed: a preview inside the quick search dialog, the dialog has a fixed size
// explorer-jump: the quick search opens every hit in the explorer
import { createEffect, For, Show } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { treeOutline } from "../explorer/explorer";
import { KindBadge } from "../explorer/KindBadge";
import { tilesOf } from "../explorer/metrics";
import { TileGrid } from "../explorer/TileGrid";
import { AnswerChips, Snippet } from "./Answer";
import { ANSWER_LETTER, FILE_LETTER, PATH_SEPARATOR, PREVIEW_TILES } from "./consts";
import { loadPreview, previewInfo } from "./previewState";
import type { AnswerHit, FileHit, Hit } from "./types";
import styles from "./QuickSearch.module.css";

/** An action of the preview: its text and its key. */
interface Action {
  label: MessageKey;
  key: MessageKey;
}

const ACTIONS: readonly Action[] = [
  { label: I18N_KEYS.PALETTE_ACTION_EXPLORER, key: I18N_KEYS.PALETTE_KEY_EXPLORER },
  { label: I18N_KEYS.PALETTE_ACTION_GRAPH, key: I18N_KEYS.PALETTE_KEY_GRAPH },
  { label: I18N_KEYS.PALETTE_ACTION_EDITOR, key: I18N_KEYS.PALETTE_KEY_EDITOR },
  { label: I18N_KEYS.PALETTE_ACTION_COPY, key: I18N_KEYS.PALETTE_KEY_COPY },
];

const tileClasses = {
  grid: styles.previewTiles,
  tile: styles.previewTile,
  value: styles.previewValue,
  label: styles.previewLabel,
  good: styles.good,
  medium: styles.medium,
  poor: styles.poor,
};

/** The documentation and the three numbers of the chosen hit (mock 4), once they are read. */
function Details(props: { id: number }) {
  const info = () => {
    const shown = previewInfo();
    return shown?.id === props.id ? shown : null;
  };
  const tiles = () => {
    const shown = info();
    const all = shown ? tilesOf(shown, treeOutline()?.thresholds ?? null, currentLanguage()) : [];
    return all.filter((tile) => PREVIEW_TILES.includes(tile.id));
  };
  return (
    <Show when={info()}>
      {(shown) => (
        <>
          <Show when={shown().doc}>
            <p class={styles.previewDoc}>{shown().doc}</p>
          </Show>
          <TileGrid tiles={tiles()} classes={tileClasses} />
        </>
      )}
    </Show>
  );
}

/** The preview of a symbol hit: name, paths, details and the keys. */
function HitPreview(props: { hit: Hit }) {
  return (
    <>
      <div class={styles.previewName}>
        <KindBadge kind={props.hit.kind} />
        <b>{props.hit.name}</b>
      </div>
      <p class={styles.previewPath}>{props.hit.qualified_name}</p>
      <p class={styles.previewPath}>{props.hit.path}</p>
      <Details id={props.hit.id} />
      <ul class={styles.actions}>
        <For each={ACTIONS}>
          {(action) => (
            <li class={styles.action}>
              <span>{t(action.label)}</span>
              <kbd>{t(action.key)}</kbd>
            </li>
          )}
        </For>
      </ul>
    </>
  );
}

/** The preview of a file hit: name, path, line count and the key. */
function FilePreview(props: { file: FileHit }) {
  return (
    <>
      <div class={styles.previewName}>
        <span class={styles.letter}>{FILE_LETTER}</span>
        <b>{props.file.path.split(PATH_SEPARATOR).pop()}</b>
      </div>
      <p class={styles.previewPath}>{props.file.path}</p>
      <p class={styles.previewPath}>{t(I18N_KEYS.PALETTE_FILE_LINES, { count: props.file.loc })}</p>
      <ul class={styles.actions}>
        <li class={styles.action}>
          <span>{t(I18N_KEYS.PALETTE_ACTION_EXPLORER)}</span>
          <kbd>{t(I18N_KEYS.PALETTE_KEY_EXPLORER)}</kbd>
        </li>
      </ul>
    </>
  );
}

/** The preview of a kept explanation: the symbol, the chips and the words around the match. */
function AnswerPreview(props: { answer: AnswerHit }) {
  return (
    <>
      <div class={styles.previewName}>
        <span class={styles.letter}>{ANSWER_LETTER}</span>
        <b>{props.answer.qualified_name}</b>
      </div>
      <p class={styles.previewPath}>{props.answer.path}</p>
      <p class={styles.previewPath}>
        <AnswerChips answer={props.answer} />
      </p>
      <p class={styles.previewDoc}>
        <Snippet text={props.answer.snippet} />
      </p>
      <Show
        when={props.answer.target}
        fallback={<p class={styles.previewPath}>{t(I18N_KEYS.PALETTE_ANSWER_GONE)}</p>}
      >
        <ul class={styles.actions}>
          <li class={styles.action}>
            <span>{t(I18N_KEYS.PALETTE_ACTION_EXPLORER)}</span>
            <kbd>{t(I18N_KEYS.PALETTE_KEY_EXPLORER)}</kbd>
          </li>
        </ul>
      </Show>
    </>
  );
}

/** The right column: the chosen hit and what the keys do with it (mock 4). */
export function Preview(props: {
  hit: Hit | null;
  file: FileHit | null;
  answer: AnswerHit | null;
}) {
  createEffect(() => {
    const hit = props.hit;
    if (hit !== null) {
      void loadPreview(hit.project, hit.id);
    }
  });
  return (
    <aside class={styles.preview} aria-label={t(I18N_KEYS.PALETTE_PREVIEW)}>
      <h3 class={styles.previewTitle}>{t(I18N_KEYS.PALETTE_PREVIEW)}</h3>
      <Show when={props.hit}>{(hit) => <HitPreview hit={hit()} />}</Show>
      <Show when={props.file}>{(file) => <FilePreview file={file()} />}</Show>
      <Show when={props.answer}>{(answer) => <AnswerPreview answer={answer()} />}</Show>
    </aside>
  );
}
