import { createEffect, createMemo, createSignal, For, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SCROLL_KEY_ATTRIBUTE } from "../../shared/navigation/consts";
import { BareButton, DangerButton, PrimaryButton } from "../../shared/ui/Button";
import { Pill } from "../../shared/ui/Pill";
import { Select } from "../../shared/ui/Select";
import { TextInput } from "../../shared/ui/TextInput";
import { TONE } from "../../shared/ui/consts";
import { changePicked } from "./change";
import { REVIEW_NAME_MAX } from "./consts";
import { Figure } from "./Figure";
import {
  deleteReview,
  loadReviews,
  reviewBusy,
  reviewFailure,
  reviewLevels,
  reviewList,
  reviewShown,
  resetReview,
  setItemState,
  showReview,
  startReview,
} from "./review";
import {
  FRESHNESS,
  FRESHNESS_PILL,
  ITEM_STATE,
  REVIEW_FILTER,
  REVIEW_FILTERS,
  REVIEW_ROW_PREFIX,
  SCROLL_KEY_REVIEW,
} from "./reviewConsts";
import {
  changedAgain,
  donePercent,
  itemKey,
  levelProgress,
  visibleItems,
  type LevelIndex,
} from "./reviewRows";
import { ReviewWork } from "./ReviewWork";
import { RISK_PILL } from "./consts";
import { reasonsText } from "./risk";
import type { ReviewAnswer, ReviewItem } from "./reviewTypes";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import parts from "./Parts.module.css";
import styles from "./ReviewTab.module.css";

/** The figures of a review: how far it is and what is left. */
function Overview(props: { review: ReviewAnswer }) {
  const progress = () => props.review.progress;
  return (
    <div class={parts.figures}>
      <Figure
        label={t(I18N_KEYS.CHANGE_REVIEW_CARD_CHECKED)}
        value={String(progress().checked - progress().changed_again)}
        small={t(I18N_KEYS.CHANGE_REVIEW_CARD_OF, {
          total: progress().total,
          percent: donePercent(progress()),
        })}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_REVIEW_CARD_AGAIN)}
        value={String(progress().changed_again)}
        hint={t(I18N_KEYS.CHANGE_REVIEW_CARD_AGAIN_HINT)}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_REVIEW_CARD_LATER)}
        value={String(progress().later)}
        hint={t(I18N_KEYS.CHANGE_REVIEW_CARD_LATER_HINT)}
      />
      <For each={levelProgress(props.review.items, reviewLevels())}>
        {(one) => (
          <Figure
            label={t(RISK_PILL[one.level]?.label ?? I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE)}
            value={t(I18N_KEYS.CHANGE_REVIEW_CARD_LEVEL, {
              checked: one.checked,
              total: one.total,
            })}
          />
        )}
      </For>
    </div>
  );
}

/** The pill of an item that changed since it was checked, or is gone. */
function AgainPill(props: { item: ReviewItem }) {
  return (
    <Show when={FRESHNESS_PILL[props.item.freshness]}>
      {(pill) => <Pill tone={pill().tone}>{t(pill().label)}</Pill>}
    </Show>
  );
}

/** The tick of an item: it shows what the server holds, also after a command that failed. */
function Tick(props: { item: ReviewItem; busy: boolean; onTick: () => Promise<void> }) {
  const ticked = () => props.item.state === ITEM_STATE.checked && !changedAgain(props.item);
  return (
    <input
      type="checkbox"
      checked={ticked()}
      disabled={props.busy}
      aria-label={t(I18N_KEYS.CHANGE_REVIEW_TICK, { name: props.item.name })}
      onChange={(event) => {
        const box = event.currentTarget;
        void props.onTick().then(() => {
          box.checked = ticked();
        });
      }}
    />
  );
}

