import { createSignal, type JSX, Show } from "solid-js";
import { cx } from "../../shared/ui/cx";
import { FoldSummary } from "../../shared/ui/FoldSummary";
import { Pill } from "../../shared/ui/Pill";
import styles from "./FoldSection.module.css";

/** A section of the tab "Scan" with an arrow in its head that is folded by default (ADR 0155, items 5 and 6): the head names
 * it, may carry a count and one line of what is inside, and a click opens it. `wanted` opens it from
 * outside, for example while something runs; once the user folds or opens it, the choice stays. */
export function FoldSection(props: {
  title: string;
  hint?: string;
  count?: number;
  wanted: boolean;
  /** The body has no padding of its own: it brings its own rows (the pipeline). */
  flush?: boolean;
  children: JSX.Element;
}) {
  const [chosen, setChosen] = createSignal<boolean | null>(null);
  const open = () => chosen() ?? props.wanted;
  return (
    <details
      class={styles.section}
      aria-label={props.title}
      open={open()}
      onToggle={(event) => {
        // The toggle that `wanted` caused is no choice of the user.
        if (event.currentTarget.open !== open()) {
          setChosen(event.currentTarget.open);
        }
      }}
    >
      <FoldSummary class={styles.head}>
        <b>{props.title}</b>
        <Show when={props.count !== undefined}>
          <Pill>{props.count}</Pill>
        </Show>
        <Show when={props.hint}>{(hint) => <span class={styles.hint}>{hint()}</span>}</Show>
      </FoldSummary>
      <div class={cx(styles.body, props.flush && styles.flush)}>{props.children}</div>
    </details>
  );
}
