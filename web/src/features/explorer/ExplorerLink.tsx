import type { JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import type { Place } from "../usages/types";
import { openInExplorer } from "../usages/usages";
import styles from "./ExplorerLink.module.css";

/** A symbol of the newest scan as a button that shows it in the explorer (UI principle: every list
 * of symbols jumps there). The place is the symbol as the newest scan has it; `onJump` runs after
 * the explorer was asked, for instance to close a dialog that lies over the screen. */
export function ExplorerLink(props: {
  place: Place;
  class?: string | undefined;
  onJump?: () => void;
  children: JSX.Element;
}) {
  const project = () => activeProject();
  return (
    <button
      type="button"
      class={cx(styles.link, props.class)}
      disabled={project() === null}
      title={t(I18N_KEYS.EXPLORER_LINK_OPEN, { name: props.place.qualified_name })}
      onClick={(event) => {
        event.stopPropagation();
        const id = project();
        if (id !== null) {
          void openInExplorer(id, props.place).then(() => props.onJump?.());
        }
      }}
    >
      {props.children}
    </button>
  );
}
