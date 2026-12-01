import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { compareWithCurrent } from "../change/change";
import { ago, count, seconds } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import {
  COMMAND_SCANS_LIST,
  HISTORY_ACTION_PX,
  HISTORY_COLUMNS,
  HISTORY_TABLE_KEY,
  MS_PER_SECOND,
  NOTE_SEPARATOR,
  SECONDS_UNIT,
} from "./consts";
import { projectsReadCount } from "../projects/projects";
import { statusInfo } from "../status/status";
import { moment } from "./moment";
import { historyOrder, modeText, historyValue, sortHistoryBy } from "./order";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { StepList } from "./StepTimes";
import type { ScanEntry, ScanHistoryAnswer } from "./types";
import styles from "./History.module.css";

const columns = createTableColumns(
  HISTORY_TABLE_KEY,
  HISTORY_COLUMNS.map((column) => column.id),
  HISTORY_ACTION_PX,
);

/** A duration in milliseconds as "2,4 s", or a dash for a scan stored before it was kept. */
function took(ms: number | null): string {
  return ms === null
    ? t(I18N_KEYS.SCAN_UNAVAILABLE)
    : `${seconds(ms / MS_PER_SECOND, currentLanguage())}${SECONDS_UNIT}`;
}

/** One figure above the table. */
function Card(props: { label: string; value: string; note: string }) {
  return (
    <div class={styles.card}>
      <span class={styles.cardLabel}>{props.label}</span>
      <strong class={styles.cardValue}>{props.value}</strong>
      <span class={styles.cardNote}>{props.note}</span>
    </div>
  );
}

/** The cards over the list: the newest scan, its files and the average of the list. */
function Cards(props: { answer: ScanHistoryAnswer }) {
  const newest = () => props.answer.scans[0];
  const lang = () => currentLanguage();
  return (
    <Show when={newest()}>
      {(scan) => (
        <div class={styles.cards}>
          <Card
            label={t(I18N_KEYS.SCAN_HISTORY_LAST)}
            value={took(scan().duration_ms)}
            note={[ago(scan().created, Date.now(), lang()), modeText(scan().mode)].join(
              NOTE_SEPARATOR,
            )}
          />
          <Card
            label={t(I18N_KEYS.SCAN_HISTORY_COLUMN_FILES)}
            value={count(scan().files, lang())}
            note={
              scan().files_changed === null
                ? t(I18N_KEYS.SCAN_UNAVAILABLE)
                : t(I18N_KEYS.SCAN_HISTORY_FILES_CHANGED, { count: scan().files_changed ?? 0 })
            }
          />
          <Card
            label={t(I18N_KEYS.SCAN_HISTORY_AVERAGE)}
            value={took(props.answer.average_ms)}
            note={t(I18N_KEYS.SCAN_HISTORY_AVERAGE_HINT, { count: props.answer.scans.length })}
          />
        </div>
      )}
    </Show>
  );
}

/** The button in front of a scan that folds its steps of saving open and shut. A scan stored
 * without steps (an incremental one, or one from an older version) has nothing to open: it gets
 * an empty place of the same width, so the times stay in line, and the reason as its tooltip. */
function Toggle(props: { scan: ScanEntry; open: boolean; onToggle: () => void }) {
  const none = () => props.scan.steps.length === 0;
  const title = () =>
    t(props.open ? I18N_KEYS.SCAN_HISTORY_STEPS_HIDE : I18N_KEYS.SCAN_HISTORY_STEPS_SHOW);
  return (
    <Show
      when={!none()}
      fallback={<span class={styles.toggle} title={t(I18N_KEYS.SCAN_HISTORY_STEPS_NONE)} />}
    >
      <DisclosureButton
        open={props.open}
        title={title()}
        classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
        onToggle={props.onToggle}
      />
    </Show>
  );
}

/** The button that compares a scan with the current one. */
function Compare(props: { project: number; scan: ScanEntry; newest: boolean }) {
  return (
    <button
      type="button"
      class={styles.compare}
      disabled={props.newest}
      title={t(
        props.newest
          ? I18N_KEYS.SCAN_HISTORY_COMPARE_CURRENT
          : I18N_KEYS.SCAN_HISTORY_COMPARE_TITLE,
      )}
      onClick={() => compareWithCurrent(props.project, props.scan.scan)}
    >
      {t(I18N_KEYS.SCAN_HISTORY_COMPARE)}
    </button>
  );
}

/** The version of the program that made a scan; one of another version than the running program
 * is marked as older or newer, since its results can differ (mock 62 a). A scan stored before the
 * version was kept shows a dash. */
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

