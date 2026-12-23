import { createSignal, Show, type JSX } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject, openProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import type { Place } from "../usages/types";
import { openInExplorer } from "../usages/usages";
import { BareButton } from "../../shared/ui/Button";
import { failed, type Failure } from "./failure";
import styles from "./ExplorerLink.module.css";

/** The line under a link whose jump failed: the text of the registered code, else a general one. */
function JumpFailed(props: { failure: Failure }) {
  return (
    <ErrorNote
      message={
        props.failure.code === null
          ? t(I18N_KEYS.EXPLORER_LINK_FAILED)
          : errorText(props.failure.code as ErrorCode)
      }
      code={props.failure.code}
    />
  );
}

/** The explorer shows the open project, so a symbol of another project opens that one first. */
function showProject(id: number): void {
  if (id !== activeProject()) {
    openProject(id);
  }
}

/** The tooltip of a link: where it leads, or why it is off. */
function linkTitle(place: Place, project: number | undefined): string {
  return activeProject() === null && project === undefined
    ? t(I18N_KEYS.EXPLORER_LINK_NO_PROJECT)
    : t(I18N_KEYS.EXPLORER_LINK_OPEN, { name: place.qualified_name });
}

/** A symbol of the newest scan as a button that shows it in the explorer (UI principle: every list
 * of symbols jumps there). The place is the symbol as the newest scan has it; `onJump` runs after
 * the explorer was asked, for instance to close a dialog that lies over the screen. Without an open
 * project the button is greyed out and says why; a failed jump is shown under the button. */
export function ExplorerLink(props: {
  place: Place;
  class?: string | undefined;
  project?: number | undefined; // another project than the open one, a sub project
  onJump?: () => void;
  onStart?: () => void; // runs before the explorer is asked: the old place is still there
  children: JSX.Element;
}) {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const jump = () => {
    const id = props.project ?? activeProject();
    if (id === null) {
      return;
    }
    setFailure(null);
    props.onStart?.();
    showProject(id);
    openInExplorer(id, props.place).then(
      () => props.onJump?.(),
      (error: unknown) => setFailure(failed(error)),
    );
  };
  return (
    <>
      <BareButton
        class={cx(styles.link, props.class)}
        disabled={activeProject() === null && props.project === undefined}
        title={linkTitle(props.place, props.project)}
        onClick={(event) => {
          event.stopPropagation();
          jump();
        }}
      >
        {props.children}
      </BareButton>
      <Show when={failure()}>{(problem) => <JumpFailed failure={problem()} />}</Show>
    </>
  );
}
