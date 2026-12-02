import { createMemo, createResource, createSignal, For, type Resource, Show } from "solid-js";
import { errorText, currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { Code } from "../../shared/code/Code";
import { createTableColumns } from "../../shared/table/columns";
import { SortedHead } from "../../shared/table/SortedHead";
import type { SortState } from "../../shared/table/sort";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { failed } from "../explorer/failure";
import {
  SUGGEST_CLOSE_KEY,
  SUGGEST_COLUMN,
  SUGGEST_LIST_SEPARATOR,
  SUGGEST_TABLE_KEY,
  SUGGEST_TITLE_ID,
  SUGGEST_TOML_PATH,
} from "./consts";
import { layersData, layersSaving, saveLayers, setLayersDraft } from "./layers";
import { closeSuggest, loadSuggestion, takeOver } from "./suggest";
import { asEntries, sortSuggested, SUGGEST_HEADS } from "./suggestOrder";
import type { Suggestion, SuggestedLayer } from "./types";
import styles from "./SuggestDialog.module.css";

const columns = createTableColumns(
  SUGGEST_TABLE_KEY,
  SUGGEST_HEADS.map((head) => head.id),
);

/** How sure a layer is: clear, or the number of references that go against it. */
function Certainty(props: { layer: SuggestedLayer }) {
  return (
    <Show
      when={props.layer.back_references > 0}
      fallback={<Pill tone={TONE.good}>{t(I18N_KEYS.LAYERS_SUGGEST_CLEAR)}</Pill>}
    >
      <Pill tone={TONE.warn}>
        {t(I18N_KEYS.LAYERS_SUGGEST_BACK, { count: props.layer.back_references })}
      </Pill>
    </Show>
  );
}

/** The table of the proposed layers; it sorts by every column and has a handle for every width. */
function Table(props: { layers: readonly SuggestedLayer[] }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() => sortSuggested(props.layers, currentLanguage(), sort()));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <SortedHead columns={columns} heads={SUGGEST_HEADS} order={{ sort, setSort }} />
        <tbody>
          <For each={sorted()}>
            {(layer) => (
              <tr>
                <th scope="row" class={styles.name}>
                  {layer.name}
                </th>
                <td class={styles.mono}>{layer.namespaces.join(SUGGEST_LIST_SEPARATOR)}</td>
                <td>
                  {layer.may_use.length === 0
                    ? t(I18N_KEYS.LAYERS_SUGGEST_USES_NONE)
                    : layer.may_use.join(SUGGEST_LIST_SEPARATOR)}
                </td>
                <td data-column={SUGGEST_COLUMN.certainty}>
                  <Certainty layer={layer} />
                </td>
              </tr>
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** What the user has to look at before taking the layers over. */
function Notes(props: { found: Suggestion }) {
  const back = () => props.found.layers.reduce((sum, layer) => sum + layer.back_references, 0);
  const names = (list: readonly string[]) => list.join(SUGGEST_LIST_SEPARATOR);
  return (
    <>
      <div class={styles.warning}>
        <b>{t(I18N_KEYS.LAYERS_SUGGEST_WARNING_TITLE)}</b>{" "}
        {back() > 0
          ? t(I18N_KEYS.LAYERS_SUGGEST_WARNING_BACK, { count: back() })
          : t(I18N_KEYS.LAYERS_SUGGEST_WARNING_NAMES)}
      </div>
      <Show when={props.found.followed_parent.length > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.LAYERS_SUGGEST_FOLLOWED, { names: names(props.found.followed_parent) })}
        </p>
      </Show>
      <Show when={props.found.unplaced.length > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.LAYERS_SUGGEST_UNPLACED, { names: names(props.found.unplaced) })}
        </p>
      </Show>
      <Show when={(layersData()?.layers.length ?? 0) > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.LAYERS_SUGGEST_REPLACES, { count: layersData()?.layers.length ?? 0 })}
        </p>
      </Show>
    </>
  );
}