/** The cells of one scan; the newest scan carries the mark "current". */
function Cells(props: {
  project: number;
  scan: ScanEntry;
  newest: boolean;
  open: boolean;
  onToggle: () => void;
}) {
  const lang = () => currentLanguage();
  return (
    <tr class={props.newest ? styles.current : undefined}>
      <td>
        <Toggle scan={props.scan} open={props.open} onToggle={props.onToggle} />
        {moment(props.scan.created)}
        <Show when={props.newest}>
          <span class={styles.badge}>{t(I18N_KEYS.SCAN_HISTORY_CURRENT)}</span>
        </Show>
      </td>
      <td>{modeText(props.scan.mode)}</td>
      <td>
        <Version version={props.scan.program_version} />
      </td>
      <td class={styles.number}>{took(props.scan.duration_ms)}</td>
      <td class={styles.number}>{count(props.scan.files, lang())}</td>
      <td class={styles.number}>
        {props.scan.files_changed === null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : count(props.scan.files_changed, lang())}
      </td>
      <td class={styles.action}>
        <Compare project={props.project} scan={props.scan} newest={props.newest} />
      </td>
    </tr>
  );
}

/** One row of the table; an open row is followed by the steps of saving of that scan (mock 50 a). */
function Row(props: {
  project: number;
  scan: ScanEntry;
  newest: boolean;
  open: boolean;
  onToggle: () => void;
}) {
  return (
    <>
      <Cells {...props} />
      <Show when={props.open && props.scan.steps.length > 0}>
        <tr class={styles.stepsRow}>
          <td colspan={HISTORY_COLUMNS.length + 1}>
            <div class={styles.steps}>
              <div class={styles.stepsTitle}>{t(I18N_KEYS.SCAN_STEPS_TITLE)}</div>
              <StepList steps={props.scan.steps} />
            </div>
          </td>
        </tr>
      </Show>
    </>
  );
}

/** The scans whose steps are open: none at first; they stay open while the list is sorted or
 * read again. */
function createOpened() {
  const [opened, setOpened] = createSignal<ReadonlySet<number>>(new Set());
  const toggle = (scan: number) =>
    setOpened((now) => {
      const next = new Set(now);
      if (!next.delete(scan)) next.add(scan);
      return next;
    });
  return { opened, toggle };
}

/** The table of the scans. */
function Table(props: { project: number; scans: readonly ScanEntry[] }) {
  const sorted = createMemo(() =>
    sortedBy(props.scans, historyOrder(), historyValue, currentLanguage()),
  );
  const newest = () => props.scans[0]?.scan;
  const { opened, toggle } = createOpened();
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <ColumnWidths columns={columns} />
        <thead>
          <SortHeads
            columns={columns}
            heads={HISTORY_COLUMNS}
            sort={historyOrder()}
            onSort={sortHistoryBy}
            numberClass={styles.number}
            trailing={<th aria-label={t(I18N_KEYS.SCAN_HISTORY_COMPARE)} />}
          />
        </thead>
        <tbody>
          <For each={sorted()}>
            {(scan) => (
              <Row
                project={props.project}
                scan={scan}
                newest={scan.scan === newest()}
                open={opened().has(scan.scan)}
                onToggle={() => toggle(scan.scan)}
              />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The title of the list and how many scans the project keeps. */
function Title(props: { keep: number; scans: ScanEntry[] }) {
  const states = () => new Set(props.scans.map((scan) => scan.snapshot)).size;
  return (
    <div class={styles.title}>
      <h3>{t(I18N_KEYS.SCAN_RECENT_TITLE)}</h3>
      <span class={styles.keep} title={t(I18N_KEYS.SCAN_HISTORY_KEEP_HINT)}>
        {t(I18N_KEYS.SCAN_HISTORY_KEEP, {
          scans: props.scans.length,
          states: states(),
          keep: props.keep,
        })}
      </span>
    </div>
  );
}

/** The last scans of the project, newest first, with the duration of each and the files it
 * changed (ADR 0097, mock 28 a). The list is read again when the newest scan changes and whenever the list of projects was read, since a scan without changes alters no value of the row. */
export function History(props: { row: ProjectRow }) {
  const source = createMemo(() => ({
    project: props.row.id,
    snapshot: props.row.scan?.snapshot ?? null,
    created: props.row.scan?.created ?? null,
    running: props.row.running,
    reads: projectsReadCount(),
  }));
  const [answer] = createResource(source, (input) =>
    runCommand<ScanHistoryAnswer>(COMMAND_SCANS_LIST, { project: input.project }),
  );
  return (
    <section class={styles.history} aria-label={t(I18N_KEYS.SCAN_RECENT_TITLE)}>
      <Show when={answer.error}>
        <div class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_HISTORY_FAILED)}
        </div>
      </Show>
      <Show when={answer.error ? undefined : answer.latest}>
        {(list) => (
          <>
            <Cards answer={list()} />
            <Title keep={list().keep} scans={list().scans} />
            <Show
              when={list().scans.length > 0}
              fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_HISTORY_EMPTY)}</div>}
            >
              <Table project={props.row.id} scans={list().scans} />
            </Show>
          </>
        )}
      </Show>
    </section>
  );
}
