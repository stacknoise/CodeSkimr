import { ARIA_ROLE, ICON_NAMES } from "../../shared/ui/consts";
import { createSignal, Show, type JSX } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { Icon } from "../../shared/ui/Icon";
import { BareButton, Button, DangerButton } from "../../shared/ui/Button";
import { deleteAnnotation, updateAnnotation } from "./api";
import { MS_PER_SECOND, ORIGIN, STATUS } from "./consts";
import { dueDate, isLate, shortDate } from "./format";
import { NoteForm, TaskForm } from "./Forms";
import { RichText } from "./RichText";
import { change, type ChangeFailure } from "./store";
import { useScanLock } from "./InProject";
import type { Annotation, Draft } from "./types";
import styles from "./Cards.module.css";

/** The first click of "Delete": a text button, or a trash icon with the text as its tooltip. */
function DeleteTrigger(props: { icon: boolean; onAsk: () => void }) {
  const lock = useScanLock();
  return (
    <Show
      when={props.icon}
      fallback={
        <Button small {...lock} onClick={props.onAsk}>
          {t(I18N_KEYS.ANNOTATIONS_DELETE)}
        </Button>
      }
    >
      <Button
        icon
        small
        {...lock}
        title={lock.title ?? t(I18N_KEYS.ANNOTATIONS_DELETE)}
        aria-label={t(I18N_KEYS.ANNOTATIONS_DELETE)}
        onClick={props.onAsk}
      >
        <Icon name={ICON_NAMES.trash} />
      </Button>
    </Show>
  );
}

/** "Delete" of a card: it asks once more before it deletes. Also used by the board. */
export function DeleteAction(props: {
  /** The button is a trash icon (with the text as its tooltip) and not a text button. */
  icon?: boolean;
  onDelete: () => Promise<ChangeFailure | null>;
  onFailed: (failure: ChangeFailure) => void;
}) {
  const lock = useScanLock();
  const [asking, setAsking] = createSignal(false);
  const remove = async () => {
    const failure = await props.onDelete();
    setAsking(false);
    if (failure !== null) {
      props.onFailed(failure);
    }
  };
  return (
    <Show
      when={asking()}
      fallback={<DeleteTrigger icon={props.icon === true} onAsk={() => setAsking(true)} />}
    >
      <DangerButton small {...lock} onClick={() => void remove()}>
        {t(I18N_KEYS.ANNOTATIONS_DELETE_CONFIRM)}
      </DangerButton>
      <Button small onClick={() => setAsking(false)}>
        {t(I18N_KEYS.ANNOTATIONS_CANCEL)}
      </Button>
    </Show>
  );
}

/** The buttons of a card in a row: `children` (for example "Edit") and "Delete". */
export function ActionRow(props: { children?: JSX.Element; label?: string }) {
  return (
    <span class={styles.actions} role={props.label ? "group" : undefined} aria-label={props.label}>
      {props.children}
    </span>
  );
}

/** "Edit" and "Delete" of a card. */
function CardActions(props: {
  onEdit: () => void;
  onDelete: () => Promise<ChangeFailure | null>;
  onFailed: (failure: ChangeFailure) => void;
}) {
  const lock = useScanLock();
  return (
    <ActionRow>
      <Button small {...lock} onClick={props.onEdit}>
        {t(I18N_KEYS.ANNOTATIONS_EDIT)}
      </Button>
      <DeleteAction onDelete={props.onDelete} onFailed={props.onFailed} />
    </ActionRow>
  );
}

/** Who wrote it and when. */
function Byline(props: { item: Annotation }) {
  return (
    <span>
      {t(I18N_KEYS.ANNOTATIONS_BY, {
        author: props.item.author,
        date: shortDate(props.item.updated, currentLanguage()),
      })}
    </span>
  );
}

/** Changes an annotation, and removes it, on the server. */
function useEdits(project: number, item: () => Annotation) {
  return {
    update: (draft: Draft) => change(project, () => updateAnnotation(project, item().id, draft)),
    remove: () => change(project, () => deleteAnnotation(project, item().id)),
  };
}

