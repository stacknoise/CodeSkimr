import { createEffect, createSignal, For, Match, on, onCleanup, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { BareButton, Button, PrimaryButton } from "../../shared/ui/Button";
import { COPY, TONE } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { TextInput } from "../../shared/ui/TextInput";
import { Figure } from "../change/Figure";
import { readReviewLevels, resetReview as resetChangeReview } from "../change/review";
import { ReviewWork } from "../change/ReviewWork";
import parts from "../change/Parts.module.css";
import { donePercent, itemKey } from "../change/reviewRows";
import { FRESHNESS_PILL, ITEM_STATE } from "../change/reviewConsts";
import type { ReviewAnswer, ReviewItem } from "../change/reviewTypes";
import {
  OBJECTION_KINDS,
  OBJECTION_TEXT,
  REASON_MAX,
  REVIEW,
  REVIEW_COLUMNS,
  REVIEW_TABLE_KEY,
  SORT_KEY,
} from "./consts";
import { activeProject } from "../../shared/project/active";
import { changeDraft, draftOf, dropDraft, dropDrafts } from "./drafts";
import { openWork } from "./page";
import {
  actionFailed,
  copyShown,
  hideCopy,
  loadCopy,
  noteChange,
  objectTo,
  tick,
  withdrawFrom,
  workReview,
} from "./review";
import styles from "./WorkScreen.module.css";
import own from "./ReviewTab.module.css";

const columns = createTableColumns(
  REVIEW_TABLE_KEY,
  REVIEW_COLUMNS.map((column) => column.id),
  true,
);

/** The text of a kind of objection. */
function kindText(kind: string): string {
  return t(OBJECTION_TEXT[kind] ?? I18N_KEYS.WORK_REVIEW_KIND_OTHER);
}

/** The figures at the head: how far the review is, what is objected, what changed again. */
function Figures(props: { review: ReviewAnswer }) {
  const progress = () => props.review.progress;
  const objected = () => props.review.items.filter((item) => item.objection).length;
  return (
    <div class={parts.figures}>
      <Figure
        label={t(I18N_KEYS.WORK_REVIEW_CARD_CHECKED)}
        value={String(progress().checked - progress().changed_again)}
        small={t(I18N_KEYS.WORK_REVIEW_CARD_OF, {
          total: progress().total,
          percent: donePercent(progress()),
        })}
      />
      <Figure label={t(I18N_KEYS.WORK_REVIEW_CARD_OBJECTED)} value={String(objected())} />
      <Figure
        label={t(I18N_KEYS.WORK_REVIEW_CARD_AGAIN)}
        value={String(progress().changed_again)}
      />
    </div>
  );
}

/** The form that asks for the kind and the reason of an objection. The reason is one line. */
function ObjectForm(props: { item: ReviewItem; onDone?: () => void }) {
  const kind = () => draftOf(props.item).kind;
  const reason = () => draftOf(props.item).reason;
  const setKind = (value: string) => changeDraft(props.item, { kind: value });
  const setReason = (value: string) => changeDraft(props.item, { reason: value });
  const finish = () => {
    dropDraft(props.item);
    props.onDone?.();
  };
  const save = async () => {
    if ((await objectTo(props.item, kind(), reason().trim())) || actionFailed()) {
      finish();
    }
  };
  return (
    <div class={own.form}>
      <label class={own.field}>
        {t(I18N_KEYS.WORK_REVIEW_KIND_LABEL)}
        <Select value={kind()} onChange={(event) => setKind(event.currentTarget.value)}>
          <For each={sortedOptions(OBJECTION_KINDS, kindText)}>
            {(one) => <option value={one}>{kindText(one)}</option>}
          </For>
        </Select>
      </label>
      <label class={`${own.field} ${own.reason}`}>
        {t(I18N_KEYS.WORK_REVIEW_REASON_LABEL)}
        <TextInput
          value={reason()}
          maxLength={REASON_MAX}
          placeholder={t(I18N_KEYS.WORK_REVIEW_REASON_PLACEHOLDER)}
          onInput={(event) => setReason(event.currentTarget.value)}
        />
      </label>
      <PrimaryButton disabled={reason().trim() === ""} onClick={() => void save()}>
        {t(I18N_KEYS.WORK_REVIEW_OBJECT_SEND)}
      </PrimaryButton>
      <Button onClick={finish}>{t(I18N_KEYS.WORK_REVIEW_OBJECT_CANCEL)}</Button>
    </div>
  );
}

/** The pills of an item: its state, and that it changed again or is gone. */
function StateCell(props: { item: ReviewItem }) {
  const again = () => FRESHNESS_PILL[props.item.freshness];
  return (
    <>
      <Pill>{t(STATE_TEXT[props.item.state] ?? I18N_KEYS.WORK_REVIEW_STATE_OPEN)}</Pill>
      <Show when={again()}>{(pill) => <Pill tone={pill().tone}>{t(pill().label)}</Pill>}</Show>
      <Show when={props.item.environment_changed}>
        <Pill tone={TONE.warn}>{t(I18N_KEYS.WORK_REVIEW_ENVIRONMENT)}</Pill>
      </Show>
    </>
  );
}

const STATE_TEXT: Record<string, Parameters<typeof t>[0]> = {
  [ITEM_STATE.open]: I18N_KEYS.WORK_REVIEW_STATE_OPEN,
  [ITEM_STATE.checked]: I18N_KEYS.WORK_REVIEW_STATE_CHECKED,
  [ITEM_STATE.later]: I18N_KEYS.WORK_REVIEW_STATE_LATER,
};

/** The objection to an item: its kind, the reason (text of the person), whether it improved, and the
 * button to object or to take it back. */
function ObjectionCell(props: { item: ReviewItem; onObject: () => void }) {
  return (
    <div class={own.actions}>
      <Show
        when={props.item.objection}
        fallback={
          <Button small onClick={props.onObject}>
            {t(I18N_KEYS.WORK_REVIEW_OBJECT)}
          </Button>
        }
      >
        {(objection) => (
          <>
            <Pill tone={TONE.warn}>{kindText(objection().kind)}</Pill>
            <span>{objection().reason}</span>
            <Show when={objection().improved}>
              <Pill tone={TONE.good}>{t(I18N_KEYS.WORK_REVIEW_IMPROVED)}</Pill>
            </Show>
            <Button small onClick={() => void withdrawFrom(props.item)}>
              {t(I18N_KEYS.WORK_REVIEW_WITHDRAW)}
            </Button>
          </>
        )}
      </Show>
    </div>
  );
}

/** The objection to an item with its form: shown in the working mode under the code. */
function ObjectionBox(props: { item: ReviewItem }) {
  const open = () => draftOf(props.item).open;
  return (
    <Show
      when={open()}
      fallback={
        <ObjectionCell item={props.item} onObject={() => changeDraft(props.item, { open: true })} />
      }
    >
      <ObjectForm item={props.item} />
    </Show>
  );
}

/** One row of the review. */
function Row(props: { item: ReviewItem; editing: boolean; onEdit: (on: boolean) => void }) {
  const ticked = () => props.item.state === ITEM_STATE.checked;
  return (
    <tr>
      <td>
        <input
          type="checkbox"
          checked={ticked()}
          aria-label={t(I18N_KEYS.WORK_REVIEW_TICK, { name: props.item.name })}
          onChange={(event) => {
            const box = event.currentTarget;
            void tick(props.item).then(() => {
              box.checked = ticked();
            });
          }}
        />
      </td>
      <td class={styles.branch} title={props.item.name}>
        {props.item.name}
      </td>
      <td>
        <StateCell item={props.item} />
      </td>
      <td>
        <Show
          when={props.editing}
          fallback={<ObjectionCell item={props.item} onObject={() => props.onEdit(true)} />}
        >
          <ObjectForm item={props.item} onDone={() => props.onEdit(false)} />
        </Show>
      </td>
    </tr>
  );
}

/** The items of the review in a sorted table. */
function Items(props: { review: ReviewAnswer }) {
  const [editing, setEditing] = createSignal<string | null>(null);
  const sorting = createSorting(
    () => props.review.items,
    (row, column) => String(row[column as keyof ReviewItem] ?? ""),
    SORT_KEY,
  );
  return (
    <div class={styles.card}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={REVIEW_COLUMNS}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>
          {(item) => (
            <Row
              item={item}
              editing={editing() === itemKey(item)}
              onEdit={(on) => setEditing(on ? itemKey(item) : null)}
            />
          )}
        </For>
      </SortedTable>
    </div>
  );
}

/** The text for an agent, exactly as it is copied, with its length and the button to copy it. */
function CopyText() {
  const { state, copy } = createCopier();
  return (
    <Show when={copyShown()}>
      {(shown) => (
        <section class={`${styles.notice} ${own.copy}`}>
          <h3>{t(I18N_KEYS.WORK_REVIEW_COPY_TITLE)}</h3>
          <p class={styles.sub}>{t(I18N_KEYS.WORK_REVIEW_COPY_NOTE)}</p>
          <Show
            when={shown().objections > 0}
            fallback={<p>{t(I18N_KEYS.WORK_REVIEW_COPY_NONE)}</p>}
          >
            {/* code-plain: the text for an agent is prose, not source code */}
            <pre class={own.text}>{shown().text}</pre>
            <div class={own.actions}>
              <span class={styles.sub}>
                {t(I18N_KEYS.WORK_REVIEW_COPY_LENGTH, {
                  length: shown().length,
                  count: shown().objections,
                })}
              </span>
              <Button onClick={() => copy(shown().text)}>
                {state() === COPY.copied
                  ? t(I18N_KEYS.WORK_REVIEW_COPY_COPIED)
                  : t(I18N_KEYS.WORK_REVIEW_COPY_COPY)}
              </Button>
              <Show when={state() === COPY.failed}>
                <span role="alert">{t(I18N_KEYS.WORK_REVIEW_COPY_FAILED)}</span>
              </Show>
            </div>
          </Show>
          <Button onClick={hideCopy}>{t(I18N_KEYS.WORK_REVIEW_OBJECT_CANCEL)}</Button>
        </section>
      )}
    </Show>
  );
}

/** The review: figures, items, and the text for an agent. */
function Ready(props: { review: ReviewAnswer }) {
  const [working, setWorking] = createSignal(false);
  const project = () => activeProject() ?? 0;
  // The working mode reads the levels of the symbols (the reasons of their place in the queue);
  // what it keeps in the store of the view "Review" of the changes is forgotten when it goes.
  createEffect(() => {
    if (working()) {
      readReviewLevels(project(), props.review.id);
    }
  });
  // Another review starts without the drafts of the one before.
  createEffect(on(() => props.review.id, dropDrafts, { defer: true }));
  onCleanup(() => {
    resetChangeReview();
    dropDrafts();
  });
  return (
    <>
      <Figures review={props.review} />
      <Show when={actionFailed()}>
        <p role="alert">{t(I18N_KEYS.WORK_REVIEW_ACTION_FAILED)}</p>
      </Show>
      <BareButton onClick={() => setWorking(!working())}>
        {t(working() ? I18N_KEYS.CHANGE_REVIEW_MODE_OVERVIEW : I18N_KEYS.CHANGE_REVIEW_MODE_WORK)}
      </BareButton>
      <Show when={working()} fallback={<Items review={props.review} />}>
        <ReviewWork
          project={project()}
          review={props.review}
          onChanged={(done) => void noteChange(done)}
          extra={(item) => <ObjectionBox item={item} />}
        />
      </Show>
      <div class={own.copy}>
        <Button onClick={() => void loadCopy()}>{t(I18N_KEYS.WORK_REVIEW_COPY_SHOW)}</Button>
      </div>
      <CopyText />
    </>
  );
}

/** The tab "Review" of the page of a work (ADR 0315): the items the work changed, ticks and
 * objections, and the text that sends the objections back to an agent. */
export function ReviewTab() {
  // What was read for another work is not shown, nor can its items be ticked.
  const current = () => workReview().work === openWork();
  return (
    <Switch>
      <Match when={current() && workReview().status === REVIEW.none}>
        <div class={styles.notice} role="status">
          <h2>{t(I18N_KEYS.WORK_REVIEW_NONE_TITLE)}</h2>
          <p>{t(I18N_KEYS.WORK_REVIEW_NONE_NOTE)}</p>
        </div>
      </Match>
      <Match when={current() && workReview().status === REVIEW.failed}>
        <LoadFailure
          failure={{ code: workReview().code }}
          fallback={I18N_KEYS.WORK_REVIEW_FAILED}
        />
      </Match>
      <Match when={current() && workReview().review}>
        {(review) => <Ready review={review()} />}
      </Match>
      <Match when={true}>
        <p class={styles.empty}>{t(I18N_KEYS.WORK_REVIEW_LOADING)}</p>
      </Match>
    </Switch>
  );
}
