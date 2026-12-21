import { Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { COPY, TONE } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { LinkButton } from "../../shared/ui/Button";
import { Pill } from "../../shared/ui/Pill";
import { IGNORED_REPO_FILE } from "./consts";
import type { ProjectRow } from "./types";
import styles from "./Overview.module.css";

type Places = NonNullable<ProjectRow["local_places"]>;
type Place = Places["clone"];

/** The texts of one place. */
interface PlaceTexts {
  title: MessageKey;
  hint: MessageKey;
  copyLabel: MessageKey;
}

/** One place: what it is, why, where it lies, and the button that copies the path. */
function PlaceRow(props: { place: Place; texts: PlaceTexts; adopted?: boolean }) {
  const copier = createCopier();
  return (
    <div>
      <div class={styles.cardHead}>
        <h4 class={styles.cardTitle}>{t(props.texts.title)}</h4>
        <Show when={!props.place.present}>
          <Pill tone={TONE.warn}>{t(I18N_KEYS.PROJECTS_PLACE_MISSING)}</Pill>
        </Show>
        <Show when={props.adopted}>
          <Pill tone={TONE.warn} title={t(I18N_KEYS.PROJECTS_PLACE_FILE_ADOPTED_TITLE)}>
            {t(I18N_KEYS.PROJECTS_PLACE_FILE_ADOPTED)}
          </Pill>
        </Show>
      </div>
      <p class={styles.muted}>{t(props.texts.hint)}</p>
      <p class={styles.path}>{props.place.path}</p>
      <LinkButton
        class={styles.link}
        aria-label={t(props.texts.copyLabel)}
        onClick={() => copier.copy(props.place.path)}
      >
        {copier.state() === COPY.copied
          ? t(I18N_KEYS.PROJECTS_PLACE_COPIED)
          : t(I18N_KEYS.PROJECTS_PLACE_COPY)}
      </LinkButton>
    </div>
  );
}

const CLONE_TEXTS: PlaceTexts = {
  title: I18N_KEYS.PROJECTS_PLACE_CLONE,
  hint: I18N_KEYS.PROJECTS_PLACE_CLONE_HINT,
  copyLabel: I18N_KEYS.PROJECTS_PLACE_CLONE_COPY_LABEL,
};

const FILE_TEXTS: PlaceTexts = {
  title: I18N_KEYS.PROJECTS_PLACE_FILE,
  hint: I18N_KEYS.PROJECTS_PLACE_FILE_HINT,
  copyLabel: I18N_KEYS.PROJECTS_PLACE_FILE_COPY_LABEL,
};

/** Where a Git project keeps its clone and its local project file on this machine (mock 140,
 * variant B). A folder project has no such places, the card is not shown for it. */
export function PlacesCard(props: { row: ProjectRow }) {
  return (
    <Show when={props.row.local_places}>
      {(places) => (
        <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_CARD_PLACES)}>
          <div class={styles.cardHead}>
            <h3 class={styles.cardTitle}>{t(I18N_KEYS.PROJECTS_CARD_PLACES)}</h3>
          </div>
          <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_PLACES_INTRO)}</p>
          <PlaceRow place={places().clone} texts={CLONE_TEXTS} />
          <PlaceRow
            place={places().project_file}
            texts={FILE_TEXTS}
            adopted={props.row.ignored_repo_file === IGNORED_REPO_FILE.localExists}
          />
        </section>
      )}
    </Show>
  );
}
