import { createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { bindSortToAddress } from "../../shared/table/addressSort";
import { compareScans } from "../change/change";
import { failed, type Failure } from "../explorer/failure";
import { busyReason } from "../projects/busy";
import { refreshProjects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import {
  COMMAND_RELEASES_CLEAR,
  COMMAND_RELEASES_LIST,
  COMMAND_SNAPSHOTS_LIST,
  FACT_SEPARATOR,
  RELEASE_ACTION_PX,
  RELEASE_COLUMNS,
  RELEASE_FLAG,
  RELEASE_FLAG_GAP,
  RELEASE_TABLE_KEY,
} from "./consts";
import { ListSection, type ListTexts } from "./ListSection";
import { createProjectList } from "./listSource";
import { moment } from "./moment";
import { FailureNote } from "./FailureNote";
import { ReleaseDeleteDialog } from "./ReleaseDeleteDialog";
import { releaseSortOrder, releaseValue, sortReleasesBy } from "./order";
import { originText, releaseBefore, releaseOrder, scanOf } from "./releaseList";
import type { ReleaseEntry, ReleaseListAnswer, SnapshotEntry, SnapshotListAnswer } from "./types";
import styles from "./Lists.module.css";

const columns = createTableColumns(
  RELEASE_TABLE_KEY,
  RELEASE_COLUMNS.map((column) => column.id),
  RELEASE_ACTION_PX,
);

const RELEASE_TEXTS: ListTexts = {
  title: I18N_KEYS.RELEASE_TITLE,
  count: I18N_KEYS.RELEASE_COUNT,
  failed: I18N_KEYS.RELEASE_FAILED,
  empty: I18N_KEYS.TABLE_EMPTY,
  hint: I18N_KEYS.RELEASE_HINT,
};

/** The scope of a release: its files and symbols. */
function scopeText(release: ReleaseEntry): string {
  return [
    t(I18N_KEYS.RELEASE_SCOPE_FILES, { count: release.files }),
    t(I18N_KEYS.RELEASE_SCOPE_SYMBOLS, { count: release.symbols }),
  ].join(FACT_SEPARATOR);
}

/** The button that compares a release with the release before it, which the view Change takes as
 * the base. It is off for the oldest release and while a scan runs. */
function Compare(props: {
  row: ProjectRow;
  release: ReleaseEntry;
  releases: readonly ReleaseEntry[];
  snapshots: readonly SnapshotEntry[];
}) {
  const earlier = () => releaseBefore(props.releases, props.release);
  const scans = () => {
    const base = earlier();
    return {
      base: base === undefined ? undefined : scanOf(props.snapshots, base.snapshot),
      target: scanOf(props.snapshots, props.release.snapshot),
    };
  };
  const reason = () =>
    earlier() === undefined ? t(I18N_KEYS.RELEASE_COMPARE_FIRST) : busyReason(props.row.id);
  const run = () => {
    const { base, target } = scans();
    if (base !== undefined && target !== undefined) compareScans(props.row.id, base, target);
  };
  return (
    <Button
      small
      disabled={reason() !== undefined || scans().base === undefined}
      title={reason() ?? t(I18N_KEYS.RELEASE_COMPARE_TITLE)}
      onClick={run}
    >
      {t(I18N_KEYS.RELEASE_COMPARE)}
    </Button>
  );
}

/** The state of "Take name off": the call and its failure. */
function createClearing(project: number) {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const run = async (release: ReleaseEntry) => {
    setFailure(null);
    try {
      await runCommand(COMMAND_RELEASES_CLEAR, { project, snapshot: release.snapshot });
      await refreshProjects();
    } catch (error) {
      setFailure(failed(error));
    }
  };
  return { failure, run };
}

type Clearing = ReturnType<typeof createClearing>;

/** The buttons of a release: compare it with the one before, take its name off, delete it. */
function Buttons(props: {
  row: ProjectRow;
  release: ReleaseEntry;
  releases: readonly ReleaseEntry[];
  snapshots: readonly SnapshotEntry[];
  clearing: Clearing;
  onDelete: (release: ReleaseEntry) => void;
}) {
  return (
    <div class={styles.buttons}>
      <Compare {...props} />
      <Button
        small
        title={t(I18N_KEYS.RELEASE_CLEAR_TITLE)}
        onClick={() => void props.clearing.run(props.release)}
      >
        {t(I18N_KEYS.RELEASE_CLEAR)}
      </Button>
      <Button
        small
        title={t(I18N_KEYS.RELEASE_DELETE_TITLE)}
        onClick={() => props.onDelete(props.release)}
      >
        {t(I18N_KEYS.RELEASE_DELETE)}
      </Button>
    </div>
  );
}

/** One release: the flag with the name (and the note under it), the time, the origin, the scope
 * and the buttons. */
function Row(props: {
  row: ProjectRow;
  release: ReleaseEntry;
  releases: readonly ReleaseEntry[];
  snapshots: readonly SnapshotEntry[];
  clearing: Clearing;
  onDelete: (release: ReleaseEntry) => void;
}) {
  const tag = () =>
    props.snapshots.find((entry) => entry.snapshot === props.release.snapshot)?.tag ?? null;
  return (
    <tr>
      <td title={props.release.note ?? undefined}>
        <span class={styles.flag} role="img" aria-label={t(I18N_KEYS.RELEASE_FLAG)}>
          {RELEASE_FLAG}
        </span>
        {RELEASE_FLAG_GAP}
        <strong>{props.release.name}</strong>
      </td>
      <td>{moment(props.release.created)}</td>
      <td class={styles.number}>{originText(props.release, tag())}</td>
      <td>{scopeText(props.release)}</td>
      <td class={styles.action}>
        <Buttons {...props} />
      </td>
    </tr>
  );
}

/** The head row: a label and a handle for every column, and the column of buttons. */
function Head() {
  return (
    <thead>
      <SortHeads
        columns={columns}
        heads={RELEASE_COLUMNS}
        sort={releaseSortOrder()}
        onSort={sortReleasesBy}
        numberClass={styles.number}
      />
    </thead>
  );
}

/** The releases in the order the head asks for; without a sort, newest first. */
function sortedReleases(releases: readonly ReleaseEntry[]): ReleaseEntry[] {
  return sortedBy(releaseOrder(releases), releaseSortOrder(), releaseValue, currentLanguage());
}

/** The rows of the releases. */
function Rows(props: {
  row: ProjectRow;
  releases: readonly ReleaseEntry[];
  snapshots: readonly SnapshotEntry[];
  clearing: Clearing;
  onDelete: (release: ReleaseEntry) => void;
}) {
  return (
    <For each={sortedReleases(props.releases)}>
      {(release) => <Row {...props} release={release} />}
    </For>
  );
}

/** The table of the releases, newest first, with the question before one is deleted. */
function Table(props: {
  row: ProjectRow;
  releases: readonly ReleaseEntry[];
  snapshots: readonly SnapshotEntry[];
}) {
  bindSortToAddress(RELEASE_TABLE_KEY, releaseSortOrder, sortReleasesBy);
  const [asking, setAsking] = createSignal<ReleaseEntry | null>(null);
  const clearing = createClearing(props.row.id);
  return (
    <>
      <Show when={clearing.failure()}>
        {(problem) => <FailureNote failure={problem()} general={I18N_KEYS.RELEASE_CLEAR_FAILED} />}
      </Show>
      <div class={`${styles.wrap} ${styles.scroll}`}>
        <table class={styles.table} {...columns.attrs()}>
          <ColumnWidths columns={columns} />
          <Head />
          <tbody>
            <Rows {...props} clearing={clearing} onDelete={setAsking} />
          </tbody>
        </table>
      </div>
      <Show when={asking()}>
        {(release) => (
          <ReleaseDeleteDialog
            project={props.row.id}
            release={release()}
            newest={props.snapshots[0]?.snapshot === release().snapshot}
            onClose={() => setAsking(null)}
          />
        )}
      </Show>
    </>
  );
}

/** The releases of the project (ADR 0290, mock 146 a), above the stored snapshots: a release is a
 * snapshot with a name that is kept until it is deleted by hand. */
export function Releases(props: { row: ProjectRow }) {
  const answer = createProjectList<ReleaseListAnswer>(() => props.row, COMMAND_RELEASES_LIST);
  const snapshots = createProjectList<SnapshotListAnswer>(() => props.row, COMMAND_SNAPSHOTS_LIST);
  return (
    <ListSection answer={answer} texts={RELEASE_TEXTS} entries={(list) => list.releases.length}>
      {(list) => (
        <Table
          row={props.row}
          releases={list().releases}
          snapshots={snapshots.latest?.snapshots ?? []}
        />
      )}
    </ListSection>
  );
}