/** The level of an item with the reasons behind it, or nothing before the levels are read. */
function LevelCell(props: { item: ReviewItem; levels: LevelIndex }) {
  const level = () => props.levels.get(itemKey(props.item));
  return (
    <Show when={level()}>
      {(own) => (
        <div class={styles.pills} title={reasonsText(own())}>
          <Pill tone={RISK_PILL[own().level]?.tone ?? TONE.neutral}>
            {t(RISK_PILL[own().level]?.label ?? I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE)}
          </Pill>
        </div>
      )}
    </Show>
  );
}

/** One row: the tick, the name with its pills and the button that puts the item off. */
function Row(props: { project: number; review: ReviewAnswer; item: ReviewItem }) {
  const act = (state: string) => setItemState(props.project, props.review, props.item, state);
  return (
    <tr id={`${REVIEW_ROW_PREFIX}${itemKey(props.item)}`}>
      <td class={styles.check}>
        <Tick item={props.item} busy={reviewBusy()} onTick={() => act(ITEM_STATE.checked)} />
      </td>
      <td class={props.item.freshness === FRESHNESS.gone ? parts.gone : parts.name}>
        {props.item.name}
      </td>
      <td>
        <LevelCell item={props.item} levels={reviewLevels()} />
      </td>
      <td>
        <div class={styles.pills}>
          <AgainPill item={props.item} />
          <Show when={props.item.state === ITEM_STATE.later}>
            <Pill tone={TONE.accent}>{t(I18N_KEYS.CHANGE_REVIEW_LATER_PILL)}</Pill>
          </Show>
        </div>
      </td>
      <td>
        <BareButton disabled={reviewBusy()} onClick={() => void act(ITEM_STATE.later)}>
          {t(
            props.item.state === ITEM_STATE.later
              ? I18N_KEYS.CHANGE_REVIEW_LATER_UNDO
              : I18N_KEYS.CHANGE_REVIEW_LATER,
          )}
        </BareButton>
      </td>
    </tr>
  );
}

/** The search field and the choice of what the list shows. */
function Filters(props: {
  text: string;
  filter: string;
  onText: (text: string) => void;
  onFilter: (filter: string) => void;
}) {
  return (
    <div class={styles.bar}>
      <TextInput
        type="search"
        value={props.text}
        placeholder={t(I18N_KEYS.CHANGE_REVIEW_SEARCH)}
        aria-label={t(I18N_KEYS.CHANGE_REVIEW_SEARCH)}
        onInput={(event) => props.onText(event.currentTarget.value)}
      />
      {/* dropdown-order: from the most to the least to look at, as the choices are named */}
      <Select
        aria-label={t(I18N_KEYS.CHANGE_REVIEW_FILTER_LABEL)}
        value={props.filter}
        onChange={(event) => props.onFilter(event.currentTarget.value)}
      >
        <For each={REVIEW_FILTERS}>
          {(choice) => (
            <option value={choice.id} selected={props.filter === choice.id}>
              {t(choice.label)}
            </option>
          )}
        </For>
      </Select>
    </div>
  );
}

/** The list of the items in the order of the review, with the search and the choice of what shows. */
function Items(props: { project: number; review: ReviewAnswer }) {
  const [filter, setFilter] = createSignal<string>(REVIEW_FILTER.left);
  const [text, setText] = createSignal("");
  const rows = createMemo(() => visibleItems(props.review.items, filter(), text()));
  return (
    <>
      <Filters text={text()} filter={filter()} onText={setText} onFilter={setFilter} />
      <div class={styles.scroll} {...{ [SCROLL_KEY_ATTRIBUTE]: SCROLL_KEY_REVIEW }}>
        {/* table-plain: the list keeps the order of the review, highest level first (ADR 0291) */}
        <table class={parts.table} aria-label={t(I18N_KEYS.CHANGE_REVIEW_TABLE_LABEL)}>
          <thead>
            <tr>
              <th />
              <th>{t(I18N_KEYS.CHANGE_REVIEW_HEAD_NAME)}</th>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_HEAD_LEVEL)}</th>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_HEAD_STATE)}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            <For each={rows()}>
              {(item) => <Row project={props.project} review={props.review} item={item} />}
            </For>
          </tbody>
        </table>
      </div>
    </>
  );
}

