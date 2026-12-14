import { For, Show, type JSX } from "solid-js";
import styles from "./Guide.module.css";

/** One element of the guide: a live example made of the real component, the code to write, the
 * measures and the do and don't. The attributes are what an agent reads to find the component. */
export function Section(props: {
  id: string;
  title: string;
  component: string;
  importPath: string;
  rule?: string;
  usage?: string;
  spec?: ReadonlyArray<readonly [string, string]>;
  dos?: readonly string[];
  donts?: readonly string[];
  children: JSX.Element;
}) {
  return (
    <section
      id={props.id}
      class={styles.el}
      data-component={props.component}
      data-import={props.importPath}
      data-rule={props.rule}
    >
      <h2>{props.title}</h2>
      <p class={styles.cap}>
        Component: <code>{props.component}</code> in <code>web/src/{props.importPath}</code>
        <Show when={props.rule}> (design.md section {props.rule})</Show>
      </p>
      <div class={styles.demo}>{props.children}</div>
      <Show when={props.usage}>
        <pre class={styles.usage}>{props.usage}</pre>
      </Show>
      <Show when={props.spec}>
        <table class={styles.spec}>
          <tbody>
            <For each={props.spec}>
              {([name, value]) => (
                <tr>
                  <th>{name}</th>
                  <td>{value}</td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </Show>
      <ul class={styles.do}>
        <For each={props.dos}>{(item) => <li>{item}</li>}</For>
      </ul>
      <ul class={styles.dont}>
        <For each={props.donts}>{(item) => <li>{item}</li>}</For>
      </ul>
    </section>
  );
}
