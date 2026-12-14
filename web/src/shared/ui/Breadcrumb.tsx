import { For, Show } from "solid-js";
import { BREADCRUMB_SEPARATOR } from "./consts";
import styles from "./Breadcrumb.module.css";

/** One step of a breadcrumb. */
export type BreadcrumbStep = {
  /** Identifies the step. */
  id: string;
  /** What the step says. */
  text: string;
  /** Called when the step is clicked. */
  onSelect: () => void;
};

/** A way of steps, each one a link; the last step is where the user is and is no link. */
export function Breadcrumb(props: { steps: BreadcrumbStep[]; label: string }) {
  const lastIndex = () => props.steps.length - 1;
  return (
    <nav class={styles.crumbs} aria-label={props.label}>
      <ol class={styles.list}>
        <For each={props.steps}>
          {(step, index) => (
            <li class={styles.item}>
              <Show when={index() > 0}>
                <span class={styles.separator} aria-hidden={true}>
                  {BREADCRUMB_SEPARATOR}
                </span>
              </Show>
              <Show
                when={index() < lastIndex()}
                fallback={
                  <span class={styles.here} aria-current="page">
                    {step.text}
                  </span>
                }
              >
                <a
                  class={styles.link}
                  href={`#${step.id}`}
                  onClick={(event) => {
                    event.preventDefault();
                    step.onSelect();
                  }}
                >
                  {step.text}
                </a>
              </Show>
            </li>
          )}
        </For>
      </ol>
    </nav>
  );
}