/** The field and the button that start a review of the difference the screen shows. */
function Start(props: { project: number }) {
  const [name, setName] = createSignal("");
  const ready = () => name().trim() !== "" && !reviewBusy();
  return (
    <div class={styles.start}>
      <TextInput
        value={name()}
        maxLength={REVIEW_NAME_MAX}
        placeholder={t(I18N_KEYS.CHANGE_REVIEW_NAME_PLACEHOLDER)}
        aria-label={t(I18N_KEYS.CHANGE_REVIEW_NAME_LABEL)}
        onInput={(event) => setName(event.currentTarget.value)}
      />
      <PrimaryButton
        disabled={!ready()}
        onClick={() => {
          void startReview(props.project, name().trim(), changePicked()).then((started) => {
            if (started) {
              setName("");
            }
          });
        }}
      >
        {t(I18N_KEYS.CHANGE_REVIEW_START)}
      </PrimaryButton>
    </div>
  );
}

/** The choice of the review, and the buttons to start another and to delete this one. */
function Head(props: {
  project: number;
  review: ReviewAnswer;
  working: boolean;
  onMode: () => void;
}) {
  return (
    <div class={styles.bar}>
      {/* dropdown-order: the reviews in the order they were made */}
      <Select
        class={styles.name}
        aria-label={t(I18N_KEYS.CHANGE_REVIEW_CHOOSE)}
        value={String(props.review.id)}
        onChange={(event) => void showReview(props.project, Number(event.currentTarget.value))}
      >
        <For each={reviewList() ?? []}>
          {(each) => (
            <option value={String(each.id)} selected={each.id === props.review.id}>
              {each.name}
            </option>
          )}
        </For>
      </Select>
      <BareButton onClick={props.onMode}>
        {t(
          props.working ? I18N_KEYS.CHANGE_REVIEW_MODE_OVERVIEW : I18N_KEYS.CHANGE_REVIEW_MODE_WORK,
        )}
      </BareButton>
      <DangerButton
        disabled={reviewBusy()}
        onClick={() => void deleteReview(props.project, props.review.id)}
      >
        {t(I18N_KEYS.CHANGE_REVIEW_DELETE)}
      </DangerButton>
    </div>
  );
}

/** Why a read or a change failed, as a notice. */
function Failure() {
  return (
    <Show when={reviewFailure()}>
      {(failure) => (
        <NoticeBox
          alert
          text={
            failure().code === null
              ? t(I18N_KEYS.CHANGE_REVIEW_FAILED)
              : errorText(failure().code as ErrorCode)
          }
          code={failure().code}
        />
      )}
    </Show>
  );
}

/** The review that is shown: its head, the figures and the list or the working mode. */
function Shown(props: { project: number; review: ReviewAnswer }) {
  const [working, setWorking] = createSignal(false);
  return (
    <>
      <Head
        project={props.project}
        review={props.review}
        working={working()}
        onMode={() => setWorking(!working())}
      />
      <Overview review={props.review} />
      <Show when={working()} fallback={<Items project={props.project} review={props.review} />}>
        <ReviewWork project={props.project} review={props.review} />
      </Show>
    </>
  );
}

/** The view "Review" (ADR 0291): what is left to look at in a change, with ticks that hold until
 * the symbol changes again. */
export function ReviewTab(props: { project: number }) {
  createEffect(() => {
    resetReview();
    void loadReviews(props.project);
  });
  return (
    <>
      <Failure />
      <Show
        when={reviewShown()}
        fallback={
          <Show when={reviewList() !== null}>
            <p class={parts.plain}>{t(I18N_KEYS.CHANGE_REVIEW_NONE)}</p>
          </Show>
        }
      >
        {(review) => <Shown project={props.project} review={review()} />}
      </Show>
      <Start project={props.project} />
    </>
  );
}
