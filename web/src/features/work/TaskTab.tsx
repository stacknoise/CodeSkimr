import { For, Match, Show, Switch } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { FILE_STATE, FILE_STATE_NOTE, TASK, TASK_SOURCE_TEXT } from "./consts";
import { openWork } from "./page";
import { workTask, type Names, type TaskAnswer } from "./task";
import styles from "./WorkScreen.module.css";
import own from "./TaskTab.module.css";

/** Names one by one; where the server cut the list, how many are left out. */
function NameList(props: { names: Names }) {
  return (
    <ul class={own.names}>
      <For each={props.names.items} fallback={<li>{t(I18N_KEYS.WORK_TASK_NOTHING)}</li>}>
        {(name) => (
          <li>
            <span class={styles.branch}>{name}</span>
          </li>
        )}
      </For>
      <Show when={props.names.total > props.names.items.length}>
        <li>
          {t(I18N_KEYS.WORK_TASK_MORE, { count: props.names.total - props.names.items.length })}
        </li>
      </Show>
    </ul>
  );
}

/** One group of the sorting of the changes: its title and its names. */
function Group(props: { title: MessageKey; names: Names }) {
  return (
    <section class={`${styles.notice} ${own.group}`}>
      <h3>
        {t(props.title)} <Pill>{String(props.names.total)}</Pill>
      </h3>
      <NameList names={props.names} />
    </section>
  );
}

/** The changed symbols of the work against the task: inside, beyond, expected but not changed. */
function Report(props: { answer: TaskAnswer }) {
  const hasScope = () => props.answer.modules.length + props.answer.symbols.length > 0;
  return (
    <Switch>
      <Match when={!hasScope()}>
        <p class={styles.sub}>{t(I18N_KEYS.WORK_TASK_NO_SCOPE)}</p>
      </Match>
      <Match when={props.answer.report === null}>
        <p class={styles.sub}>{t(I18N_KEYS.WORK_TASK_NO_REPORT)}</p>
      </Match>
      <Match when={props.answer.report}>
        {(report) => (
          <>
            <Show when={props.answer.changes_cut}>
              <p class={styles.sub}>{t(I18N_KEYS.WORK_TASK_CUT)}</p>
            </Show>
            <div class={own.groups}>
              <Group title={I18N_KEYS.WORK_TASK_INSIDE} names={report().inside} />
              <Group title={I18N_KEYS.WORK_TASK_BEYOND} names={report().beyond} />
              <Group title={I18N_KEYS.WORK_TASK_UNCHANGED} names={report().unchanged} />
            </div>
          </>
        )}
      </Match>
    </Switch>
  );
}

/** The text of the source of a task; empty for none. */
function sourceText(source: string | null): string {
  const key = source === null ? undefined : TASK_SOURCE_TEXT[source];
  return key === undefined ? (source ?? "") : t(key);
}

/** The task as text, where it came from and what it names. The text is untrusted: it is set as a
 * text node, which the browser never runs. */
function TaskText(props: { answer: TaskAnswer }) {
  const names = (items: string[]) => ({ total: items.length, items });
  return (
    <>
      <p class={own.label}>
        <span>{t(I18N_KEYS.WORK_TASK_SOURCE)}</span>
        <Pill>{sourceText(props.answer.source)}</Pill>
      </p>
      <Show when={props.answer.text}>{(text) => <p class={own.text}>{text()}</p>}</Show>
      <Show when={props.answer.modules.length > 0}>
        <p class={own.label}>{t(I18N_KEYS.WORK_TASK_MODULES)}</p>
        <NameList names={names(props.answer.modules)} />
      </Show>
      <Show when={props.answer.symbols.length > 0}>
        <p class={own.label}>{t(I18N_KEYS.WORK_TASK_SYMBOLS)}</p>
        <NameList names={names(props.answer.symbols)} />
      </Show>
    </>
  );
}

/** The answer: the task with its note, or the reason there is none. */
function Task(props: { answer: TaskAnswer }) {
  const note = () => FILE_STATE_NOTE[props.answer.file];
  return (
    <Show
      when={props.answer.source !== null}
      fallback={
        <div class={styles.notice} role="status">
          <h2>{t(I18N_KEYS.WORK_TASK_NONE_TITLE)}</h2>
          <p>{t(note() ?? I18N_KEYS.WORK_TASK_MISSING)}</p>
        </div>
      }
    >
      <div class={styles.notice}>
        <p>{t(I18N_KEYS.WORK_TASK_UNTRUSTED)}</p>
        <TaskText answer={props.answer} />
      </div>
      <Show when={props.answer.file === FILE_STATE.read}>
        <Report answer={props.answer} />
      </Show>
    </Show>
  );
}

/** The tab "Task" of the page of a work: the task of the agent and the changes held against it. */
export function TaskTab() {
  return (
    <Switch>
      <Match when={workTask().status === TASK.failed && workTask().work === openWork()}>
        <LoadFailure
          failure={{ code: workTask().code }}
          fallback={I18N_KEYS.WORK_TASK_LOAD_FAILED}
        />
      </Match>
      <Match when={workTask().status === TASK.ready && workTask().work === openWork()}>
        <Show when={workTask().answer}>{(answer) => <Task answer={answer()} />}</Show>
      </Match>
      <Match when={true}>
        <p class={styles.empty}>{t(I18N_KEYS.WORK_TASK_LOADING)}</p>
      </Match>
    </Switch>
  );
}
