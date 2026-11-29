import { createSignal, For, Show, type JSX } from "solid-js";
import { Code } from "../../shared/code/Code";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths, RestHead } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { Pill } from "../../shared/ui/Pill";
import { count } from "../projects/format";
import { showInExplorer } from "../change/jump";
import {
  CONSTANT_COLUMN,
  CONSTANT_KIND,
  CONSTANT_COLUMNS,
  DEFAULT_SORT,
  KEY_COLUMN,
  KEY_COLUMNS,
  KEY_KIND,
  LINE_RANGE_SEPARATOR,
  MATCH_COLUMN,
  MATCH_COLUMNS,
  MATCH_NUMBER_COLUMNS,
  PLACE_SEPARATOR,
  SIMILARITY_BAD_FROM,
  SIMILARITY_WARN_FROM,
  TABLE_KEY,
  type MatchColumn,
} from "./consts";
import { sortConstants, sortKeys, sortMatches } from "./order";
import type { ConstantHit, KeyHit, MatchHit } from "./types";
import styles from "./LookupScreen.module.css";

const constantColumns = createTableColumns(TABLE_KEY.constants, CONSTANT_COLUMNS);
const keyColumns = createTableColumns(TABLE_KEY.keys, KEY_COLUMNS);
const matchColumns = createTableColumns(TABLE_KEY.similar, MATCH_COLUMNS);

const [constantSort, setConstantSort] = createSignal<SortState | null>(DEFAULT_SORT);
const [keySort, setKeySort] = createSignal<SortState | null>(DEFAULT_SORT);
const [matchSort, setMatchSort] = createSignal<SortState | null>(DEFAULT_SORT);

/** The name of a symbol as a button that shows the symbol in the explorer. */
function ExplorerName(props: { project: number; name: string; kind: string }) {
  return (
    <button
      type="button"
      class={styles.link}
      title={t(I18N_KEYS.LOOKUP_EXPLORER_HINT, { name: props.name })}
      onClick={() => void showInExplorer(props.project, props.name, props.kind)}
    >
      {props.name}
    </button>
  );
}

/** A table in the frame of the screen, with its columns that can be widened. */
function Frame(props: {
  label: MessageKey;
  columns: ReturnType<typeof createTableColumns>;
  children: JSX.Element;
}) {
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={props.columns.style()} aria-label={t(props.label)}>
        <ColumnWidths columns={props.columns} />
        {props.children}
      </table>
    </div>
  );
}

/** One row of the table of constants. */
function ConstantRow(props: { project: number; row: ConstantHit }) {
  return (
    <tr>
      <td class={styles.mono}>
        <ExplorerName
          project={props.project}
          name={props.row.qualified_name}
          kind={CONSTANT_KIND}
        />
      </td>
      <td class={styles.path}>{props.row.path}</td>
      <td class={styles.mono}>
        <Show when={props.row.signature}>
          {(text) => <Code path={props.row.path} text={text()} />}
        </Show>
      </td>
    </tr>
  );
}

/** The constants that were found. */
export function ConstantTable(props: { project: number; rows: readonly ConstantHit[] }) {
  const head = (id: string, label: MessageKey) => (
    <SortHead
      columns={constantColumns}
      id={id}
      label={t(label)}
      sort={constantSort()}
      numeric={false}
      onSort={setConstantSort}
    />
  );
  return (
    <Frame label={I18N_KEYS.LOOKUP_CONSTANTS_TABLE} columns={constantColumns}>
      <thead>
        <tr>
          {head(CONSTANT_COLUMN.name, I18N_KEYS.LOOKUP_COL_NAME)}
          {head(CONSTANT_COLUMN.path, I18N_KEYS.LOOKUP_COL_PATH)}
          {head(CONSTANT_COLUMN.signature, I18N_KEYS.LOOKUP_COL_SIGNATURE)}
          <RestHead columns={constantColumns} />
        </tr>
      </thead>
      <tbody>
        <For each={sortConstants(props.rows, currentLanguage(), constantSort())}>
          {(row) => <ConstantRow project={props.project} row={row} />}
        </For>
      </tbody>
    </Frame>
  );
}

