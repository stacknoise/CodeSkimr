import { createMemo, createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { refreshProjects } from "../projects/projects";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { compareScans, compareWithCurrent } from "../change/change";
import { count, languageName } from "../projects/format";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { busyReason } from "../projects/busy";
import type { ProjectRow } from "../projects/types";
import { statusInfo } from "../status/status";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import {
  COMMAND_SNAPSHOTS_DELETE,
  COMMAND_SNAPSHOTS_LIST,
  COMPARE_PICKS,
  FACT_SEPARATOR,
  SHORT_COMMIT_LENGTH,
  SNAPSHOT_ACTION_PX,
  SNAPSHOT_COLUMNS,
  SNAPSHOT_SPAN,
  SNAPSHOT_TABLE_KEY,
} from "./consts";
import { createCommandRun } from "./commandRun";
import { failed, type Failure } from "../explorer/failure";
import { ChangeSince } from "./ChangeSince";
import { ListSection, type ListTexts } from "./ListSection";
import { createProjectList } from "./listSource";
import { moment, snapshotNumber } from "./moment";
import { openReleaseOf } from "./releaseRequest";
import { snapshotOrder, snapshotValue, sortSnapshotsBy } from "./order";
import { StepList } from "./StepTimes";
import type { SnapshotEntry, SnapshotLanguage, SnapshotListAnswer } from "./types";
import styles from "./Lists.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  SNAPSHOT_TABLE_KEY,
  SNAPSHOT_COLUMNS.map((column) => column.id),
  SNAPSHOT_ACTION_PX,
);

/** The ticks that still name a kept snapshot: a deleted or hidden snapshot must not count towards
 * the two of a comparison or stay in the list of those to delete. */
export function keptTicks(
  ticked: readonly number[],
  snapshots: readonly SnapshotEntry[],
): readonly number[] {
  return ticked.filter((id) => snapshots.some((entry) => entry.snapshot === id));
}

/** The state of the ticks (any number: two compare, any can be deleted) and of the open rows. */
function createPicks(snapshots: () => readonly SnapshotEntry[]) {
  const [opened, setOpened] = createSignal<ReadonlySet<number>>(new Set());
  const [marked, setTicked] = createSignal<readonly number[]>([]);
  const ticked = () => keptTicks(marked(), snapshots());
  const toggle = (snapshot: number) =>
    setOpened((now) => {
      const next = new Set(now);
      if (!next.delete(snapshot)) next.add(snapshot);
      return next;
    });
  const tick = (snapshot: number) =>
    setTicked((now) =>
      now.includes(snapshot) ? now.filter((id) => id !== snapshot) : [...now, snapshot],
    );
  return { opened, ticked, toggle, tick };
}

type Picks = ReturnType<typeof createPicks>;

/** The version of the program that made a snapshot; one of another version than the running
 * program is marked, since its results can differ (mock 62 a). */
function Version(props: { version: string | null }) {
  const running = () => statusInfo()?.version;
  const other = () =>
    props.version !== null && running() !== undefined && props.version !== running();
  return (
    <Show when={props.version} fallback={t(I18N_KEYS.SCAN_UNAVAILABLE)}>
      {(version) => (
        <Show when={other()} fallback={version()}>
          <Pill
            tone={TONE.warn}
            title={t(I18N_KEYS.SCAN_HISTORY_VERSION_OTHER, { version: running() ?? "" })}
          >
            {version()}
          </Pill>
        </Show>
      )}
    </Show>
  );
}

/** The line over the details: who made the snapshot, who confirmed it and with which version. */
function Facts(props: { entry: SnapshotEntry }) {
  return (
    <p class={styles.facts}>
      {t(I18N_KEYS.SCAN_SNAPSHOTS_CREATED_BY, { when: moment(props.entry.created) })}
      {FACT_SEPARATOR}
      <Show when={props.entry.last_confirmed} fallback={t(I18N_KEYS.SCAN_SNAPSHOTS_NOT_CONFIRMED)}>
        {(last) =>
          t(I18N_KEYS.SCAN_SNAPSHOTS_CONFIRMED, {
            count: props.entry.confirmed,
            when: moment(last()),
          })
        }
      </Show>
      {FACT_SEPARATOR}
      {t(I18N_KEYS.SCAN_SNAPSHOTS_VERSION)} <Version version={props.entry.program_version} />
    </p>
  );
}

