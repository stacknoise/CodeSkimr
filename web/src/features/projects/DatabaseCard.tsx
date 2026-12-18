import { createSignal, Show } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { COPY, TONE } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { Pill, type PillTone } from "../../shared/ui/Pill";
import { LinkButton } from "../../shared/ui/Button";
import { projectBusy } from "./busy";
import { DatabaseSizesDialog } from "./DatabaseSizesDialog";
import { DB_STATE } from "./consts";
import { size } from "./format";
import type { ProjectRow } from "./types";
import styles from "./Overview.module.css";

type Database = NonNullable<ProjectRow["database"]>;

const LOOK: Record<Database["state"], { text: MessageKey; tone: PillTone }> = {
  [DB_STATE.ok]: { text: I18N_KEYS.PROJECTS_DB_STATE_OK, tone: TONE.good },
  [DB_STATE.missing]: { text: I18N_KEYS.PROJECTS_DB_STATE_MISSING, tone: TONE.bad },
  [DB_STATE.unreadable]: { text: I18N_KEYS.PROJECTS_DB_STATE_UNREADABLE, tone: TONE.bad },
  [DB_STATE.removing]: { text: I18N_KEYS.PROJECTS_DB_STATE_REMOVING, tone: TONE.warn },
};

/** Why the breakdown cannot be opened now, or `undefined` if it can. It reads every page of the
 * file: it needs a file that is there and no scan that writes it (the log file would grow
 * meanwhile), in this tab or in another program. */
function breakdownReason(row: ProjectRow): string | undefined {
  if (row.running || projectBusy(row.id)) return t(I18N_KEYS.PROJECTS_DB_SIZES_RUNNING);
  return row.database?.state === DB_STATE.ok ? undefined : t(I18N_KEYS.PROJECTS_DB_SIZES_NO_FILE);
}

/** The button that opens the breakdown of the file (console: `db-sizes`). While it cannot be
 * opened it is shown as off, and its tooltip says why. */
function BreakdownButton(props: { row: ProjectRow }) {
  const [open, setOpen] = createSignal(false);
  const reason = () => breakdownReason(props.row);
  return (
    <>
      <LinkButton
        class={styles.link}
        disabled={reason() !== undefined}
        title={reason() ?? t(I18N_KEYS.PROJECTS_DB_SIZES_OPEN_HINT)}
        onClick={() => setOpen(true)}
      >
        {t(I18N_KEYS.PROJECTS_DB_SIZES_OPEN)}
      </LinkButton>
      <Show when={open()}>
        <DatabaseSizesDialog row={props.row} onClose={() => setOpen(false)} />
      </Show>
    </>
  );
}

/** The path, the size and the buttons of a database file that is known. */
function Details(props: { row: ProjectRow; database: Database }) {
  const copier = createCopier();
  return (
    <>
      <p class={styles.path}>{props.database.path}</p>
      <p class={styles.muted}>
        {t(I18N_KEYS.PROJECTS_DB_SIZE, {
          size: size(props.database.size_bytes, currentLanguage()),
        })}
      </p>
      <LinkButton class={styles.link} onClick={() => copier.copy(props.database.path)}>
        {copier.state() === COPY.copied
          ? t(I18N_KEYS.PROJECTS_DB_COPIED)
          : t(I18N_KEYS.PROJECTS_DB_COPY)}
      </LinkButton>
      <BreakdownButton row={props.row} />
    </>
  );
}

/** Where the database file of the project lies and how big it is (ADR 0096, decision 3). While the
 * server does not send the field, the card says so. */
export function DatabaseCard(props: { row: ProjectRow }) {
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_CARD_DATABASE)}>
      <div class={styles.cardHead}>
        <h3 class={styles.cardTitle}>{t(I18N_KEYS.PROJECTS_CARD_DATABASE)}</h3>
        <Show when={props.row.database}>
          {(database) => (
            <Pill tone={LOOK[database().state].tone}>{t(LOOK[database().state].text)}</Pill>
          )}
        </Show>
      </div>
      <Show
        when={props.row.database}
        fallback={<p class={styles.muted}>{t(I18N_KEYS.PROJECTS_DB_UNAVAILABLE)}</p>}
      >
        {(database) => <Details row={props.row} database={database()} />}
      </Show>
    </section>
  );
}
