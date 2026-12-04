import { For, Match, Switch } from "solid-js";
import { Dynamic } from "solid-js/web";
import { RichText } from "../annotations/RichText";
import { Code } from "../../shared/code/Code";
import { BLOCK, HEADING_BASE, HEADING_MAX, HEADING_TAG, MARKDOWN_CODE_PATH } from "./consts";
import { parseBlocks, type Block } from "./markdown";
import styles from "./Instructions.module.css";

/** A fenced code block: the frame is a `<pre>`, the text is drawn by the shared code component. */
function CodeBlock(props: { text: string }) {
  return (
    <pre class={styles.pre}>
      <Code path={MARKDOWN_CODE_PATH} text={props.text} />
    </pre>
  );
}

/** One block of the text. */
function BlockView(props: { block: Block }) {
  return (
    <Switch>
      <Match when={props.block.kind === BLOCK.heading && props.block}>
        {(heading) => (
          <Dynamic
            component={`${HEADING_TAG}${Math.min(heading().level + HEADING_BASE - 1, HEADING_MAX)}`}
          >
            <RichText text={heading().text} />
          </Dynamic>
        )}
      </Match>
      <Match when={props.block.kind === BLOCK.code && props.block}>
        {(code) => <CodeBlock text={code().text} />}
      </Match>
      <Match when={props.block.kind === BLOCK.list && props.block}>
        {(list) => (
          <ul>
            <For each={list().items}>
              {(item) => (
                <li>
                  <RichText text={item} />
                </li>
              )}
            </For>
          </ul>
        )}
      </Match>
      <Match when={props.block.kind === BLOCK.paragraph && props.block}>
        {(paragraph) => (
          <p>
            <RichText text={paragraph().text} />
          </p>
        )}
      </Match>
    </Switch>
  );
}

/** The text of an instruction drawn from its Markdown: headings, lists, fenced code, bold, italic,
 * code and links. Everything is drawn as elements and text nodes, never as HTML, so a text that an
 * agent wrote cannot load an image or run a script. */
export function MarkdownView(props: { text: string }) {
  return (
    <div class={styles.markdown}>
      <For each={parseBlocks(props.text)}>{(block) => <BlockView block={block} />}</For>
    </div>
  );
}
