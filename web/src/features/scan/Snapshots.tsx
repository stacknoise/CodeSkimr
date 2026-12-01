import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { compareScans, compareWithCurrent } from "../change/change";
import { count, languageName } from "../projects/format";
import { busyReason } from "../projects/busy";
import { projectsReadCount } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { statusInfo } from "../status/status";
import {
  COMMAND_SNAPSHOTS_LIST,
  COMPARE_PICKS,
  FACT_SEPARATOR,
  SHORT_COMMIT_LENGTH,
  SNAPSHOT_ACTION_PX,
  SNAPSHOT_COLUMNS,
  SNAPSHOT_SPAN,
  SNAPSHOT_TABLE_KEY,
} from "./consts";
import { moment, snapshotNumber } from "./moment";
import { snapshotOrder, snapshotValue, sortSnapshotsBy } from "./order";
import { StepList } from "./StepTimes";
import type { SnapshotEntry, SnapshotLanguage, SnapshotListAnswer } from "./types";
import styles from "./Lists.module.css";

const columns = createTableColumns(
  SNAPSHOT_TABLE_KEY,
  SNAPSHOT_COLUMNS.map((column) => column.id),
  SNAPSHOT_ACTION_PX,
);

/** The ticks that still name a kept snapshot: the next scan can delete a ticked one, and a tick
 * for a snapshot that is gone must not count towards the two of a comparison. */
export function keptTicks(
  ticked: readonly number[],
  snapshots: readonly SnapshotEntry[],
): readonly number[] {
  return ticked.filter((id) => snapshots.some((entry) => entry.snapshot === id));
}

/** The state of the two ticks and of the open rows of the list. */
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
      <table class={styles.inner}>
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
    <button
      type="button"
      class={styles.compare}
      disabled={reason() !== undefined}
      title={reason() ?? t(I18N_KEYS.SCAN_HISTORY_COMPARE_TITLE)}
      onClick={() => compareWithCurrent(props.row.id, props.entry.scan)}
    >
      {t(I18N_KEYS.SCAN_HISTORY_COMPARE)}
    </button>
  );
}

/** The first cell of a snapshot: the arrow that folds it open, the tick for the comparison, the
 * time and, on the newest one, the mark "current". */
function FirstCell(props: { entry: SnapshotEntry; newest: boolean; picks: Picks; full: boolean }) {
  const id = () => props.entry.snapshot;
  const open = () => props.picks.opened().has(id());
  const ticked = () => props.picks.ticked().includes(id());
  const blocked = () => !ticked() && props.full;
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
        disabled={blocked()}
        aria-label={t(I18N_KEYS.SCAN_SNAPSHOTS_PICK, { snapshot: snapshotNumber(id()) })}
        title={blocked() ? t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_PICK_TWO) : undefined}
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
function Cells(props: {
  row: ProjectRow;
  entry: SnapshotEntry;
  newest: boolean;
  picks: Picks;
  full: boolean;
}) {
  const lang = () => currentLanguage();
  return (
    <tr class={props.newest ? styles.current : undefined}>
      <FirstCell {...props} />
      <td class={styles.number}>
        {props.entry.commit?.slice(0, SHORT_COMMIT_LENGTH) ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}
      </td>
      <td class={styles.number}>
        {props.entry.files_changed === null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : count(props.entry.files_changed, lang())}
      </td>
      <td class={styles.number}>{count(props.entry.files, lang())}</td>
      <td class={styles.number}>{count(props.entry.symbols, lang())}</td>
      <td class={styles.number}>{count(props.entry.scans.length, lang())}</td>
      <td class={styles.action}>
        <Compare row={props.row} entry={props.entry} newest={props.newest} />
      </td>
    </tr>
  );
}

/** One snapshot; an open one is followed by its details (mock 70 a3). */
function Row(props: {
  row: ProjectRow;
  entry: SnapshotEntry;
  newest: boolean;
  picks: Picks;
  full: boolean;
}) {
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

/** The button that compares the two ticked snapshots, the older one as the base. */
function CompareTicked(props: {
  row: ProjectRow;
  snapshots: readonly SnapshotEntry[];
  ticked: readonly number[];
}) {
  const reason = () =>
    busyReason(props.row.id) ??
    (props.ticked.length === COMPARE_PICKS
      ? undefined
      : t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_PICK_TWO));
  const run = () => {
    const [older, newer] = props.snapshots
      .filter((entry) => props.ticked.includes(entry.snapshot))
      .sort((a, b) => a.snapshot - b.snapshot);
    if (older !== undefined && newer !== undefined) {
      compareScans(props.row.id, older.scan, newer.scan);
    }
  };
  return (
    <button
      type="button"
      class={styles.compare}
      disabled={reason() !== undefined}
      title={reason() ?? t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_SELECTED_HINT)}
      onClick={run}
    >
      {t(I18N_KEYS.SCAN_SNAPSHOTS_COMPARE_SELECTED)}
    </button>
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
        trailing={<th aria-label={t(I18N_KEYS.SCAN_HISTORY_COMPARE)} />}
      />
    </thead>
  );
}

/** The table of the stored snapshots. */
function Table(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  const sorted = createMemo(() =>
    sortedBy(props.snapshots, snapshotOrder(), snapshotValue, currentLanguage()),
  );
  const picks = createPicks(() => props.snapshots);
  const newest = () => props.snapshots[0]?.snapshot;
  return (
    <>
      <div class={styles.title}>
        <CompareTicked row={props.row} snapshots={props.snapshots} ticked={picks.ticked()} />
      </div>
      <div class={styles.wrap}>
        <table class={styles.table} style={columns.style()}>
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
                  full={picks.ticked().length >= COMPARE_PICKS}
                />
              )}
            </For>
          </tbody>
        </table>
      </div>
    </>
  );
}

/** The stored snapshots of the project, newest first (ADR 0155, mock 70 a3): a row folds open to
 * the languages and the steps of writing, two ticks select the snapshots to compare. The list is
 * read again when the newest scan changes, as the list of the last scans is. */
export function Snapshots(props: { row: ProjectRow }) {
  const source = createMemo(() => ({
    project: props.row.id,
    snapshot: props.row.scan?.snapshot ?? null,
    created: props.row.scan?.created ?? null,
    running: props.row.running,
    reads: projectsReadCount(),
  }));
  const [answer] = createResource(source, (input) =>
    runCommand<SnapshotListAnswer>(COMMAND_SNAPSHOTS_LIST, { project: input.project }),
  );
  return (
    <section class={styles.history} aria-label={t(I18N_KEYS.SCAN_SNAPSHOTS_TITLE)}>
      <Show when={answer.error}>
        <div class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_SNAPSHOTS_FAILED)}
        </div>
      </Show>
      <Show when={answer.error ? undefined : answer.latest}>
        {(list) => (
          <>
            <div class={styles.title}>
              <h3>{t(I18N_KEYS.SCAN_SNAPSHOTS_TITLE)}</h3>
              <span class={styles.keep}>
                {t(I18N_KEYS.SCAN_SNAPSHOTS_COUNT, { count: list().snapshots.length })}
              </span>
            </div>
            <Show
              when={list().snapshots.length > 0}
              fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_SNAPSHOTS_EMPTY)}</div>}
            >
              <Table row={props.row} snapshots={list().snapshots} />
            </Show>
          </>
        )}
      </Show>
    </section>
  );
}