/** The languages of a snapshot with their files, lines and symbols. */
function LanguageTable(props: { languages: readonly SnapshotLanguage[] }) {
  const lang = () => currentLanguage();
  return (
    <div>
      <div class={styles.detailTitle}>{t(I18N_KEYS.SCAN_SNAPSHOTS_LANGUAGES)}</div>
      <table data-plain="" class={styles.inner}>
        <thead>
          <tr>
            <th>{t(I18N_KEYS.SCAN_COLUMN_LANGUAGE)}</th>
            <th>{t(I18N_KEYS.SCAN_HISTORY_COLUMN_FILES)}</th>
            <th>{t(I18N_KEYS.SCAN_SNAPSHOTS_COLUMN_LINES)}</th>
            <th>{t(I18N_KEYS.SCAN_COLUMN_SYMBOLS)}</th>
          </tr>
        </thead>
        <tbody>
          <For each={props.languages}>
            {(share) => (
              <tr>
                <td>{languageName(share.language)}</td>
                <td>{count(share.files, lang())}</td>
                <td>{count(share.loc, lang())}</td>
                <td>{count(share.symbols, lang())}</td>
              </tr>
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** What is open of a snapshot: the scans that made and confirmed it, its version, its languages
 * and the time per step of writing it. */
function Detail(props: { entry: SnapshotEntry }) {
  return (
    <div class={styles.detail}>
      <Facts entry={props.entry} />
      <div class={styles.detailTables}>
        <LanguageTable languages={props.entry.languages} />
        <Show
          when={props.entry.steps.length > 0}
          fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_HISTORY_STEPS_NONE)}</div>}
        >
          <div>
            <div class={styles.detailTitle}>{t(I18N_KEYS.SCAN_STEPS_TITLE)}</div>
            <StepList steps={props.entry.steps} />
          </div>
        </Show>
      </div>
    </div>
  );
}

/** The button that compares a snapshot with the current one. */
function Compare(props: { row: ProjectRow; entry: SnapshotEntry; newest: boolean }) {
  const reason = () =>
    props.newest ? t(I18N_KEYS.SCAN_HISTORY_COMPARE_CURRENT) : busyReason(props.row.id);
  return (
    <Button
      small
      disabled={reason() !== undefined}
      title={reason() ?? t(I18N_KEYS.SCAN_HISTORY_COMPARE_TITLE)}
      onClick={() => compareWithCurrent(props.row.id, props.entry.scan)}
    >
      {t(I18N_KEYS.SCAN_HISTORY_COMPARE)}
    </Button>
  );
}

/** The action "Make release": opens the dialog with this snapshot chosen (ADR 0290). */
function MakeRelease(props: { snapshot: number }) {
  return (
    <Button
      small
      title={t(I18N_KEYS.RELEASE_MAKE_TITLE)}
      onClick={() => openReleaseOf(props.snapshot)}
    >
      {t(I18N_KEYS.RELEASE_MAKE)}
    </Button>
  );
}

/** The first cell of a snapshot: the arrow that folds it open, the tick for the comparison, the
 * time and, on the newest one, the mark "current". */
function FirstCell(props: { entry: SnapshotEntry; newest: boolean; picks: Picks }) {
  const id = () => props.entry.snapshot;
  const open = () => props.picks.opened().has(id());
  const ticked = () => props.picks.ticked().includes(id());
  return (
    <td>
      <DisclosureButton
        open={open()}
        title={t(open() ? I18N_KEYS.SCAN_HISTORY_STEPS_HIDE : I18N_KEYS.SCAN_HISTORY_STEPS_SHOW)}
        classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
        onToggle={() => props.picks.toggle(id())}
      />
      <input
        type="checkbox"
        class={styles.pick}
        checked={ticked()}
        aria-label={t(I18N_KEYS.SCAN_SNAPSHOTS_PICK, { snapshot: snapshotNumber(id()) })}
        onChange={() => props.picks.tick(id())}
      />
      {moment(props.entry.created)}
      <Show when={props.newest}>
        <span class={styles.badge}>{t(I18N_KEYS.SCAN_HISTORY_CURRENT)}</span>
      </Show>
    </td>
  );
}

/** The cells of one snapshot; the newest one carries the mark "current". */
function Cells(props: { row: ProjectRow; entry: SnapshotEntry; newest: boolean; picks: Picks }) {
  const lang = () => currentLanguage();
  return (
    <tr class={props.newest ? styles.current : undefined}>
      <FirstCell {...props} />
      <td class={styles.number}>{props.entry.branch ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}</td>
      <td class={styles.number}>
        {props.entry.commit?.slice(0, SHORT_COMMIT_LENGTH) ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}
      </td>
      <td class={styles.number}>{props.entry.tag ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}</td>
      <td class={styles.number}>
        {props.entry.files_changed === null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : count(props.entry.files_changed, lang())}
      </td>
      <td class={styles.number}>{count(props.entry.files, lang())}</td>
      <td class={styles.number}>{count(props.entry.symbols, lang())}</td>
      <td class={styles.number}>{count(props.entry.scans.length, lang())}</td>
      <td class={styles.action}>
        <div class={styles.buttons}>
          <Compare row={props.row} entry={props.entry} newest={props.newest} />
          <MakeRelease snapshot={props.entry.snapshot} />
        </div>
      </td>
    </tr>
  );
}

/** One snapshot; an open one is followed by its details (mock 70 a3). */
function Row(props: { row: ProjectRow; entry: SnapshotEntry; newest: boolean; picks: Picks }) {
  return (
    <>
      <Cells {...props} />
      <Show when={props.picks.opened().has(props.entry.snapshot)}>
        <tr class={styles.stepsRow}>
          <td colspan={SNAPSHOT_SPAN}>
            <Detail entry={props.entry} />
          </td>
        </tr>
      </Show>
    </>
  );
}

/** The button that compares the ticked snapshots: the oldest is the base, the newest the target and
 * the ones between them join the target (ADR 0278). */
function CompareTicked(props: {
  row: ProjectRow;
  snapshots: readonly SnapshotEntry[];
  ticked: readonly number[];
}) {
  const reason = () =>
    busyReason(props.row.id) ??
    (props.ticked.length >= COMPARE_PICKS
      ? undefined
      : t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_PICK_TWO));
  const run = () => {
    const [older, ...newer] = props.snapshots
      .filter((entry) => props.ticked.includes(entry.snapshot))
      .sort((a, b) => a.snapshot - b.snapshot);
    const last = newer.pop();
    if (older !== undefined && last !== undefined) {
      compareScans(
        props.row.id,
        older.scan,
        last.scan,
        newer.map((entry) => entry.scan),
      );
    }
  };
  return (
    <Button
      small
      disabled={reason() !== undefined}
      title={reason() ?? t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_SELECTED_HINT)}
      onClick={run}
    >
      {t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_SELECTED)}
    </Button>
  );
}

