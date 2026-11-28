import { Show } from "solid-js";
import { ErrorDetails } from "../../shared/ui/ErrorDetails";
import { failureText } from "./failure";
import type { Failure } from "./projects";

/** The code of a failure in small type and the button "Copy details" (blueprint 11.5); nothing for
 * a failure without a registered code. */
export function FailureDetails(props: { failure: Failure }) {
  return (
    <Show when={props.failure.code}>
      {(code) => <ErrorDetails code={code()} message={failureText(props.failure)} />}
    </Show>
  );
}
