import type { HiddenLines } from "../../shared/legend/hiddenLines";
import { LegendKey } from "../../shared/legend/LegendKey";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { TONE } from "./consts";
import styles from "./Legend.module.css";

/** The legend of the usage graph: line colours, which switch their lines on and off (ADR 0172), and
 * what the number on a card counts (mock 6). */
export function Legend(props: { lines: HiddenLines }) {
  const key = (tone: string, look: string | undefined, text: string) => (
    <LegendKey
      hidden={props.lines.isHidden(tone)}
      onToggle={() => props.lines.toggle(tone)}
      sample={<i class={cx(styles.swatch, look)} />}
    >
      {text}
    </LegendKey>
  );
  return (
    <div class={styles.legend}>
      {key(TONE.incoming, styles.calls, t(I18N_KEYS.USAGES_KIND_CALLS))}
      {key(TONE.outgoing, styles.uses, t(I18N_KEYS.USAGES_KIND_USES))}
      {key(TONE.probable, styles.presumed, t(I18N_KEYS.USAGES_KIND_PRESUMED))}
      <span class={styles.note}>{t(I18N_KEYS.USAGES_LEGEND_COUNT)}</span>
    </div>
  );
}
