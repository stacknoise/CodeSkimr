import { Show } from "solid-js";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { splitName } from "./matrixNames";
import styles from "./QualifiedName.module.css";

/** The short name of a qualified name as a screen shows it: the last part, the root module in words. */
export function shortLabel(name: string): string {
  return moduleLabel(splitName(name).short === "" ? name : splitName(name).short);
}

/** The names of `names` that share their short name with another one: for these the path is shown. */
export function ambiguousShorts(names: readonly string[]): Set<string> {
  const seen = new Map<string, number>();
  for (const name of names) {
    const short = shortLabel(name);
    seen.set(short, (seen.get(short) ?? 0) + 1);
  }
  return new Set(names.filter((name) => (seen.get(shortLabel(name)) ?? 0) > 1));
}

/** A path in grey on a line of its own, under a name. */
export function PathLine(props: { path: string }) {
  return <span class={styles.path}>{props.path}</span>;
}

/** A name in its short form with the whole name as tooltip; the path stands in grey beside it only
 * when `withPath` is set, which is for names that would else not be told apart. */
export function QualifiedName(props: { name: string; withPath?: boolean }) {
  const path = () => splitName(props.name).path;
  return (
    <span title={moduleLabel(props.name)}>
      {shortLabel(props.name)}
      <Show when={props.withPath === true && path() !== ""}>
        <PathLine path={path()} />
      </Show>
    </span>
  );
}