/** The inline question before snapshots are deleted for good, with the button that does it. */
function DeleteQuestion(props: {
  count: number;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div class={styles.ask} role="group" aria-label={t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_ASK_TITLE)}>
      <span>{t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_ASK, { count: props.count })}</span>
      <DangerFilledButton small disabled={props.busy} onClick={props.onConfirm}>
        {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_CONFIRM)}
      </DangerFilledButton>
      <Button small onClick={props.onCancel}>
        {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_CANCEL)}
      </Button>
    </div>
  );
}

/** The state of deleting the ticked snapshots: the question, the running call and its failure. */
function createDeletion(project: number, ticked: () => readonly number[]) {
  const [asking, setAsking] = createSignal(false);
  const call = createCommandRun(
    async () => void (await runCommand(COMMAND_SNAPSHOTS_DELETE, { project, snapshots: ticked() })),
    () => {
      setAsking(false);
      void refreshProjects();
    },
  );
  return { asking, setAsking, busy: call.busy, failure: call.failure, run: call.run };
}

/** Why the ticked snapshots cannot be deleted now, or `undefined`: a scan runs, none is ticked, or
 * the newest one is. */
function deleteOffReason(
  project: number,
  newest: number | undefined,
  ticked: readonly number[],
): string | undefined {
  if (busyReason(project) !== undefined) return busyReason(project);
  if (ticked.length === 0) return t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_PICK);
  return newest !== undefined && ticked.includes(newest)
    ? t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_NEWEST)
    : undefined;
}

