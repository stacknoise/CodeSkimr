import {
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  on,
  onCleanup,
  Show,
} from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { BareButton, PrimaryButton } from "../../shared/ui/Button";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { PANE_UNIT, PANE_WIDTH_VAR } from "./consts";
import { LevelPill } from "./LevelPill";
import { ReviewCode } from "./ReviewCode";
import { ReviewTask } from "./ReviewTask";
import { reviewQueueWidth } from "./panes";
import { reviewBusy, reviewLevels, setItemState } from "./review";
import {
  EVENT_KEYDOWN,
  ITEM_STATE,
  KEY_ENTER,
  KEY_NEXT,
  KEY_PREVIOUS,
  QUEUE_GROUP_OBJECTED,
  QUEUE_GROUPS,
  TYPING_TAGS,
} from "./reviewConsts";
import { isLeft, itemKey } from "./reviewRows";
import { reasonText } from "./risk";
import type { ReviewAnswer, ReviewItem, ReviewLevel } from "./reviewTypes";
import styles from "./ReviewWork.module.css";

/** The level of an item, once the levels are read. */
function levelOf(item: ReviewItem | undefined): ReviewLevel | undefined {
  return item === undefined ? undefined : reviewLevels().get(itemKey(item));
}

/** Why a symbol is where it is in the queue: every reason, with whether it is hard or soft. */
function Why(props: { level: ReviewLevel | undefined }) {
  const reasons = () => props.level?.reasons ?? [];
  return (
    <Show when={props.level !== undefined}>
      <h3>{t(I18N_KEYS.CHANGE_REVIEW_WORK_WHY)}</h3>
      <Show when={reasons().length > 0} fallback={<p>{t(I18N_KEYS.CHANGE_VIEW_RISK_NONE)}</p>}>
        <ul class={styles.reasons}>
          <For each={reasons()}>
            {(reason) => (
              <li class={styles.reason}>
                <Pill tone={reason.hard ? TONE.bad : TONE.warn}>
                  {t(
                    reason.hard
                      ? I18N_KEYS.CHANGE_REVIEW_WORK_HARD
                      : I18N_KEYS.CHANGE_REVIEW_WORK_SOFT,
                  )}
                </Pill>
                <span>{reasonText(reason)}</span>
              </li>
            )}
          </For>
        </ul>
      </Show>
      <Show when={props.level !== undefined && !props.level.usages_read}>
        <p>{t(I18N_KEYS.CHANGE_REVIEW_WORK_UNREAD)}</p>
      </Show>
    </Show>
  );
}

/** The group of an item in the queue: the objected ones wait for the agent, the others go by their
 * level; nothing while the levels are not read. */
function groupOf(item: ReviewItem): string | undefined {
  return item.objection ? QUEUE_GROUP_OBJECTED : levelOf(item)?.level;
}

/** The items in the order they are walked: by group, those without a level (a file, or a symbol
 * the levels do not name) after the levels and before the objected ones, and in the order of the
 * review within one. */
function inWalkOrder(items: ReviewItem[]): ReviewItem[] {
  const keyOf = (item: ReviewItem) => {
    const group = QUEUE_GROUPS.find((each) => each.id === groupOf(item));
    const at = group === undefined ? Infinity : QUEUE_GROUPS.indexOf(group);
    return { objected: item.objection ? 1 : 0, at };
  };
  return items
    .map((item, index) => ({ item, index, key: keyOf(item) }))
    .sort((a, b) => a.key.objected - b.key.objected || a.key.at - b.key.at || a.index - b.index)
    .map((entry) => entry.item);
}

/** The heading of the group that starts at an item of the queue, if one does. */
function headingAt(queue: ReviewItem[], index: number): MessageKey | undefined {
  const group = queue[index] === undefined ? undefined : groupOf(queue[index]);
  const previous = index === 0 ? undefined : queue[index - 1];
  const starts = group !== undefined && (previous === undefined || groupOf(previous) !== group);
  return starts ? QUEUE_GROUPS.find((each) => each.id === group)?.heading : undefined;
}

/** The walk through the queue of what is left: the position and the item at it. The queue shrinks
 * when an item is checked, so the position then points at the next one; another review starts at
 * the top. */
function useQueue(review: () => ReviewAnswer) {
  const [position, setPosition] = createSignal(0);
  const queue = createMemo(() => inWalkOrder(review().items.filter(isLeft)));
  const clamped = () => Math.min(position(), Math.max(queue().length - 1, 0));
  createEffect(
    on(
      () => review().id,
      () => setPosition(0),
      { defer: true },
    ),
  );
  return {
    queue,
    clamped,
    current: () => queue()[clamped()],
    go: (index: number) => setPosition(Math.max(index, 0)),
  };
}

type Walk = ReturnType<typeof useQueue>;

/** Whether a key press is meant for something else: a field, a choice, a button or a link keeps
 * its own keys, and a key with a modifier, a repeat or a composition is not ours. */
function isForOthers(event: KeyboardEvent): boolean {
  const target = event.target;
  const typing = target instanceof HTMLElement && TYPING_TAGS.includes(target.tagName);
  const editable = target instanceof HTMLElement && target.isContentEditable;
  const modified = event.ctrlKey || event.altKey || event.metaKey;
  return typing || editable || modified || event.repeat || event.isComposing;
}

