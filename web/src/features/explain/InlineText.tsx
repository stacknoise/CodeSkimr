import { For, type JSX } from "solid-js";
import { splitInlineCode } from "./inlineCode";
import ai from "./Ai.module.css";

/** Text of the AI with its inline backticks shown as code. */
export function InlineText(props: { text: string }): JSX.Element {
  return (
    <For each={splitInlineCode(props.text)}>
      {(piece) => (piece.code ? <code class={ai.code}>{piece.text}</code> : <>{piece.text}</>)}
    </For>
  );
}
