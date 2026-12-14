import { For, Show, type JSX } from "solid-js";
import { COMPONENT_LABEL, IN_LABEL, RULE_END, RULE_LABEL, type SectionInfo } from "./consts";
import styles from "./Guide.module.css";

/** The measures of a section as rows of a table. */
function Spec(props: { rows: SectionInfo["spec"] }) {
  return (
    <Show when={props.rows.length > 0}>
      <table class={styles.spec}>
        <tbody>
          <For each={props.rows}>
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
  );
}

/** The do and don't lists of a section. */
function Rules(props: { dos: readonly string[]; donts: readonly string[] }) {
  return (
    <>
      <ul class={styles.do}>
        <For each={props.dos}>{(item) => <li>{item}</li>}</For>
      </ul>
      <ul class={styles.dont}>
        <For each={props.donts}>{(item) => <li>{item}</li>}</For>
      </ul>
    </>
  );
}

/** One element of the guide: a live example made of the real component, the code to write, the
 * measures and the do and don't. The attributes are what an agent reads to find the component. */
export function Section(props: { info: SectionInfo; children: JSX.Element }) {
  return (
    <section
      id={props.info.id}
      class={styles.el}
      data-component={props.info.component}
      data-import={props.info.importPath}
      data-rule={props.info.rule}
    >
      <h2>{props.info.title}</h2>
      <p class={styles.cap}>
        {COMPONENT_LABEL}
        <code>{props.info.component}</code>
        {IN_LABEL}
        <code>{props.info.importPath}</code>
        {RULE_LABEL}
        {props.info.rule}
        {RULE_END}
      </p>
      <div class={styles.demo}>{props.children}</div>
      <Show when={props.info.usage !== ""}>
        <pre class={styles.usage}>{props.info.usage}</pre>
      </Show>
      <Spec rows={props.info.spec} />
      <Rules dos={props.info.dos} donts={props.info.donts} />
    </section>
  );
}
