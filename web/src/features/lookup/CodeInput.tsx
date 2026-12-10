// code-plain: the mirror of an input field, it must look exactly like the text under it
import { type Accessor, For } from "solid-js";
import { Code } from "../../shared/code/Code";
import { chunksOf } from "./chunks";
import {
  FILE_STEM,
  HIGHLIGHT_PIECE_CHARS,
  LANGUAGE_EXTENSION,
  LINE_BREAK,
  MIRROR_TAIL,
} from "./consts";
import styles from "./CodeInput.module.css";

/** The coloured layer below the field: the code in stretches the server can colour. */
function Mirror(props: { ref: (element: HTMLPreElement) => void; path: string; text: string }) {
  return (
    <pre class={styles.mirror} ref={props.ref} aria-hidden="true">
      <For each={chunksOf(props.text, HIGHLIGHT_PIECE_CHARS)}>
        {(chunk, index) => (
          <>
            {index() > 0 ? LINE_BREAK : ""}
            <Code path={props.path} text={chunk} />
          </>
        )}
      </For>
      {MIRROR_TAIL}
    </pre>
  );
}

/** An input field for code that is coloured while it is typed: the text is drawn with the colours
 * of its language in a layer below, and the field above it has transparent letters but the same
 * font, the same padding and the same scroll position (the usual overlay technique). */
export function CodeInput(props: {
  value: Accessor<string>;
  language: Accessor<string>;
  rows: number;
  label: string;
  placeholder: string;
  onInput: (text: string) => void;
}) {
  let mirror: HTMLPreElement | undefined;
  const path = () => `${FILE_STEM}.${LANGUAGE_EXTENSION[props.language()] ?? props.language()}`;
  return (
    <div class={styles.box}>
      <Mirror ref={(element) => (mirror = element)} path={path()} text={props.value()} />
      <textarea
        class={styles.input}
        rows={props.rows}
        spellcheck={false}
        aria-label={props.label}
        placeholder={props.placeholder}
        value={props.value()}
        onInput={(event) => props.onInput(event.currentTarget.value)}
        onScroll={(event) => {
          if (mirror) {
            mirror.scrollTop = event.currentTarget.scrollTop;
            mirror.scrollLeft = event.currentTarget.scrollLeft;
          }
        }}
      />
    </div>
  );
}
