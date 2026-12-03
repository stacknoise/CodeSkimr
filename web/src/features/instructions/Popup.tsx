import { createEffect, createSignal, Show, type JSX } from "solid-js";
import { CHIP_SEPARATOR } from "../../app/consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import type { Failure } from "../explorer/failure";
import { CANCEL_KEY } from "../scan/consts";
import { DeleteButton, Reading } from "./Detail";
import { complete, ConflictHost, createSaving, Fields, startDraft, type Saving } from "./Editor";
import {
  POPUP_TAB_PREFIX,
  POPUP_TITLE_ID,
  SCRIM_GRACE_MS,
  STATUS,
  VIEW,
  type View,
} from "./consts";
import { whenLong } from "./format";
import { Author, StatusPill } from "./Marks";
import { Origin } from "./Origin";
import { Problem } from "./Problem";
import { ScopeLink } from "./Scope";
import { backToReading, clearChoice, currentView, detailError, detailOf, showView } from "./state";
import type { Instruction } from "./types";
import styles from "./Popup.module.css";
import page from "./Instructions.module.css";

/** The cross at the top right: it closes the popup (the same as Esc). */
function Cross(props: { onClick: () => void; ref: (el: HTMLButtonElement) => void }) {
  return (
    <button
      type="button"
      ref={props.ref}
      class={styles.cross}
      aria-label={t(I18N_KEYS.INSTR_POPUP_CLOSE_HINT)}
      title={t(I18N_KEYS.INSTR_POPUP_CLOSE_HINT)}
      onClick={props.onClick}
    >
      ×
    </button>
  );
}

/** The frame of the popup: a dialog over a scrim. Esc and a click on the scrim ask `onEscape` and
 * `onClose`, Tab stays inside, and the focus goes to the cross first and back to the row when the
 * popup closes. */
function Frame(props: {
  onClose: () => void;
  onEscape: () => void;
  head: JSX.Element;
  children: JSX.Element;
}) {
  const openedAt = Date.now();
  const scrimClick = () => {
    if (Date.now() - openedAt >= SCRIM_GRACE_MS) {
      props.onClose();
    }
  };
  let dialog: HTMLDivElement | undefined;
  let cross: HTMLButtonElement | undefined;
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CANCEL_KEY) {
      props.onEscape();
    }
  });
  useDialogFocus(
    () => dialog,
    () => cross,
  );
  return (
    <Modal
      labelledBy={POPUP_TITLE_ID}
      onClose={scrimClick}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <div class={styles.head}>
        {props.head}
        <Cross ref={(el) => (cross = el)} onClick={props.onClose} />
      </div>
      {props.children}
    </Modal>
  );
}

/** The head of a loaded instruction: its title, what it applies to, its status, author and time. */
function Head(props: { row: Instruction }) {
  return (
    <div class={styles.title}>
      <h2 id={POPUP_TITLE_ID}>{props.row.title}</h2>
      <p class={page.meta}>
        {t(I18N_KEYS.INSTR_APPLIES_TO)} <ScopeLink scope={props.row.scope} onJump={clearChoice} />
        {CHIP_SEPARATOR}
        <StatusPill row={props.row} />
        {CHIP_SEPARATOR}
        <Author row={props.row} />
        {CHIP_SEPARATOR}
        {whenLong(props.row.updated, currentLanguage())}
      </p>
    </div>
  );
}

/** The three tabs. A proposal cannot be edited here: it is reviewed first, so its tab is off and
 * says why. */
function Tabs(props: { row: Instruction }) {
  const tabs = (): TabItem<View>[] => [
    { id: VIEW.read, label: t(I18N_KEYS.INSTR_TAB_READ) },
    { id: VIEW.origin, label: t(I18N_KEYS.INSTR_ORIGIN) },
    {
      id: VIEW.edit,
      label: t(I18N_KEYS.INSTR_EDIT),
      off: props.row.status === STATUS.proposed ? t(I18N_KEYS.INSTR_EDIT_PROPOSED_HINT) : undefined,
    },
  ];
  return (
    <div class={styles.tabs}>
      <TabBar
        tabs={tabs()}
        current={currentView()}
        idPrefix={POPUP_TAB_PREFIX}
        label={t(I18N_KEYS.INSTR_POPUP_TABS_LABEL)}
        onSelect={showView}
      />
    </div>
  );
}

/** The editor of the popup. Once it was opened it stays, so a draft survives a change of tab. */
function EditPanel(props: { state: Saving }) {
  const [visited, setVisited] = createSignal(false);
  createEffect(() => {
    if (currentView() === VIEW.edit) {
      setVisited(true);
    }
  });
  return (
    <Show when={visited()}>
      <div hidden={currentView() !== VIEW.edit} class={styles.form}>
        <Fields draft={props.state.draft()} change={props.state.change} />
        <p class={page.note}>{t(I18N_KEYS.INSTR_EDIT_NOTE)}</p>
      </div>
    </Show>
  );
}

