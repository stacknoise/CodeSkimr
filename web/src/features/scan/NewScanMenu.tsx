import { ESCAPE_KEY } from "../../shared/keys/consts";
import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { BareButton, Button, PrimaryButton } from "../../shared/ui/Button";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { busyReason, scanOffReason } from "../projects/busy";
import { failureText } from "../projects/failure";
import { FailureDetails } from "../projects/FailureDetails";
import { failed, rescanProject, type Failure } from "../projects/projects";
import { scopeDraftOf } from "../projects/scopeDraft";
import { saveScope } from "../projects/scopeState";
import type { ProjectRow } from "../projects/types";
import { MENU_ITEM_ROLE, MENU_POPUP } from "./consts";
import styles from "./NewScanMenu.module.css";

/** One kind of scan in the menu: its name, the sentence under it and the request it makes. */
interface Kind {
  title: MessageKey;
  hint: MessageKey;
  run: (project: number) => void;
}

/** The three kinds of scan (ADR 0155, decision 4); the requests are the ones the three buttons
 * made before. The first is the default. */
const KINDS: readonly Kind[] = [
  {
    title: I18N_KEYS.SCAN_NEW_INCREMENTAL,
    hint: I18N_KEYS.SCAN_NEW_INCREMENTAL_HINT,
    run: (project) => void rescanProject(project),
  },
  {
    title: I18N_KEYS.PROJECTS_LEVEL2_STAGE1_ONLY,
    hint: I18N_KEYS.PROJECTS_LEVEL2_STAGE1_ONLY_HINT,
    run: (project) => void rescanProject(project, false),
  },
  {
    title: I18N_KEYS.PROJECTS_LEVEL2_FULL_RESCAN,
    hint: I18N_KEYS.PROJECTS_LEVEL2_FULL_RESCAN_HINT,
    run: (project) => void rescanProject(project, true, true),
  },
];

/** Why the button is off: a scan of another program names itself, a scan here says that it runs;
 * `undefined` when a scan can start. */
function offReason(row: ProjectRow): string | undefined {
  return scanOffReason(row.running_in, busyReason(row.id));
}

/** The entries of the open menu. */
function MenuList(props: { onPick: (kind: Kind) => void }) {
  return (
    <div class={styles.menu} role="menu">
      <For each={KINDS}>
        {(kind) => (
          <BareButton role={MENU_ITEM_ROLE} class={styles.item} onClick={() => props.onPick(kind)}>
            <strong>{t(kind.title)}</strong>
            <small>{t(kind.hint)}</small>
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** What the answers of the question do: "Save and scan" saves the choice and scans, and keeps the
 * question open with the failure if saving fails; "Scan without the changes" scans. */
function useAnswer(props: { project: number; kind: Kind; onClose: () => void }) {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const save = async () => {
    const { project, kind } = props;
    const draft = scopeDraftOf(project);
    setFailure(null);
    try {
      if (draft !== undefined) {
        await saveScope(project, draft);
      }
    } catch (error) {
      setFailure(failed(error));
      return;
    }
    props.onClose();
    kind.run(project);
  };
  const skip = () => {
    const { project, kind } = props;
    props.onClose();
    kind.run(project);
  };
  return { failure, save, skip };
}

/** The failure of saving, with its code and "Copy details" (blueprint 11.5). */
function SaveFailure(props: { failure: Failure | null }) {
  return (
    <Show when={props.failure}>
      {(current) => (
        <div role="alert">
          {failureText(current())}
          <FailureDetails failure={current()} />
        </div>
      )}
    </Show>
  );
}

/** The question when the scope page holds a choice that is not saved: the scan would use the saved
 * scope and drop the choice without a word. */
function UnsavedScope(props: { project: number; kind: Kind; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let first: HTMLButtonElement | undefined;
  useLayer(() => true);
  useDialogFocus(
    () => dialog,
    () => first,
  );
  useKeydown((event) => {
    if (event.key === ESCAPE_KEY) {
      props.onClose();
    }
  });
  const { failure, save, skip } = useAnswer(props);
  return (
    <div
      ref={dialog}
      role="alertdialog"
      class={styles.unsaved}
      aria-label={t(I18N_KEYS.SCAN_UNSAVED_SCOPE)}
    >
      <p>{t(I18N_KEYS.SCAN_UNSAVED_SCOPE)}</p>
      <SaveFailure failure={failure()} />
      <PrimaryButton ref={(el) => (first = el)} onClick={() => void save()}>
        {t(I18N_KEYS.SCAN_UNSAVED_SAVE)}
      </PrimaryButton>
      <Button onClick={skip}>{t(I18N_KEYS.SCAN_UNSAVED_SKIP)}</Button>
      <Button onClick={props.onClose}>{t(I18N_KEYS.SCAN_UNSAVED_CANCEL)}</Button>
    </div>
  );
}

/** Closes a menu on a click beside it: while `open()` is true, a click outside `host()` calls
 * `close`. */
function closeOnClickAway(
  open: () => boolean,
  host: () => HTMLElement | undefined,
  close: () => void,
): void {
  createEffect(() => {
    if (!open()) return;
    const away = (event: MouseEvent) => {
      if (!host()?.contains(event.target as Node)) close();
    };
    document.addEventListener("click", away);
    onCleanup(() => document.removeEventListener("click", away));
  });
}

/** What a pick from the menu does: it asks first when the scope page holds a choice that is not
 * saved, otherwise it scans. */
function useUnsavedScope(project: () => number, closeMenu: () => void) {
  const [asking, setAsking] = createSignal<Kind | null>(null);
  const pick = (kind: Kind) => {
    closeMenu();
    // Read now, not when the menu was made: the page stays when another project is chosen.
    const id = project();
    if (scopeDraftOf(id) === undefined) {
      kind.run(id);
    } else {
      setAsking(kind);
    }
  };
  return { asking, pick, close: () => setAsking(null) };
}

/** The button "New scan" and its menu for the kind of scan. While a scan runs here or in another
 * program the button stays, switched off, and names the reason as its tooltip. */
export function NewScanMenu(props: { row: ProjectRow }) {
  const [open, setOpen] = createSignal(false);
  useLayer(open);
  useKeydown((event) => {
    if (event.key === ESCAPE_KEY && open()) {
      setOpen(false);
    }
  });
  let host: HTMLSpanElement | undefined;
  closeOnClickAway(
    open,
    () => host,
    () => setOpen(false),
  );
  const reason = () => offReason(props.row);
  const { asking, pick, close } = useUnsavedScope(
    () => props.row.id,
    () => setOpen(false),
  );
  return (
    <span class={styles.host} ref={host}>
      <PrimaryButton
        aria-haspopup={MENU_POPUP}
        aria-expanded={open()}
        disabled={reason() !== undefined}
        title={reason()}
        onClick={() => setOpen(!open())}
      >
        {t(I18N_KEYS.SCAN_NEW)}
      </PrimaryButton>
      <Show when={open() && reason() === undefined}>
        <MenuList onPick={pick} />
      </Show>
      <Show when={asking()}>
        {(kind) => <UnsavedScope project={props.row.id} kind={kind()} onClose={close} />}
      </Show>
    </span>
  );
}
