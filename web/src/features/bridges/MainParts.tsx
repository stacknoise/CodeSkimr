import { Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ago } from "../projects/format";
import { projects, rescanProject } from "../projects/projects";
import { bridgesData } from "./bridges";
import { ALL_PROJECTS, GLOB_JOIN } from "./consts";
import type { BridgesOut, RuleOut, SubScan } from "./types";
import styles from "./BridgesScreen.module.css";

/** The current name of the sub project in the folder `folder`, or the folder as it is written. */
export function nameOfFolder(folder: string): string {
  const sub = bridgesData()?.subs?.find(
    (known) => known.path.toLowerCase() === folder.toLowerCase(),
  );
  return sub?.name ?? folder;
}

/** The sub project a side names, as a plaque; `*` reads "all". */
export function Plaque(props: { name: string }) {
  return (
    <span class={styles.badge}>
      {props.name === ALL_PROJECTS ? t(I18N_KEYS.BRIDGES_PROJECT_ALL) : props.name}
    </span>
  );
}

/** The sub projects with a scan, the newest scan first. */
function scanned(subs: readonly SubScan[]): SubScan[] {
  return subs
    .filter((sub) => sub.scanned_at !== null)
    .sort((first, second) => (second.scanned_at ?? 0) - (first.scanned_at ?? 0));
}

/** The words of the hint: which sub project was scanned when, the oldest and the newest. */
function staleText(subs: readonly SubScan[], oldest: string): string {
  const known = scanned(subs);
  const newest = known[0];
  const old = known.find((sub) => sub.name === oldest);
  const when = (sub: SubScan | undefined) =>
    sub?.scanned_at == null ? "" : ago(sub.scanned_at, Date.now(), currentLanguage());
  return t(I18N_KEYS.BRIDGES_STALE, {
    oldest,
    oldest_ago: when(old),
    newest: newest?.name ?? "",
    newest_ago: when(newest),
  });
}

/** The warning that the sub projects were scanned at different times, with the button that scans
 * the oldest one again (mock 109 A). */
export function StaleHint(props: { data: BridgesOut }) {
  const oldest = () => props.data.oldest ?? null;
  const busy = () => {
    const sub = props.data.subs?.find((known) => known.name === oldest());
    return sub !== undefined && projects().find((row) => row.id === sub.project)?.running === true;
  };
  const rescan = () => {
    const sub = props.data.subs?.find((known) => known.name === oldest());
    if (sub !== undefined) {
      void rescanProject(sub.project);
    }
  };
  return (
    <Show when={props.data.stale === true ? oldest() : null}>
      {(name) => (
        <div class={styles.stale} role="status">
          <strong>{t(I18N_KEYS.BRIDGES_STALE_LABEL)}</strong>
          <span>{staleText(props.data.subs ?? [], name())}</span>
          <Button small disabled={busy()} onClick={rescan}>
            {t(I18N_KEYS.BRIDGES_RESCAN, { name: name() })}
          </Button>
        </div>
      )}
    </Show>
  );
}

/** The note of a rule that names sub projects without a scan: nothing is linked for them. */
export function Waiting(props: { rule: RuleOut }) {
  return (
    <Show when={(props.rule.waiting?.length ?? 0) > 0}>
      <div class={styles.contract}>
        {t(I18N_KEYS.BRIDGES_WAITING, { names: props.rule.waiting?.join(GLOB_JOIN) ?? "" })}
      </div>
    </Show>
  );
}
