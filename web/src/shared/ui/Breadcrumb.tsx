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
  /** The address of the step: a middle click or "copy link" gets it. Without it the link points
   * at the id only. */
  href?: string;
};

function isPlainClick(event: MouseEvent): boolean {
  return !(event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button !== 0);
}

/** The link of a step. */
function StepLink(props: { step: BreadcrumbStep }) {
  return (
    <a
      class={styles.link}
      href={props.step.href ?? `#${props.step.id}`}
      onClick={(event) => {
        // A click with a key held or a button other than the main one opens the address itself (a
        // new tab, a download); only the plain click is the step.
        if (isPlainClick(event)) {
          event.preventDefault();
          props.step.onSelect();
        }
      }}
    >
      {props.step.text}
    </a>
  );
}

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
                <StepLink step={step} />
              </Show>
            </li>
          )}
        </For>
      </ol>
    </nav>
  );
}
