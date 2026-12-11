import { Show, type JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { BareButton } from "../../shared/ui/Button";
import { showInExplorer } from "./jump";
import { splitName } from "./names";
import styles from "./ChangeName.module.css";

/** The button with the name of a symbol. It shows the symbol in the explorer; a symbol that is
 * gone (`gone`) has no place in the newest scan, so the button is off, with the reason as its
 * tooltip. */
function JumpButton(props: {
  name: string;
  kind: string;
  gone: boolean;
  lineInHolder: number | null;
}) {
  const project = () => activeProject();
  const off = () => props.gone || project() === null;
  return (
    <BareButton
      class={cx(styles.link, props.gone && styles.gone)}
      disabled={off()}
      title={t(off() ? I18N_KEYS.CHANGE_JUMP_GONE : I18N_KEYS.CHANGE_JUMP_OPEN, {
        name: props.name,
      })}
      onClick={(event) => {
        event.stopPropagation();
        const id = project();
        if (id !== null) {
          void showInExplorer(id, props.name, props.kind, null, props.lineInHolder);
        }
      }}
    >
      {splitName(props.name).short}
    </BareButton>
  );
}

/** A symbol of a list of the view "Change": its short name as a button that shows it in the
 * explorer (the name of what holds it has a column of its own, see `OwnerCell`). `lead` stands in
 * front (a mark, the kind), `trail` after the name (a signature). */
export function ChangeName(props: {
  name: string;
  kind: string;
  gone?: boolean;
  /** How far below the start of the symbol the code view marks a line after the jump. */
  lineInHolder?: number | undefined;
  lead?: JSX.Element;
  trail?: JSX.Element;
}) {
  return (
    <span class={styles.wrap}>
      <Show when={props.lead}>
        <span class={styles.lead}>{props.lead}</span>
      </Show>
      <span class={styles.text}>
        <span class={styles.line}>
          <JumpButton
            name={props.name}
            kind={props.kind}
            gone={props.gone === true}
            lineInHolder={props.lineInHolder ?? null}
          />
          {props.trail}
        </span>
      </span>
    </span>
  );
}

/** The cell "Path": what holds a symbol (the part of its qualified name before its own name), grey;
 * the whole name is its tooltip. */
export function OwnerCell(props: { name: string; class?: string | undefined }) {
  return (
    <td class={cx(styles.ownerCell, props.class)} title={props.name}>
      {splitName(props.name).owner}
    </td>
  );
}