/** What the person is asked when the popup closes with changes that are not saved. */
function DiscardAsk(props: { onDiscard: () => void; onKeep: () => void }) {
  return (
    <>
      <span role="alert" class={page.ask}>
        {t(I18N_KEYS.INSTR_DISCARD_ASK)}
      </span>
      <button type="button" class={page.dangerFilled} onClick={props.onDiscard}>
        {t(I18N_KEYS.INSTR_DISCARD_YES)}
      </button>
      <button type="button" class={page.secondary} onClick={props.onKeep}>
        {t(I18N_KEYS.INSTR_DISCARD_NO)}
      </button>
    </>
  );
}

/** The buttons at the right of the foot: "Discard" and "Save" on the tab of the editor, "Close"
 * on the others. Saving is off until something changed, and says so. */
function Decisions(props: { row: Instruction; state: Saving; onClose: () => void }) {
  const save = () => props.state.saving() || !complete(props.state.draft()) || !props.state.dirty();
  return (
    <Show
      when={currentView() === VIEW.edit}
      fallback={
        <button type="button" class={page.secondary} onClick={props.onClose}>
          {t(I18N_KEYS.INSTR_POPUP_CLOSE)}
        </button>
      }
    >
      <button
        type="button"
        class={page.secondary}
        onClick={() => {
          props.state.reset();
          backToReading();
        }}
      >
        {t(I18N_KEYS.INSTR_DISCARD)}
      </button>
      <button
        type="button"
        class={page.primary}
        disabled={save()}
        title={props.state.dirty() ? undefined : t(I18N_KEYS.INSTR_SAVE_OFF)}
        onClick={() => void props.state.save(props.row)}
      >
        {props.state.saving() ? t(I18N_KEYS.INSTR_SAVING) : t(I18N_KEYS.INSTR_SAVE)}
      </button>
    </Show>
  );
}

/** The foot: "Delete" at the left, and at the right the buttons of the tab, or the question about
 * unsaved changes. */
function Foot(props: {
  project: number;
  row: Instruction;
  state: Saving;
  asking: boolean;
  onFailed: (failure: Failure) => void;
  onClose: () => void;
  onKeep: () => void;
}) {
  return (
    <div class={styles.foot}>
      <DeleteButton project={props.project} row={props.row} onFailed={props.onFailed} />
      <span class={styles.grow} />
      <Show
        when={props.asking}
        fallback={<Decisions row={props.row} state={props.state} onClose={props.onClose} />}
      >
        <DiscardAsk onDiscard={clearChoice} onKeep={props.onKeep} />
      </Show>
    </div>
  );
}

/** The popup of a loaded instruction (mock 72 a): the head, the tabs Read, Origin and Edit, and the
 * foot. Closing with changes that are not saved asks first; a conflict dialog opens over it. */
function Loaded(props: { project: number; row: Instruction }) {
  const state = createSaving(() => props.project, startDraft(props.row));
  const [asking, setAsking] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const close = () => (state.dirty() ? setAsking(true) : clearChoice());
  const escape = () => {
    if (state.conflict() === null) {
      return asking() ? setAsking(false) : close();
    }
  };
  return (
    <Frame onClose={close} onEscape={escape} head={<Head row={props.row} />}>
      <Tabs row={props.row} />
      <div class={styles.body}>
        <Show when={currentView() === VIEW.read}>
          <Reading row={props.row} />
        </Show>
        <Show when={currentView() === VIEW.origin}>
          <Origin row={props.row} />
        </Show>
        <EditPanel state={state} />
        <Show when={failure() ?? state.failure()}>
          {(failed) => <Problem failure={failed()} />}
        </Show>
      </div>
      <Foot
        project={props.project}
        row={props.row}
        state={state}
        asking={asking()}
        onFailed={setFailure}
        onClose={close}
        onKeep={() => setAsking(false)}
      />
      <ConflictHost state={state} />
    </Frame>
  );
}

/** The popup that a chosen instruction opens (ADR 0153, mock 72 a): it replaces the box at the right
 * of the list. Until the instruction is read it shows nothing; if it cannot be read it shows why. */
export function InstructionPopup(props: { project: number }) {
  return (
    <>
      <Show when={detailOf()}>{(row) => <Loaded project={props.project} row={row()} />}</Show>
      <Show when={detailError()}>
        {(failed) => (
          <Frame
            onClose={clearChoice}
            onEscape={clearChoice}
            head={<h2 id={POPUP_TITLE_ID}>{t(I18N_KEYS.INSTR_TITLE)}</h2>}
          >
            <div class={styles.body}>
              <Problem failure={failed()} />
            </div>
          </Frame>
        )}
      </Show>
    </>
  );
}