/** The table, the text for the file and the notes of a suggestion. */
function Found(props: { found: Suggestion }) {
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.LAYERS_SUGGEST_INTRO, { count: props.found.references })}
      </p>
      <Table layers={props.found.layers} />
      <h3 class={styles.sub}>{t(I18N_KEYS.LAYERS_SUGGEST_PREVIEW)}</h3>
      <pre class={styles.toml}>
        <Code path={SUGGEST_TOML_PATH} text={props.found.toml.trimEnd()} />
      </pre>
      <Notes found={props.found} />
    </>
  );
}

/** The buttons: cancel, take over into the editor, write into the project file. */
function Foot(props: { project: number; found: Suggestion | undefined }) {
  const empty = () => (props.found?.layers.length ?? 0) === 0;
  const write = async () => {
    const found = props.found;
    if (found === undefined) {
      return;
    }
    setLayersDraft(asEntries(found.layers));
    await saveLayers(props.project);
    closeSuggest();
  };
  return (
    <div class={styles.foot}>
      <button type="button" class={styles.secondary} onClick={closeSuggest}>
        {t(I18N_KEYS.LAYERS_SUGGEST_CANCEL)}
      </button>
      <button
        type="button"
        class={styles.secondary}
        disabled={empty()}
        title={t(I18N_KEYS.LAYERS_SUGGEST_TAKE_TITLE)}
        onClick={() => props.found && takeOver(props.found)}
      >
        {t(I18N_KEYS.LAYERS_SUGGEST_TAKE)}
      </button>
      <button
        type="button"
        class={styles.primary}
        disabled={empty() || props.found?.editable !== true || layersSaving()}
        title={
          props.found?.editable === false ? t(I18N_KEYS.LAYERS_SUGGEST_WRITE_OFF_GIT) : undefined
        }
        onClick={() => void write()}
      >
        {layersSaving() ? t(I18N_KEYS.LAYERS_SUGGEST_WRITING) : t(I18N_KEYS.LAYERS_SUGGEST_WRITE)}
      </button>
    </div>
  );
}

/** What the measurement is at: the failure, the table, or the word that there is nothing. */
function Body(props: { found: Resource<Suggestion>; ready: () => Suggestion | undefined }) {
  return (
    <>
      <Show when={props.found.loading}>
        <p class={styles.note} role="status">
          {t(I18N_KEYS.LAYERS_SUGGEST_LOADING)}
        </p>
      </Show>
      <Show when={props.found.error}>
        {(error) => (
          <NoticeBox
            alert
            text={
              failed(error()).code === null
                ? t(I18N_KEYS.LAYERS_SUGGEST_FAILED)
                : errorText(failed(error()).code!)
            }
            code={failed(error()).code}
          />
        )}
      </Show>
      <Show when={props.ready()}>
        {(answer) => (
          <Show
            when={answer().layers.length > 0}
            fallback={<p class={styles.note}>{t(I18N_KEYS.LAYERS_SUGGEST_EMPTY)}</p>}
          >
            <Found found={answer()} />
          </Show>
        )}
      </Show>
    </>
  );
}

/** The window "Suggest layers" (mock 64 A, ADR 0145): the layers that the measured dependencies
 * suggest, the text for the project file and the buttons that take it over. Nothing is stored
 * before one of them is pressed. */
export function SuggestDialog(props: { project: number }) {
  let dialog: HTMLDivElement | undefined;
  const [found] = createResource(() => props.project, loadSuggestion);
  useLayer(() => true);
  useKeydown((event) => event.key === SUGGEST_CLOSE_KEY && closeSuggest());
  useDialogFocus(() => dialog);
  const ready = () => (found.error || found.loading ? undefined : found.latest);
  return (
    <Modal
      labelledBy={SUGGEST_TITLE_ID}
      onClose={closeSuggest}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <h2 id={SUGGEST_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.LAYERS_SUGGEST_TITLE)}
      </h2>
      <div class={styles.body}>
        <Body found={found} ready={ready} />
      </div>
      <Foot project={props.project} found={ready()} />
    </Modal>
  );
}
