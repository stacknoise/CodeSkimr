import { createSignal, onMount, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { LinkButton } from "../../shared/ui/Button";
import { SOURCE_KIND } from "./consts";
import { CredentialDialog } from "./CredentialDialog";
import { refreshCredentials } from "./credentials";
import { mainOf } from "./groups";
import type { ProjectRow } from "./types";
import styles from "./Overview.module.css";

/** The card with the login of a Git project and the button that opens the dialog to choose
 * another (ADR 0264). A folder project has no login, and a sub project uses the login of its
 * main project, so the card is not shown for them. A row of an export has no `credential`. */
export function CredentialCard(props: { row: ProjectRow }) {
  const [open, setOpen] = createSignal(false);
  onMount(() => void refreshCredentials());
  const shown = () =>
    props.row.kind === SOURCE_KIND.git &&
    props.row.credential !== undefined &&
    mainOf(props.row.id) === null;
  return (
    <Show when={shown()}>
      <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_CARD_CREDENTIAL)}>
        <div class={styles.cardHead}>
          <h3 class={styles.cardTitle}>{t(I18N_KEYS.PROJECTS_CARD_CREDENTIAL)}</h3>
        </div>
        <p>
          {props.row.credential
            ? t(I18N_KEYS.PROJECTS_CREDENTIAL_CARD_NAMED, { name: props.row.credential })
            : t(I18N_KEYS.PROJECTS_CREDENTIAL_CARD_NONE)}
        </p>
        <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_CREDENTIAL_CARD_HINT)}</p>
        <LinkButton class={styles.link} onClick={() => setOpen(true)}>
          {t(I18N_KEYS.PROJECTS_CREDENTIAL_CHANGE)}
        </LinkButton>
        <Show when={open()}>
          <CredentialDialog row={props.row} onClose={() => setOpen(false)} />
        </Show>
      </section>
    </Show>
  );
}
