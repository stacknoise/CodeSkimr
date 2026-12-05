import type { JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { cx } from "../../shared/ui/cx";
import { languageName } from "../projects/format";
import { PANE_WIDTH_VAR, PIXEL_UNIT } from "./consts";
import { explainWidth } from "./panes";
import styles from "./Explain.module.css";

/** The two columns of the tab "Explanation": the source with its heading, the handle that changes
 * the width, and `children` as the second column. */
export function SplitColumns(props: {
  language: string;
  source: JSX.Element;
  children: JSX.Element;
}) {
  return (
    <div class={styles.columns} style={{ [PANE_WIDTH_VAR]: `${explainWidth.size()}${PIXEL_UNIT}` }}>
      <section class={cx(styles.column, styles.first)}>
        <h4>{t(I18N_KEYS.EXPLAIN_SOURCE_HEADING, { language: languageName(props.language) })}</h4>
        {props.source}
      </section>
      <div class={styles.handle}>
        <Splitter pane={explainWidth} orientation={ORIENTATION.vertical} side={SIDE.before} />
      </div>
      {props.children}
    </div>
  );
}
