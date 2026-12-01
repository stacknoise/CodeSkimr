import { For } from "solid-js";
import { highlightParts } from "./textMatch";
import styles from "./Highlight.module.css";

/** A text in which the stretches that a search term hit are marked (`mark`, colour `--mark`). */
export function Highlight(props: { text: string; terms: string[] }) {
  return (
    <For each={highlightParts(props.text, props.terms)}>
      {(part) => (part.hit ? <mark class={styles.hit}>{part.text}</mark> : part.text)}
    </For>
  );
}
