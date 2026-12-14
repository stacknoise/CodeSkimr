import { Show } from "solid-js";
import { SYNTAX_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ProjectRow } from "../projects/types";
import { createSyntaxErrors } from "../syntaxerrors/syntaxList";
import { LinkButton } from "../../shared/ui/Button";
import styles from "./SyntaxNotice.module.css";

/** One line under the result of a scan that found files with syntax errors (`PRS-103`, ADR 0122),
 * with the link to the screen that lists them. Nothing if there is none, or if the list cannot be
 * read: the screen says that itself. */
export function SyntaxNotice(props: { row: ProjectRow }) {
  const answer = createSyntaxErrors(() => props.row);
  const total = () =>
    answer.error ? 0 : (answer.latest?.files.filter((file) => !file.test).length ?? 0);
  return (
    <Show when={total() > 0}>
      <p class={styles.notice} role="status">
        <span class={styles.mark} aria-hidden="true">
          !
        </span>
        <span>{t(I18N_KEYS.SCAN_SYNTAX_NOTICE, { count: total() })}</span>
        <LinkButton onClick={() => navigate(SYNTAX_ROUTE.path)}>
          {t(I18N_KEYS.SCAN_SYNTAX_NOTICE_LINK)}
        </LinkButton>
      </p>
    </Show>
  );
}