/** The text of a failed delete: the registered code, else a general one. */
function deleteFailureText(code: ErrorCode | null): string {
  if (code === null) return t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_FAILED);
  return errorText(code);
}

/** What went wrong with deleting, with its code. */
function DeleteFailure(props: { failure: Failure }) {
  return <NoticeBox alert text={deleteFailureText(props.failure.code)} code={props.failure.code} />;
}

/** The button that deletes the ticked snapshots after a question (ADR 0272). It is off while none
 * is ticked, while the newest one is ticked and while a scan runs. */
function DeleteTicked(props: {
  row: ProjectRow;
  newest: number | undefined;
  ticked: readonly number[];
}) {
  const deletion = createDeletion(props.row.id, () => props.ticked);
  const reason = () => deleteOffReason(props.row.id, props.newest, props.ticked);
  return (
    <>
      <Button
        small
        disabled={reason() !== undefined}
        title={reason() ?? t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_HINT)}
        onClick={() => deletion.setAsking(true)}
      >
        {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE)}
      </Button>
      <Show when={deletion.asking() && reason() === undefined}>
        <DeleteQuestion
          count={props.ticked.length}
          busy={deletion.busy()}
          onConfirm={() => void deletion.run()}
          onCancel={() => deletion.setAsking(false)}
        />
      </Show>
      <Show when={deletion.failure()}>{(problem) => <DeleteFailure failure={problem()} />}</Show>
    </>
  );
}

/** The head row: every column sorts and has its handle, the last one is the column of buttons. */
function Head() {
  return (
    <thead>
      <SortHeads
        columns={columns}
        heads={SNAPSHOT_COLUMNS}
        sort={snapshotOrder()}
        onSort={sortSnapshotsBy}
        numberClass={styles.number}
      />
    </thead>
  );
}

/** The table of the stored snapshots. */
function Table(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  bindSortToAddress(SNAPSHOT_TABLE_KEY, snapshotOrder, sortSnapshotsBy);
  const sorted = createMemo(() =>
    sortedBy(props.snapshots, snapshotOrder(), snapshotValue, currentLanguage()),
  );
  const picks = createPicks(() => props.snapshots);
  const newest = () => props.snapshots[0]?.snapshot;
  return (
    <>
      <div class={styles.title}>
        <CompareTicked row={props.row} snapshots={props.snapshots} ticked={picks.ticked()} />
        <DeleteTicked row={props.row} newest={newest()} ticked={picks.ticked()} />
        <ChangeSince row={props.row} snapshots={props.snapshots} />
      </div>
      <div class={`${styles.wrap} ${styles.scroll}`}>
        <table class={styles.table} {...columns.attrs()}>
          <ColumnWidths columns={columns} />
          <Head />
          <tbody>
            <For each={sorted()}>
              {(entry) => (
                <Row
                  row={props.row}
                  entry={entry}
                  newest={entry.snapshot === newest()}
                  picks={picks}
                />
              )}
            </For>
          </tbody>
        </table>
      </div>
    </>
  );
}

const SNAPSHOT_TEXTS: ListTexts = {
  title: I18N_KEYS.SCAN_SNAPSHOTS_TITLE,
  count: I18N_KEYS.SCAN_SNAPSHOTS_COUNT,
  failed: I18N_KEYS.SCAN_SNAPSHOTS_FAILED,
  empty: I18N_KEYS.SCAN_SNAPSHOTS_EMPTY,
};

/** The stored snapshots of the project, newest first (ADR 0155, mock 70 a3): a row folds open to
 * the languages and the steps of writing, two ticks select the snapshots to compare. The list is
 * read again when the newest scan changes, as the list of the last scans is. */
export function Snapshots(props: { row: ProjectRow }) {
  const answer = createProjectList<SnapshotListAnswer>(() => props.row, COMMAND_SNAPSHOTS_LIST);
  return (
    <ListSection answer={answer} texts={SNAPSHOT_TEXTS} entries={(list) => list.snapshots.length}>
      {(list) => <Table row={props.row} snapshots={list().snapshots} />}
    </ListSection>
  );
}
