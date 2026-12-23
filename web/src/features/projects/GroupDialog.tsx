import { createResource, createSignal, onCleanup, Show } from "solid-js";
import { t, currentLanguage } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { failureText } from "./failure";
import { FailureDetails } from "./FailureDetails";
import { GROUP_DIALOG_TITLE_ID } from "./consts";
import { count } from "./format";
import { useChoice, type Choice } from "./groupChoice";
import {
  browseSource,
  createSubProjects,
  type BrowseSourceInput,
  type GroupTarget,
} from "./groups";
import { GROUP_TARGET, type Browsed } from "./groupConsts";
import { Preview } from "./GroupPreview";
import { Tree } from "./GroupTree";
import { failed, type Failure } from "./projects";
import styles from "./GroupDialog.module.css";

/** What the dialog works on: the source, how to reach it, the main project it creates or extends
 * and the sub paths that exist already. */
export interface GroupDialogProps {
  source: BrowseSourceInput;
  target: GroupTarget;
  /** The name that the main project shows in the dialog. */
  mainName: string;
  /** Goes back to the first window of "Add project"; absent when the dialog extends a main project. */
  onBack?: (() => void) | undefined;
  onClose: () => void;
}

/** The foot: back, cancel and the button that creates the projects. */
function Foot(props: {
  chosen: number;
  busy: boolean;
  onBack: (() => void) | undefined;
  onClose: () => void;
  onCreate: () => void;
}) {
  return (
    <div class={styles.foot}>
      <Show when={props.onBack}>
        {(back) => <Button onClick={() => back()()}>{t(I18N_KEYS.PROJECTS_GROUP_BACK)}</Button>}
      </Show>
      <span class={styles.spacer} />
      <Button onClick={props.onClose}>{t(I18N_KEYS.PROJECTS_REMOVE_CANCEL)}</Button>
      <PrimaryButton disabled={props.chosen === 0 || props.busy} onClick={props.onCreate}>
        {t(I18N_KEYS.PROJECTS_GROUP_CREATE, { count: count(props.chosen, currentLanguage()) })}
      </PrimaryButton>
    </div>
  );
}

/** The title and the line that says what was searched. */
function Head(props: { source: string }) {
  return (
    <div class={styles.head}>
      <h2 id={GROUP_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.PROJECTS_GROUP_TITLE)}
      </h2>
      <p class={styles.sub}>{t(I18N_KEYS.PROJECTS_GROUP_SEARCHED, { source: props.source })}</p>
    </div>
  );
}

/** The failure of the browse or of the creation, in words. */
function Problem(props: { failure: Failure }) {
  return (
    <div class={styles.error} role="alert">
      {failureText(props.failure)}
      <FailureDetails failure={props.failure} />
    </div>
  );
}

/** The two halves of the dialog once the folder is browsed. */
function Halves(props: { props: GroupDialogProps; choice: Choice; folders: Browsed["folders"] }) {
  return (
    <>
      <Tree
        folders={props.folders}
        rootName={props.props.mainName}
        choice={props.choice}
        taken={props.props.source.taken}
      />
      <Preview
        choice={props.choice}
        folders={props.folders}
        mainName={props.props.mainName}
        existing={props.props.target.kind === GROUP_TARGET.existing}
      />
    </>
  );
}

/** Browses the source; a failure of the browse is kept as a failure of the dialog. */
function useBrowsed(props: GroupDialogProps) {
  const [problem, setProblem] = createSignal<Failure | null>(null);
  // Closing the dialog stops the walk of the server (an endless tree must not run on).
  const closing = new AbortController();
  onCleanup(() => closing.abort());
  const [browsed] = createResource(async () => {
    try {
      return await browseSource(props.source, closing.signal);
    } catch (error) {
      if (!closing.signal.aborted) {
        setProblem(failed(error));
      }
      return undefined;
    }
  });
  return { browsed, problem, setProblem };
}

/** Creates the projects of the choice; the dialog closes when it worked. */
function useCreate(
  props: GroupDialogProps,
  choice: Choice,
  setProblem: (failure: Failure | null) => void,
) {
  const [busy, setBusy] = createSignal(false);
  const create = async () => {
    setBusy(true);
    setProblem(null);
    const refused = await createSubProjects(props.target, choice.chosen());
    setBusy(false);
    if (refused === null) {
      props.onClose();
    } else {
      setProblem(refused);
    }
  };
  return { busy, create };
}

/** The dialog "Choose sub projects" (mock 107 B): the tree of the folders with what was found on
 * the left and a preview of the projects that will be created on the right. */
export function GroupDialog(props: GroupDialogProps) {
  const { browsed, problem, setProblem } = useBrowsed(props);
  const choice = useChoice(
    () => props.source.taken,
    () => props.mainName,
  );
  const { busy, create } = useCreate(props, choice, setProblem);
  let dialog: HTMLDivElement | undefined;
  useDialog(props.onClose, () => dialog);
  return (
    <Modal
      labelledBy={GROUP_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Head source={props.source.source} />
      <div class={styles.body}>
        <Show
          when={browsed()}
          fallback={<p class={styles.hint}>{t(I18N_KEYS.PROJECTS_GROUP_LOADING)}</p>}
        >
          {(found) => <Halves props={props} choice={choice} folders={found().folders} />}
        </Show>
      </div>
      <Show when={problem()}>{(failure) => <Problem failure={failure()} />}</Show>
      <Foot
        chosen={choice.chosen().length}
        busy={busy()}
        onBack={props.onBack}
        onClose={props.onClose}
        onCreate={() => void create()}
      />
    </Modal>
  );
}
