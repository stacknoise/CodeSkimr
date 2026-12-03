import { For, type JSX } from "solid-js";
import styles from "./Facts.module.css";

/** One fact: a small label and its value. */
export interface FactItem {
  label: string;
  value: JSX.Element;
}

/** The label and value rows of a side panel, as the explorer shows the facts of a member. */
export function Facts(props: { items: readonly FactItem[] }) {
  return (
    <dl class={styles.facts}>
      <For each={props.items}>
        {(fact) => (
          <>
            <dt>{fact.label}</dt>
            <dd>{fact.value}</dd>
          </>
        )}
      </For>
    </dl>
  );
}