/** Calls the moves of the working mode for Enter, J and K while the mode is shown. */
function onKeys(moves: { check: () => void; next: () => void; back: () => void }): void {
  createEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (isForOthers(event) || reviewBusy()) {
        return;
      }
      const key = event.key.toLowerCase();
      if (key === KEY_ENTER.toLowerCase()) {
        event.preventDefault();
        moves.check();
      } else if (key === KEY_NEXT) {
        moves.next();
      } else if (key === KEY_PREVIOUS) {
        moves.back();
      }
    };
    window.addEventListener(EVENT_KEYDOWN, onKey);
    onCleanup(() => window.removeEventListener(EVENT_KEYDOWN, onKey));
  });
}

/** The queue of what is left: a click puts the position on an entry. */
function Queue(props: { walk: Walk }) {
  return (
    <ul class={styles.queue} aria-label={t(I18N_KEYS.CHANGE_REVIEW_WORK_QUEUE)}>
      <For each={props.walk.queue()}>
        {(each, index) => (
          <li>
            <Show when={headingAt(props.walk.queue(), index())}>
              {(heading) => <h3 class={styles.group}>{t(heading())}</h3>}
            </Show>
            <BareButton
              class={`${styles.entry} ${index() === props.walk.clamped() ? styles.current : ""}`}
              aria-current={index() === props.walk.clamped() || undefined}
              onClick={() => props.walk.go(index())}
            >
              <span class={styles.symbol}>{each.name}</span>
              <LevelPill level={levelOf(each)?.level} />
            </BareButton>
          </li>
        )}
      </For>
    </ul>
  );
}

/** What a screen adds for the symbol at the position; it starts afresh for another symbol. */
function Extra(props: {
  extra: ((item: ReviewItem) => JSX.Element) | undefined;
  item: ReviewItem;
}) {
  return (
    <Show when={props.extra}>
      {(extra) => (
        <Show when={props.item} keyed>
          {(item) => extra()(item)}
        </Show>
      )}
    </Show>
  );
}

/** The symbol at the position with the reasons for its place, and what can be done with it. */
function Detail(props: {
  project: number;
  review: number;
  item: ReviewItem;
  walk: Walk;
  onCheck: () => void;
  onLater: () => void;
  extra: ((item: ReviewItem) => JSX.Element) | undefined;
}) {
  return (
    <section class={styles.detail} aria-live="polite">
      <div class={styles.head}>
        <LevelPill level={levelOf(props.item)?.level} />
        <span>
          {t(I18N_KEYS.CHANGE_REVIEW_WORK_POSITION, {
            position: props.walk.clamped() + 1,
            total: props.walk.queue().length,
          })}
        </span>
      </div>
      <span class={styles.symbol}>{props.item.name}</span>
      <Why level={levelOf(props.item)} />
      <ReviewCode project={props.project} review={props.review} item={props.item} />
      <Extra extra={props.extra} item={props.item} />
      <div class={styles.actions}>
        <PrimaryButton disabled={reviewBusy()} onClick={props.onCheck}>
          {t(I18N_KEYS.CHANGE_REVIEW_WORK_NEXT)}
        </PrimaryButton>
        <BareButton disabled={reviewBusy()} onClick={props.onLater}>
          {t(I18N_KEYS.CHANGE_REVIEW_LATER)}
        </BareButton>
        <ReviewTask project={props.project} item={props.item} level={levelOf(props.item)} />
        <span class={styles.keys}>{t(I18N_KEYS.CHANGE_REVIEW_WORK_KEYS)}</span>
      </div>
    </section>
  );
}

/** What the working mode shows and tells. */
interface WorkProps {
  project: number;
  review: ReviewAnswer;
  /** Called after an item was set, with whether it worked, for a screen that holds the review
   * itself. */
  onChanged?: (done: boolean) => void;
  /** More for the symbol at the position, shown under its code (the objection of a work). */
  extra?: (item: ReviewItem) => JSX.Element;
}

/** What the buttons and the keys do with the symbol at the position. */
function useMoves(props: WorkProps, walk: Walk) {
  const act = async (item: ReviewItem, state: string) => {
    const done = await setItemState(props.project, props.review, item, state);
    props.onChanged?.(done);
    return done;
  };
  return {
    check: () => {
      const item = walk.current();
      if (item !== undefined) {
        void act(item, ITEM_STATE.checked);
      }
    },
    later: async (item: ReviewItem) => {
      if (await act(item, ITEM_STATE.later)) {
        walk.go(walk.clamped() + 1);
      }
    },
  };
}

/** The working mode (ADR 0291, mock 147 b): the queue of what is left on the one side, one symbol
 * with the reasons for its place on the other. Enter checks it and goes on, J and K walk. */
export function ReviewWork(props: WorkProps) {
  const walk = useQueue(() => props.review);
  const moves = useMoves(props, walk);
  onKeys({
    check: moves.check,
    next: () => walk.go(walk.clamped() + 1),
    back: () => walk.go(walk.clamped() - 1),
  });
  return (
    <Show when={walk.current()} fallback={<p>{t(I18N_KEYS.CHANGE_REVIEW_WORK_DONE)}</p>}>
      {(item) => (
        <div
          class={styles.work}
          style={{ [PANE_WIDTH_VAR]: `${reviewQueueWidth.size()}${PANE_UNIT}` }}
        >
          <Queue walk={walk} />
          <div class={styles.handle}>
            <Splitter
              pane={reviewQueueWidth}
              orientation={ORIENTATION.vertical}
              side={SIDE.before}
            />
          </div>
          <Detail
            project={props.project}
            review={props.review.id}
            item={item()}
            walk={walk}
            onCheck={moves.check}
            onLater={() => void moves.later(item())}
            extra={props.extra}
          />
        </div>
      )}
    </Show>
  );
}
