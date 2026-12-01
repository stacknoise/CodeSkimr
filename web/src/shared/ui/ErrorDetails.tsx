import { Show } from "solid-js";
import type { ErrorCode } from "../api/error-codes.generated";
import { DETAILS_SEPARATOR, EXPLAINING_CODES } from "./consts";
import { CopyDetails } from "./CopyDetails";
import { cx } from "./cx";
import styles from "./ErrorDetails.module.css";

/** The code of an error in small monospace type, and the button "Copy details" that puts the code
 * and the message on the clipboard, so that a report can quote them (blueprint 11.5). An error that
 * only explains (`EXPLAINING_CODES`) has the code alone. */
export function ErrorDetails(props: { code: ErrorCode; message: string }) {
  return (
    <div class={styles.details}>
      <code class={styles.code}>{props.code}</code>
      <Show when={!EXPLAINING_CODES.includes(props.code)}>
        <CopyDetails text={`${props.code}${DETAILS_SEPARATOR}${props.message}`} />
      </Show>
    </div>
  );
}

/** `ErrorDetails` for an error that may have no registered code (the server could not be reached):
 * nothing is shown without a code. */
export function OptionalErrorDetails(props: { code: ErrorCode | null; message: string }) {
  return (
    <Show when={props.code}>
      {(code) => <ErrorDetails code={code()} message={props.message} />}
    </Show>
  );
}

/** The line of a failure: `message` in the style `class`, and under it the code with the button
 * "Copy details" when the failure has a registered code (blueprint 11.5). */
export function ErrorNote(props: {
  message: string;
  code: ErrorCode | null;
  class?: string | undefined;
}) {
  return (
    <div role="alert">
      <p class={cx(styles.message, props.class)}>{props.message}</p>
      <OptionalErrorDetails code={props.code} message={props.message} />
    </div>
  );
}
