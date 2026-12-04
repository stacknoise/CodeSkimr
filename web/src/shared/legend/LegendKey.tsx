import type { JSX } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { BareButton } from "../ui/Button";
import { cx } from "../ui/cx";
import styles from "./LegendKey.module.css";

/** One entry of a diagram legend that switches its line type on and off: a press on the colour or
 * on the text hides the lines, a second press shows them again. A hidden entry is greyed out (ADR 0172). */
export function LegendKey(props: {
  /** Whether the lines of this type are hidden. */
  hidden: boolean;
  onToggle: () => void;
  /** The text of the entry, after the colour sample. */
  children: JSX.Element;
  /** What the entry says on hover, instead of the general hint. */
  title?: string | undefined;
  /** The sample of the line, drawn by the caller. */
  sample: JSX.Element;
}) {
  return (
    <BareButton
      class={cx(styles.key, props.hidden && styles.off)}
      aria-pressed={!props.hidden}
      title={props.title ?? t(props.hidden ? I18N_KEYS.LEGEND_SHOW : I18N_KEYS.LEGEND_HIDE)}
      onClick={props.onToggle}
    >
      {props.sample} {props.children}
    </BareButton>
  );
}