/** The kind of a key, in words. */
const kindText = (kind: KeyHit["kind"]): MessageKey =>
  kind === KEY_KIND.config ? I18N_KEYS.LOOKUP_KEY_CONFIG : I18N_KEYS.LOOKUP_KEY_I18N;

/** The keys that were found. */
export function KeyTable(props: { rows: readonly KeyHit[] }) {
  const head = (id: string, label: MessageKey) => (
    <SortHead
      columns={keyColumns}
      id={id}
      label={t(label)}
      sort={keySort()}
      numeric={false}
      onSort={setKeySort}
    />
  );
  return (
    <Frame label={I18N_KEYS.LOOKUP_KEYS_TABLE} columns={keyColumns}>
      <thead>
        <tr>
          {head(KEY_COLUMN.name, I18N_KEYS.LOOKUP_COL_NAME)}
          {head(KEY_COLUMN.kind, I18N_KEYS.LOOKUP_COL_KIND)}
          {head(KEY_COLUMN.place, I18N_KEYS.LOOKUP_COL_PLACE)}
          <RestHead columns={keyColumns} />
        </tr>
      </thead>
      <tbody>
        <For each={sortKeys(props.rows, currentLanguage(), keySort())}>
          {(row) => (
            <tr>
              <td class={styles.mono}>{row.name}</td>
              <td>
                <Pill compact>{t(kindText(row.kind))}</Pill>
              </td>
              <td class={styles.path}>{`${row.path}${PLACE_SEPARATOR}${row.line}`}</td>
            </tr>
          )}
        </For>
      </tbody>
    </Frame>
  );
}

/** How strong a similarity looks: a likely duplicate, a close relative, or plain. */
function similarityClass(percent: number): string {
  if (percent >= SIMILARITY_BAD_FROM) return styles.bad ?? "";
  return percent >= SIMILARITY_WARN_FROM ? (styles.warn ?? "") : "";
}

/** One row of the table of similar functions. */
function MatchRow(props: { project: number; row: MatchHit }) {
  return (
    <tr>
      <td class={similarityClass(props.row.similarity_percent)}>
        {count(props.row.similarity_percent, currentLanguage())} %
      </td>
      <td class={styles.mono}>
        <ExplorerName
          project={props.project}
          name={props.row.qualified_name}
          kind={props.row.kind}
        />
      </td>
      <td class={styles.path}>{props.row.path}</td>
      <td class={styles.path}>{`${props.row.line}${LINE_RANGE_SEPARATOR}${props.row.end_line}`}</td>
    </tr>
  );
}

/** The similar functions that were found. */
export function MatchTable(props: { project: number; rows: readonly MatchHit[] }) {
  const head = (id: MatchColumn, label: MessageKey) => (
    <SortHead
      columns={matchColumns}
      id={id}
      label={t(label)}
      sort={matchSort()}
      numeric={MATCH_NUMBER_COLUMNS.includes(id)}
      numberClass={styles.left}
      onSort={setMatchSort}
    />
  );
  return (
    <Frame label={I18N_KEYS.LOOKUP_SIMILAR_TABLE} columns={matchColumns}>
      <thead>
        <tr>
          {head(MATCH_COLUMN.similarity, I18N_KEYS.LOOKUP_COL_SIMILARITY)}
          {head(MATCH_COLUMN.name, I18N_KEYS.LOOKUP_COL_FUNCTION)}
          {head(MATCH_COLUMN.path, I18N_KEYS.LOOKUP_COL_PATH)}
          {head(MATCH_COLUMN.lines, I18N_KEYS.LOOKUP_COL_LINES)}
          <RestHead columns={matchColumns} />
        </tr>
      </thead>
      <tbody>
        <For each={sortMatches(props.rows, currentLanguage(), matchSort())}>
          {(row) => <MatchRow project={props.project} row={row} />}
        </For>
      </tbody>
    </Frame>
  );
}
