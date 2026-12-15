import { createSignal, For, Show, type JSX } from "solid-js";
import { Code } from "../../shared/code/Code";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { splitName } from "../change/names";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { Pill } from "../../shared/ui/Pill";
import { count } from "../projects/format";
import { showInExplorer } from "../change/jump";
import { LinkButton } from "../../shared/ui/Button";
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
  PLACE_SEPARATOR,
  SIMILARITY_BAD_FROM,
  SIMILARITY_WARN_FROM,
  TABLE_KEY,
} from "./consts";
import { sortConstants, sortKeys, sortMatches } from "./order";
import type { ConstantHit, KeyHit, MatchHit } from "./types";
import styles from "./LookupScreen.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const constantColumns = createTableColumns(TABLE_KEY.constants, CONSTANT_COLUMNS);
const keyColumns = createTableColumns(TABLE_KEY.keys, KEY_COLUMNS);
const matchColumns = createTableColumns(TABLE_KEY.similar, MATCH_COLUMNS);

const [constantSort, setConstantSort] = createSignal<SortState | null>(DEFAULT_SORT);
const [keySort, setKeySort] = createSignal<SortState | null>(DEFAULT_SORT);
const [matchSort, setMatchSort] = createSignal<SortState | null>(DEFAULT_SORT);

/** The name of a symbol as a button that shows the symbol in the explorer. */
function ExplorerName(props: { project: number; name: string; kind: string }) {
  return (
    <LinkButton
      title={t(I18N_KEYS.LOOKUP_EXPLORER_HINT, { name: props.name })}
      onClick={() => void showInExplorer(props.project, props.name, props.kind)}
    >
      {splitName(props.name).short}
    </LinkButton>
  );
}

/** One head of a table: the column, its words, and whether its values are numbers. */
interface HeadSpec {
  id: string;
  label: MessageKey;
  numeric?: boolean;
}

const CONSTANT_HEADS: readonly HeadSpec[] = [
  { id: CONSTANT_COLUMN.name, label: I18N_KEYS.LOOKUP_COL_NAME },
  { id: CONSTANT_COLUMN.owner, label: I18N_KEYS.LOOKUP_COL_OWNER },
  { id: CONSTANT_COLUMN.path, label: I18N_KEYS.LOOKUP_COL_PATH },
  { id: CONSTANT_COLUMN.signature, label: I18N_KEYS.LOOKUP_COL_SIGNATURE },
];
const KEY_HEADS: readonly HeadSpec[] = [
  { id: KEY_COLUMN.name, label: I18N_KEYS.LOOKUP_COL_NAME },
  { id: KEY_COLUMN.kind, label: I18N_KEYS.LOOKUP_COL_KIND },
  { id: KEY_COLUMN.place, label: I18N_KEYS.LOOKUP_COL_PLACE },
];
const MATCH_HEADS: readonly HeadSpec[] = [
  { id: MATCH_COLUMN.similarity, label: I18N_KEYS.LOOKUP_COL_SIMILARITY, numeric: true },
  { id: MATCH_COLUMN.name, label: I18N_KEYS.LOOKUP_COL_FUNCTION },
  { id: MATCH_COLUMN.owner, label: I18N_KEYS.LOOKUP_COL_OWNER },
  { id: MATCH_COLUMN.path, label: I18N_KEYS.LOOKUP_COL_PATH },
  { id: MATCH_COLUMN.lines, label: I18N_KEYS.LOOKUP_COL_LINES, numeric: true },
];

/** The head row of a table: every head sorts when pressed and has the handle for its width. */
function Heads(props: {
  columns: ReturnType<typeof createTableColumns>;
  sort: SortState | null;
  onSort: (next: SortState | null) => void;
  heads: readonly HeadSpec[];
}) {
  return (
    <thead>
      <tr>
        <For each={props.heads}>
          {(head) => (
            <SortHead
              columns={props.columns}
              id={head.id}
              label={t(head.label)}
              sort={props.sort}
              numeric={head.numeric === true}
              numberClass={styles.left}
              onSort={props.onSort}
            />
          )}
        </For>
      </tr>
    </thead>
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
      <table class={styles.table} {...props.columns.attrs()} aria-label={t(props.label)}>
        <ColumnWidths columns={props.columns} />
        {props.children}
      </table>
    </div>
  );
}

/** The cells that name a symbol in a row: the name as the jump into the explorer, the path of the
 * symbol (the place it lives in) and the file. */
function NameCells(props: {
  project: number;
  row: { qualified_name: string; path: string };
  kind: string;
}) {
  return (
    <>
      <td class={styles.mono}>
        <ExplorerName project={props.project} name={props.row.qualified_name} kind={props.kind} />
      </td>
      <td class={styles.path}>{splitName(props.row.qualified_name).owner}</td>
      <td class={styles.path}>{props.row.path}</td>
    </>
  );
}

/** One row of the table of constants. */
function ConstantRow(props: { project: number; row: ConstantHit }) {
  return (
    <tr>
      <NameCells
        project={props.project}
        row={{ qualified_name: props.row.qualified_name, path: props.row.path }}
        kind={CONSTANT_KIND}
      />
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
  bindSortToAddress(TABLE_KEY.constants, constantSort, setConstantSort, DEFAULT_SORT);
  return (
    <Frame label={I18N_KEYS.LOOKUP_CONSTANTS_TABLE} columns={constantColumns}>
      <Heads
        columns={constantColumns}
        sort={constantSort()}
        onSort={setConstantSort}
        heads={CONSTANT_HEADS}
      />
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
  bindSortToAddress(TABLE_KEY.keys, keySort, setKeySort, DEFAULT_SORT);
  return (
    <Frame label={I18N_KEYS.LOOKUP_KEYS_TABLE} columns={keyColumns}>
      <Heads columns={keyColumns} sort={keySort()} onSort={setKeySort} heads={KEY_HEADS} />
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
      <NameCells
        project={props.project}
        row={{ qualified_name: props.row.qualified_name, path: props.row.path }}
        kind={props.row.kind}
      />
      <td class={styles.path}>{`${props.row.line}${LINE_RANGE_SEPARATOR}${props.row.end_line}`}</td>
    </tr>
  );
}

/** The similar functions that were found. */
export function MatchTable(props: { project: number; rows: readonly MatchHit[] }) {
  bindSortToAddress(TABLE_KEY.similar, matchSort, setMatchSort, DEFAULT_SORT);
  return (
    <Frame label={I18N_KEYS.LOOKUP_SIMILAR_TABLE} columns={matchColumns}>
      <Heads columns={matchColumns} sort={matchSort()} onSort={setMatchSort} heads={MATCH_HEADS} />
      <tbody>
        <For each={sortMatches(props.rows, currentLanguage(), matchSort())}>
          {(row) => <MatchRow project={props.project} row={row} />}
        </For>
      </tbody>
    </Frame>
  );
}
