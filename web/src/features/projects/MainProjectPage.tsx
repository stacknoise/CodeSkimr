import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { createTableColumns } from "../../shared/table/columns";
import { ActionHead } from "../../shared/table/ActionHead";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Pill } from "../../shared/ui/Pill";
import { ago, count, languageShares } from "./format";
import {
  DEFAULT_BRANCH,
  GROUP_LANGUAGE_CHIPS,
  MAIN_COLUMN,
  MAIN_COLUMNS,
  MAIN_TABLE_KEY,
} from "./consts";
import { GROUP_TARGET, type GroupInfo, type SubsChoice } from "./groupConsts";
import { GroupDialog } from "./GroupDialog";
import { projects, projectsScanning, rescanProject } from "./projects";
import { sourceLine } from "./ProjectPage";
import { RemoveAction } from "./RemoveAction";
import { stateOf } from "./state";
import type { ProjectRow } from "./types";
import styles from "./MainProjectPage.module.css";

/** A sub project with its folder. */
interface SubEntry {
  row: ProjectRow;
  path: string;
}

const columns = createTableColumns(
  MAIN_TABLE_KEY,
  MAIN_COLUMNS.map((column) => column.id),
  true,
);

/** The sub projects of a main project as rows, in the order the main project holds them. */
function subRows(group: GroupInfo): SubEntry[] {
  return group.subs.flatMap((sub) => {
    const row = projects().find((known) => known.id === sub.project);
    return row === undefined ? [] : [{ row, path: sub.path }];
  });
}

/** One sub project of the table: name, folder, languages, lines, last scan, state and "Scan". */
function SubRow(props: { row: ProjectRow; path: string; onSelect: (id: number) => void }) {
  const state = () => stateOf(props.row, projectsScanning().has(props.row.id));
  const busy = () => props.row.running || projectsScanning().has(props.row.id);
  return (
    <tr>
      <td>
        <Button small onClick={() => props.onSelect(props.row.id)}>
          {props.row.name}
        </Button>
      </td>
      <td class={styles.path}>{props.path}</td>
      <td>
        <For each={languageShares(props.row.languages).slice(0, GROUP_LANGUAGE_CHIPS)}>
          {(share) => <Pill compact>{share.name}</Pill>}
        </For>
      </td>
      <td>{count(props.row.loc, currentLanguage())}</td>
      <td>
        {props.row.scan === null
          ? t(I18N_KEYS.PROJECTS_NEVER)
          : ago(props.row.scan.created, Date.now(), currentLanguage())}
      </td>
      <td>
        <Pill tone={state().tone} compact>
          {state().text}
        </Pill>
      </td>
      <td>
        <Button small disabled={busy()} onClick={() => void rescanProject(props.row.id)}>
          {t(I18N_KEYS.PROJECTS_MAIN_SCAN)}
        </Button>
      </td>
    </tr>
  );
}

/** The value of a sub project in a column, for sorting; the state sorts by its words. */
function valueOf(sub: SubEntry, column: string): string | number | null {
  switch (column) {
    case MAIN_COLUMN.folder:
      return sub.path;
    case MAIN_COLUMN.languages:
      return languageShares(sub.row.languages)[0]?.name ?? null;
    case MAIN_COLUMN.lines:
      return sub.row.loc;
    case MAIN_COLUMN.scan:
      return sub.row.scan?.created ?? null;
    case MAIN_COLUMN.state:
      return stateOf(sub.row, false).text;
    default:
      return sub.row.name;
  }
}

type HeadProps = { sort: SortState | null; onSort: (next: SortState | null) => void };

/** One sortable column head with its width handle. */
function MainHead(props: HeadProps & { column: (typeof MAIN_COLUMNS)[number] }) {
  return (
    <SortHead
      {...{ columns, sort: props.sort, onSort: props.onSort }}
      id={props.column.id}
      label={t(props.column.label)}
      numeric={props.column.number}
    />
  );
}

/** The head of the table: every column sorts and has a handle for its width, the last one holds
 * the buttons. */
function Head(props: HeadProps) {
  return (
    <thead>
      <tr>
        <For each={MAIN_COLUMNS}>{(column) => <MainHead column={column} {...props} />}</For>
        <ActionHead />
      </tr>
    </thead>
  );
}

/** The table "Sub projects" of the main page (mock 108 B). */
function SubTable(props: { group: GroupInfo; onSelect: (id: number) => void }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() =>
    sortedBy(subRows(props.group), sort(), valueOf, currentLanguage()),
  );
  return (
    <table class={styles.table} {...columns.attrs()}>
      <ColumnWidths columns={columns} />
      <Head sort={sort()} onSort={setSort} />
      <tbody>
        <For each={sorted()}>
          {(sub) => <SubRow row={sub.row} path={sub.path} onSelect={props.onSelect} />}
        </For>
      </tbody>
    </table>
  );
}

/** Queues a scan for every sub project; the server runs them one behind the other. */
function scanAll(group: GroupInfo): void {
  for (const sub of group.subs) {
    void rescanProject(sub.project);
  }
}

/** The buttons in the head of the page: scan all, add a sub project and remove. */
function Actions(props: {
  row: ProjectRow;
  group: GroupInfo;
  onAdd: () => void;
  onRemove: (id: number, subs?: SubsChoice) => Promise<boolean>;
}) {
  return (
    <>
      <Button onClick={() => scanAll(props.group)}>{t(I18N_KEYS.PROJECTS_MAIN_SCAN_ALL)}</Button>
      <PrimaryButton onClick={props.onAdd}>{t(I18N_KEYS.PROJECTS_MAIN_ADD_SUB)}</PrimaryButton>
      <RemoveAction row={props.row} onRemove={(subs) => props.onRemove(props.row.id, subs)} />
    </>
  );
}

/** The page of a main project (mock 108 B): its sub projects with their state, "Scan all" and "Add
 * sub project", and the note that the main project has no symbols of its own. */
export function MainProjectPage(props: {
  row: ProjectRow;
  group: GroupInfo;
  onSelect: (id: number) => void;
  onRemove: (id: number, subs?: SubsChoice) => Promise<boolean>;
}) {
  const [adding, setAdding] = createSignal(false);
  return (
    <section class={styles.page}>
      <div class={styles.head}>
        <div class={styles.title}>
          <h2 class={styles.name}>
            {props.row.name} <Pill compact>{t(I18N_KEYS.PROJECTS_MAIN_LABEL)}</Pill>
          </h2>
          <p class={styles.source}>{sourceLine(props.row)}</p>
        </div>
        <Actions {...props} onAdd={() => setAdding(true)} />
      </div>
      <h3 class={styles.heading}>{t(I18N_KEYS.PROJECTS_MAIN_SUBS_TITLE)}</h3>
      <SubTable group={props.group} onSelect={props.onSelect} />
      <NoticeBox class={styles.note} text={t(I18N_KEYS.PROJECTS_MAIN_NOTE)} />
      <Show when={adding()}>
        <GroupDialog
          source={{
            source: props.row.location,
            branch: props.row.branch ?? DEFAULT_BRANCH,
            credential: "",
            project: props.row.id,
            taken: props.group.subs.map((sub) => sub.path),
          }}
          target={{ kind: GROUP_TARGET.existing, main: props.row.id }}
          mainName={props.row.name}
          onClose={() => setAdding(false)}
        />
      </Show>
    </section>
  );
}
