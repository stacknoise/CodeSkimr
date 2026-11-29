import { createMemo, createResource, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedHead } from "../../shared/table/SortedHead";
import { SCAN_MODE } from "../projects/consts";
import { compareWithCurrent } from "../change/change";
import { ago, count, seconds } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import {
  COMMAND_SCANS_LIST,
  HISTORY_COLUMN,
  HISTORY_COLUMNS,
  HISTORY_TABLE_KEY,
  MS_PER_SECOND,
  NOTE_SEPARATOR,
  SECONDS_UNIT,
} from "./consts";
import { projectsReadCount } from "../projects/projects";
import { moment } from "./moment";
import { StepTimes } from "./StepTimes";
import type { ScanEntry, ScanHistoryAnswer } from "./types";
import styles from "./History.module.css";

const columns = createTableColumns(
  HISTORY_TABLE_KEY,
  HISTORY_COLUMNS.map((column) => column.id),
);

/** A duration in milliseconds as "2,4 s", or a dash for a scan stored before it was kept. */
function took(ms: number | null): string {
  return ms === null
    ? t(I18N_KEYS.SCAN_UNAVAILABLE)
    : `${seconds(ms / MS_PER_SECOND, currentLanguage())}${SECONDS_UNIT}`;
}

function modeText(mode: ScanEntry["mode"]): string {
  return t(
    mode === SCAN_MODE.incremental ? I18N_KEYS.SCAN_MODE_INCREMENTAL : I18N_KEYS.SCAN_MODE_FULL,
  );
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

/** One row of the table: the newest scan carries the mark "current". */
function Row(props: { project: number; scan: ScanEntry; newest: boolean }) {
  const lang = () => currentLanguage();
  return (
    <tr class={props.newest ? styles.current : undefined}>
      <td>
        {moment(props.scan.created)}
        <Show when={props.newest}>
          <span class={styles.badge}>{t(I18N_KEYS.SCAN_HISTORY_CURRENT)}</span>
        </Show>
      </td>
      <td>{modeText(props.scan.mode)}</td>
      <td class={styles.number}>{took(props.scan.duration_ms)}</td>
      <td class={styles.number}>{count(props.scan.files, lang())}</td>
      <td class={styles.number}>
        {props.scan.files_changed === null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : count(props.scan.files_changed, lang())}
      </td>
      <td class={styles.action}>
        <Show when={!props.newest}>
          <button
            type="button"
            class={styles.compare}
            title={t(I18N_KEYS.SCAN_HISTORY_COMPARE_TITLE)}
            onClick={() => compareWithCurrent(props.project, props.scan.scan)}
          >
            {t(I18N_KEYS.SCAN_HISTORY_COMPARE)}
          </button>
        </Show>
      </td>
    </tr>
  );
}

/** The value of a scan in a column; the time is the moment of the scan, every other column a
 * number or the text of the mode. A figure a scan does not have comes last. */
function valueOf(scan: ScanEntry, column: string): string | number | null {
  switch (column) {
    case HISTORY_COLUMN.mode:
      return modeText(scan.mode);
    case HISTORY_COLUMN.duration:
      return scan.duration_ms;
    case HISTORY_COLUMN.files:
      return scan.files;
    case HISTORY_COLUMN.changed:
      return scan.files_changed;
    default:
      return scan.created;
  }
}

/** The table of the scans and the note under it. The newest scan keeps its mark in any order. */
function Table(props: { project: number; scans: readonly ScanEntry[] }) {
  const order = createSorting(() => props.scans, valueOf);
  return (
    <>
      <div class={styles.wrap}>
        <table class={styles.table} style={columns.style()}>
          <SortedHead
            columns={columns}
            heads={HISTORY_COLUMNS}
            order={order}
            numberClass={styles.number}
          />
          <tbody>
            <For each={order.sorted()}>
              {(scan) => (
                <Row project={props.project} scan={scan} newest={scan === props.scans[0]} />
              )}
            </For>
          </tbody>
        </table>
      </div>
      <div class={styles.note}>{t(I18N_KEYS.SCAN_HISTORY_NOTE)}</div>
    </>
  );
}

/** The title of the list and how many scans the project keeps. */
function Title(props: { keep: number }) {
  return (
    <div class={styles.title}>
      <h3>{t(I18N_KEYS.SCAN_RECENT_TITLE)}</h3>
      <span class={styles.keep}>{t(I18N_KEYS.SCAN_HISTORY_KEEP, { count: props.keep })}</span>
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
            <Title keep={list().keep} />
            <Show
              when={list().scans.length > 0}
              fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_HISTORY_EMPTY)}</div>}
            >
              <Table project={props.row.id} scans={list().scans} />
              <StepTimes steps={list().scans.find((scan) => scan.steps.length > 0)?.steps ?? []} />
            </Show>
          </>
        )}
      </Show>
    </section>
  );
}
