import type { JSX } from "solid-js";
import { Splitter } from "./Splitter";
import { ORIENTATION, SIDE } from "./consts";
import type { PaneSize } from "./paneSize";
import { panelStyle } from "./panelStyle";
import styles from "./SidePanel.module.css";

/** The frame of a side panel on the right of a screen (docs/design.md, section 3): a column with
 * a divider on the left, the colour of the surface and a handle on that divider for its width. It
 * shows details of the selection; its body is made of `SidePanelHead`, `Facts` and buttons. */
export function SidePanel(props: { pane: PaneSize; label: string; children: JSX.Element }) {
  return (
    <>
      <Splitter pane={props.pane} orientation={ORIENTATION.vertical} side={SIDE.after} />
      <aside class={styles.panel} style={panelStyle(props.pane)} aria-label={props.label}>
        {props.children}
      </aside>
    </>
  );
}

/** The head of a side panel: the kind of the selection in small grey letters over its name. */
export function SidePanelHead(props: { kind?: string; title: JSX.Element; label?: string }) {
  return (
    <div>
      {props.kind ? <div class={styles.kind}>{props.kind}</div> : null}
      <h2 class={styles.title} aria-label={props.label}>
        {props.title}
      </h2>
    </div>
  );
}