/** A note of the side panel (mock 14): its text, who wrote it and when, and the buttons. */
export function NoteCard(props: {
  project: number;
  note: Annotation;
  onFailed: (failure: ChangeFailure) => void;
}) {
  const [editing, setEditing] = createSignal(false);
  const edits = useEdits(props.project, () => props.note);
  return (
    <Show
      when={!editing()}
      fallback={
        <NoteForm
          initial={props.note.text ?? ""}
          save={(text) => edits.update({ text })}
          onClose={() => setEditing(false)}
        />
      }
    >
      <div class={styles.note}>
        <RichText text={props.note.text ?? ""} />
        <small class={styles.meta}>
          <Byline item={props.note} />
          <CardActions
            onEdit={() => setEditing(true)}
            onDelete={edits.remove}
            onFailed={props.onFailed}
          />
        </small>
      </div>
    </Show>
  );
}

/** The line under the title of a task: the due date, late or not, and the assignee. */
export function TaskMeta(props: { task: Annotation }) {
  const due = () => props.task.due ?? null;
  const late = () => {
    const at = due();
    return (
      at !== null && props.task.status !== STATUS.done && isLate(at, Date.now() / MS_PER_SECOND)
    );
  };
  return (
    <span class={cx(styles.taskMeta, late() && styles.late)}>
      <Show when={due()} fallback={t(I18N_KEYS.ANNOTATIONS_TASK_NO_DUE)}>
        {(at) =>
          t(late() ? I18N_KEYS.ANNOTATIONS_TASK_LATE : I18N_KEYS.ANNOTATIONS_TASK_DUE_LINE, {
            date: dueDate(at(), currentLanguage()),
          })
        }
      </Show>
      <Show when={props.task.assignee}>
        {(name) => (
          <span class={styles.assignee}>
            {t(I18N_KEYS.ANNOTATIONS_TASK_ASSIGNED, { name: name() })}
          </span>
        )}
      </Show>
      <Show when={props.task.origin === ORIGIN.aiReview}>
        <span class={styles.origin} title={t(I18N_KEYS.ANNOTATIONS_ORIGIN_AI_REVIEW_HINT)}>
          {t(I18N_KEYS.ANNOTATIONS_ORIGIN_AI_REVIEW)}
        </span>
      </Show>
    </span>
  );
}

/** The box of a task: done or not, as a real checkbox button. */
function Check(props: { task: Annotation; onToggle: () => void }) {
  const lock = useScanLock();
  const done = () => props.task.status === STATUS.done;
  return (
    <BareButton
      role={ARIA_ROLE.checkbox}
      class={cx(styles.box, done() && styles.done)}
      aria-checked={done()}
      aria-label={t(I18N_KEYS.ANNOTATIONS_TASK_DONE_TOGGLE, { title: props.task.title ?? "" })}
      {...lock}
      onClick={props.onToggle}
    />
  );
}

/** Title, description, due date and buttons of a task. */
function TaskBody(props: {
  task: Annotation;
  onEdit: () => void;
  onDelete: () => Promise<ChangeFailure | null>;
  onFailed: (failure: ChangeFailure) => void;
}) {
  return (
    <div class={styles.taskBody}>
      <span class={cx(styles.title, props.task.status === STATUS.done && styles.struck)}>
        {props.task.title}
      </span>
      <Show when={props.task.text}>
        {(text) => (
          <span class={styles.description}>
            <RichText text={text()} origin={props.task.origin} />
          </span>
        )}
      </Show>
      <TaskMeta task={props.task} />
      <CardActions onEdit={props.onEdit} onDelete={props.onDelete} onFailed={props.onFailed} />
    </div>
  );
}

/** A task of the side panel (mock 14): check box, title, due date and assignee. */
export function TaskCard(props: {
  project: number;
  task: Annotation;
  onFailed: (failure: ChangeFailure) => void;
}) {
  const [editing, setEditing] = createSignal(false);
  const edits = useEdits(props.project, () => props.task);
  const toggle = async () => {
    const done = props.task.status === STATUS.done;
    const failure = await edits.update({ status: done ? STATUS.open : STATUS.done });
    if (failure !== null) {
      props.onFailed(failure);
    }
  };
  return (
    <Show
      when={!editing()}
      fallback={
        <TaskForm initial={props.task} save={edits.update} onClose={() => setEditing(false)} />
      }
    >
      <div class={styles.task}>
        <Check task={props.task} onToggle={() => void toggle()} />
        <TaskBody
          task={props.task}
          onEdit={() => setEditing(true)}
          onDelete={edits.remove}
          onFailed={props.onFailed}
        />
      </div>
    </Show>
  );
}
